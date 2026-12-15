use aidoku::{
	Page, PageContent, PageContext, Result,
	alloc::{String, Vec, string::ToString},
	imports::{
		js::{WebView, WebViewUserScript},
		net::Request,
		std::sleep,
	},
	prelude::*,
};
use core::cell::{Cell, RefCell};

struct ChapterView {
	url: String,
	view: WebView,
	count: usize,
	render_id: Cell<usize>,
}

impl ChapterView {
	fn open(url: &str, request: Request) -> Result<Self> {
		let view = WebView::new();
		// Aidoku's offscreen WKWebView has a zero frame and no window; give lazy readers a viewport,
		// timer-backed rAF, eager intersection callbacks, and MadaraDex's age cookie and decrypted blobs.
		let mut script = WebViewUserScript::new(
			r#"(() => {
				const offscreen = window.innerWidth === 0;
				if (offscreen) {
					Object.defineProperty(window, 'innerWidth', { value: 390, configurable: true });
					Object.defineProperty(window, 'innerHeight', { value: 100000, configurable: true });
					window.requestAnimationFrame = cb => setTimeout(() => cb(performance.now()), 16);
					window.cancelAnimationFrame = id => clearTimeout(id);
					window.IntersectionObserver = class {
						constructor(cb, opts = {}) {
							this._cb = cb;
							this._queue = [];
							this._active = new Set();
							this._timer = 0;
							this.root = opts.root ?? null;
							this.rootMargin = opts.rootMargin ?? '0px';
							this.thresholds = Array.isArray(opts.threshold) ? opts.threshold : [opts.threshold ?? 0];
						}
						_flush() {
							this._timer = 0;
							const batch = [];
							while (this._queue.length && batch.length < 4) {
								const target = this._queue.shift();
								if (!this._active.has(target)) continue;
								const rect = new DOMRect(0, 0, 390, 600);
								batch.push({
									time: performance.now(),
									target,
									isIntersecting: true,
									intersectionRatio: 1,
									boundingClientRect: rect,
									intersectionRect: rect,
									rootBounds: new DOMRect(0, 0, 390, 100000),
								});
							}
							if (batch.length) this._cb(batch, this);
							if (this._queue.length) this._timer = setTimeout(() => this._flush(), 40);
						}
						observe(target) {
							this._active.add(target);
							this._queue.push(target);
							if (!this._timer) this._timer = setTimeout(() => this._flush(), 0);
						}
						unobserve(target) { this._active.delete(target); }
						disconnect() {
							this._active.clear();
							this._queue.length = 0;
							if (this._timer) clearTimeout(this._timer);
							this._timer = 0;
						}
						takeRecords() { return []; }
					};
				}
				if (document.visibilityState !== 'visible') {
					Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
					Object.defineProperty(document, 'hidden', { value: false, configurable: true });
				}
				const blobs = (window.__aidokuBlobs = new Map());
				const origCreate = URL.createObjectURL.bind(URL);
				URL.createObjectURL = obj => {
					const blobUrl = origCreate(obj);
					if (obj instanceof Blob) blobs.set(blobUrl, obj);
					return blobUrl;
				};
				if (location.hostname.endsWith('madaradex.org')) {
					try {
						document.cookie = 'mdxr_age_v1=1; Path=/; Max-Age=31536000; SameSite=Lax; Secure';
					} catch (_) {}
					const origRect = Element.prototype.getBoundingClientRect;
					Element.prototype.getBoundingClientRect = function() {
						const r = origRect.call(this);
						if ((r.width === 0 || r.height === 0) && this.hasAttribute?.('data-mdx-reader-page')) {
							return new DOMRect(0, 0, 390, 600);
						}
						return r;
					};
				}
			})()"#
				.into(),
		);
		script.at_document_end = false;
		script.for_main_frame_only = true;
		view.add_user_script(script)?;
		view.load(request.header("Cache-Control", "no-cache"))?;
		let mut previous = 0;
		for attempt in 0..170 {
			if attempt >= 150 {
				sleep(1);
			}
			// A navigation can finish before the site installs the chapter or redirects to the reader.
			let Ok(value) = view.eval(
				r#"(() => {
					if (document.documentElement.classList.contains('mdxr-age-required')) {
						document.querySelector('[data-mdxr-age-accept]')?.click();
						document.documentElement.classList.remove('mdxr-age-required');
						document.documentElement.classList.add('mdxr-age-accepted');
						document.dispatchEvent(new Event('mdxr:age-accepted'));
					}
					if (document.readyState === 'loading') return '0';
					const pages = document.querySelectorAll('.mdxr-reader-page, .reading-content .page-break');
					const count = pages.length || document.querySelectorAll('canvas.mrm-v10-canvas, img.wp-manga-chapter-img').length;
					return document.readyState === 'complete' ? `done:${count}` : String(count);
				})()"#,
			) else {
				continue;
			};
			if let Some(done) = value.strip_prefix("done:") {
				let count = done.parse::<usize>().unwrap_or_default();
				if count > 0 {
					return Ok(Self {
						url: url.into(),
						view,
						count,
						render_id: Cell::new(0),
					});
				}
			} else {
				let count = value.parse::<usize>().unwrap_or_default();
				if count > 0 && count == previous && attempt >= 150 {
					return Ok(Self {
						url: url.into(),
						view,
						count,
						render_id: Cell::new(0),
					});
				}
				previous = count;
			}
		}
		let title = view.eval("document.title").unwrap_or_default();
		bail!(
			"Reader did not become ready within 20 seconds. Page: {title}. Check the chapter in Web View."
		)
	}

	// WebView::eval cannot return a Promise and eval_async fails in AidokuRunner; store on window and poll.
	fn eval_promise(&self, expr: &str) -> Result<String> {
		let id = self.render_id.get() + 1;
		self.render_id.set(id);
		let key = format!("__AIDOKU_PAGE_{id}__");
		self.view.eval(&format!(
			"(() => {{
				Promise.resolve()
					.then(() => {expr})
					.then(v => {{ window['{key}'] = typeof v === 'string' ? v : ''; }})
					.catch(e => {{ window['{key}'] = 'error: ' + (e?.message ?? e); }});
				return 'started';
			}})()"
		))?;
		let poll = format!(
			"(() => {{
				const value = window['{key}'];
				if (typeof value !== 'string') return '__pending__';
				delete window['{key}'];
				return value;
			}})()"
		);
		for attempt in 0..225 {
			let result = self.view.eval(&poll)?;
			if result != "__pending__" {
				if let Some(err) = result.strip_prefix("error: ") {
					bail!("{err}");
				}
				return Ok(result);
			}
			// Poll quickly first so pre-rendered and fast pages return without a 1s sleep.
			if attempt >= 200 {
				sleep(1);
			}
		}
		bail!("Timed out rendering page")
	}
}

