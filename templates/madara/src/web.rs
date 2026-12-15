use aidoku::{
	Page, PageContent, PageContext, Result,
	alloc::{String, Vec, string::ToString},
	imports::{js::WebView, net::Request, std::sleep},
	prelude::*,
};
use core::cell::RefCell;

struct ChapterView {
	url: String,
	view: WebView,
	count: usize,
}

impl ChapterView {
	fn open(url: &str, request: Request) -> Result<Self> {
		let view = WebView::new();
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
				});
			}
			previous = count;
		}
		let title = view.eval("document.title").unwrap_or_default();
		bail!(
			"Reader did not become ready within 15 seconds. Page: {title}. Check the chapter in Web View."
		)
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
			Ok(session.view.eval_async(&format!("({render})({index})"))?)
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
