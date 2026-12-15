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
		// Aidoku's offscreen WKWebView has a zero frame; give lazy readers a mobile viewport.
		let mut script = WebViewUserScript::new(
			r#"(() => {
				if (window.innerWidth === 0) {
					Object.defineProperty(window, 'innerWidth', { value: 390, configurable: true });
					Object.defineProperty(window, 'innerHeight', { value: 844, configurable: true });
				}
				if (document.visibilityState !== 'visible') {
					Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
				}
			})()"#
				.into(),
		);
		script.at_document_end = false;
		script.for_main_frame_only = true;
		view.add_user_script(script)?;
		view.load(request.header("Cache-Control", "no-cache"))?;
		let mut previous = 0;
		for _ in 0..15 {
			sleep(1);
			// A navigation can finish before the site installs the chapter or redirects to the reader.
			let Ok(value) = view.eval(
				r#"(() => {
					document.querySelector('[data-mdxr-age-accept]')?.click();
					if (document.documentElement.classList.contains('mdxr-age-required')) return 'age';
					if (document.readyState === 'loading') return '0';
					const pages = document.querySelectorAll('.mdxr-reader-page, .reading-content .page-break');
					return String(pages.length || document.querySelectorAll('canvas.mrm-v10-canvas, img.wp-manga-chapter-img').length);
				})()"#,
			) else {
				continue;
			};
			if value == "age" {
				bail!("Complete the site's age confirmation in Web View, then reopen the chapter.");
			}
			let count = value.parse::<usize>().unwrap_or_default();
			if count > 0 && count == previous {
				return Ok(Self {
					url: url.into(),
					view,
					count,
					render_id: Cell::new(0),
				});
			}
			previous = count;
		}
		let title = view.eval("document.title").unwrap_or_default();
		bail!(
			"Reader did not become ready within 15 seconds. Page: {title}. Check the chapter in Web View."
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
		for attempt in 0..20 {
			let result = self.view.eval(&poll)?;
			if result != "__pending__" {
				if let Some(err) = result.strip_prefix("error: ") {
					bail!("{err}");
				}
				return Ok(result);
			}
			if attempt >= 5 {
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