#[derive(Default)]
pub struct WebReader(RefCell<Option<ChapterView>>);

impl WebReader {
	fn with_chapter<T>(
		&self,
		url: &str,
		open: impl FnOnce(&str) -> Result<Request>,
		read: impl FnOnce(&ChapterView) -> Result<T>,
	) -> Result<T> {
		let mut current = self.0.borrow_mut();
		if let Some(chapter) = current.as_ref()
			&& chapter.url == url
		{
			return read(chapter);
		}
		let chapter = ChapterView::open(url, open(url)?)?;
		let value = read(&chapter)?;
		*current = Some(chapter);
		Ok(value)
	}

	pub fn pages(
		&self,
		url: String,
		open: impl FnOnce(&str) -> Result<Request>,
	) -> Result<Vec<Page>> {
		let count = self.with_chapter(&url, open, |chapter| Ok(chapter.count))?;
		Ok((0..count)
			.map(|index| Page {
				content: PageContent::url_context(
					format!("{url}#page-{}", index + 1),
					PageContext::from_iter([("page".into(), index.to_string())]),
				),
				..Default::default()
			})
			.collect())
	}

	pub fn request(
		&self,
		base: &str,
		url: String,
		context: Option<PageContext>,
		render: &str,
		open: impl FnOnce(&str) -> Result<Request>,
	) -> Result<Request> {
		let Some(index) = context.as_ref().and_then(|c| c.get("page")) else {
			return Ok(open(&url)?.header("Referer", &format!("{base}/")));
		};
		let index = index
			.parse::<usize>()
			.map_err(|_| error!("Invalid page number"))?;
		let chapter = url.split('#').next().unwrap_or_default();
		if !chapter
			.strip_prefix(base)
			.is_some_and(|p| p.starts_with('/'))
		{
			bail!("Invalid chapter URL");
		}
		let src = self.with_chapter(chapter, open, |session| {
			session.eval_promise(&format!("({render})({index})"))
		})?;
		if src.starts_with("data:image/") {
			Ok(Request::get(src)?)
		} else if src.starts_with("https://") {
			Ok(Request::get(src)?.header("Referer", chapter))
		} else {
			bail!("The reader did not load page {}", index + 1)
		}
	}
}
