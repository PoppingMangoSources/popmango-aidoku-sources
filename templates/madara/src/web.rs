use aidoku::{
	Page, PageContent, PageContext, Result,
	alloc::{String, Vec, string::ToString},
	imports::{js::WebView, net::Request},
	prelude::*,
};
use core::cell::RefCell;

// Keep one chapter open so lazy pages render on demand, including after a reader restart.
#[derive(Default)]
pub struct WebReader(RefCell<Option<(String, WebView)>>);

impl WebReader {
	fn with_chapter<T>(&self, url: &str, read: impl FnOnce(&WebView) -> Result<T>) -> Result<T> {
		let mut current = self.0.borrow_mut();
		if let Some((key, view)) = current.as_ref()
			&& key == url
		{
			return read(view);
		}
		let view = WebView::new();
		view.load_blocking(Request::get(url)?)?;
		let value = read(&view)?;
		*current = Some((url.into(), view));
		Ok(value)
	}

	pub fn pages(&self, url: String) -> Result<Vec<Page>> {
		let count = self.with_chapter(&url, |view| {
			if view.eval(
				"document.documentElement.classList.contains('mdxr-age-required') ? 'pending' : 'ready'",
			)? == "pending"
			{
				bail!("Complete the site's age confirmation in Web View, then reopen the chapter.");
			}
			let count = view.eval(
				"document.querySelectorAll('.reading-content .page-break, .mdxr-reader-page').length",
			)?;
			count.parse::<usize>().ok().filter(|&n| n > 0).ok_or(error!(
				"No pages found. Open the chapter in Web View and retry."
			))
		})?;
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
	) -> Result<Request> {
		let Some(index) = context.as_ref().and_then(|c| c.get("page")) else {
			return Ok(Request::get(url)?.header("Referer", &format!("{base}/")));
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
		let src = self.with_chapter(chapter, |view| {
			Ok(view.eval_async(&format!("({render})({index})"))?)
		})?;
		if !src.starts_with("data:image/") && !src.starts_with("https://") {
			bail!("The reader did not load page {}", index + 1);
		}
		Ok(Request::get(src)?.header("Referer", chapter))
	}
}
