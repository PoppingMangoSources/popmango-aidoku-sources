use crate::api::chapter_url;
use aidoku::{
	Page, PageContent, Result,
	alloc::{String, Vec},
	imports::{
		js::{WebView, WebViewUserScript},
		net::Request,
		std::sleep,
	},
	prelude::*,
};

// Runs before the site's scripts and keeps the page list once the reader has decoded it. The web
// view is never on screen, so it draws no frames, and the page may start its reader on one.
const CAPTURE_SCRIPT: &str = r#"{
	window.requestAnimationFrame = (run) => setTimeout(() => run(performance.now()), 16);
	const keep = (value) => {
		const pages = value?.pages ?? value;
		if (Array.isArray(pages) && pages.length && pages.every((page) => /^https:\/\//.test(page)))
			window.__aidokuPages ??= JSON.stringify(pages);
		return value;
	};
	const parse = JSON.parse;
	JSON.parse = function () {
		return keep(parse.apply(this, arguments));
	};
	const json = Response.prototype.json;
	Response.prototype.json = function () {
		return json.call(this).then(keep);
	};
}"#;

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let view = WebView::new();
	view.add_user_script(WebViewUserScript {
		source: CAPTURE_SCRIPT.into(),
		for_main_frame_only: true,
		..Default::default()
	})?;
	// The blocking load never returns if the navigation fails; the poll has a deadline.
	view.load(Request::get(chapter_url(manga_key, chapter_key))?)?;
	for _ in 0..20 {
		// An eval can fail while the page is busy.
		if let Ok(pages) = view.eval("window.__aidokuPages ?? 'pending'")
			&& pages != "pending"
		{
			let pages: Vec<String> = serde_json::from_str(&pages)?;
			return Ok(pages
				.into_iter()
				.map(|url| Page {
					content: PageContent::url(url),
					..Default::default()
				})
				.collect());
		}
		sleep(1);
	}
	bail!("STARTER_NAME may have changed how it opens chapters")
}
