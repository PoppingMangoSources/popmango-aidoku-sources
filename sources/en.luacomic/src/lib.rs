#![no_std]
use aidoku::{
	Result, Source,
	alloc::String,
	imports::{
		js::{WebView, WebViewUserScript},
		net::Request,
		std::sleep,
	},
	prelude::*,
};
use heancms::{Feed, HeanCms, Impl, Layout, Params};

#[cfg(test)]
mod test;

// The web view is never on screen, so it draws no frames for the page to wait on
const FRAMES_SCRIPT: &str = r#"{
	window.requestAnimationFrame = (run) => setTimeout(() => run(performance.now()), 16);
}"#;

struct LuaComic;

impl Impl for LuaComic {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: "https://luacomic.org",
			api_url: "https://api.luacomic.org",
			sorts: &[
				("latest", "desc"),
				("created_at", "desc"),
				("total_views", "desc"),
				("bookmarks", "desc"),
				("rating", "desc"),
				("title", "desc"),
			],
			home_rows: &[
				(None, Layout::Banners, Feed::Page(None, &["banners"])),
				(
					Some("Featured"),
					Layout::BigScroller,
					Feed::Page(None, &["series"]),
				),
				(
					Some("Popular Today"),
					Layout::Scroller(None),
					Feed::Page(Some("Popular Today"), &["all"]),
				),
				(
					Some("Most Followers"),
					Layout::Scroller(None),
					Feed::Page(Some("Most Followers"), &["series"]),
				),
				(
					Some("Latest Updates"),
					Layout::Updates("latest"),
					Feed::Page(Some("Latest Updates"), &["comics", "novels"]),
				),
				(
					Some("New Series"),
					Layout::Scroller(None),
					Feed::Page(Some("New Series"), &["series"]),
				),
				(
					Some("Editor's Choice"),
					Layout::BigScroller,
					Feed::Page(Some("Editor's Choice"), &["series"]),
				),
				(
					Some("Recently Completed"),
					Layout::Scroller(None),
					Feed::Page(Some("Recently Completed"), &["series"]),
				),
				(
					Some("Trending This Week"),
					Layout::Scroller(None),
					Feed::Api("/trending?type=weekly", None),
				),
			],
			// Adult, Smut and R-18
			adult_tags: Some("341,342,352"),
			..Default::default()
		}
	}

	// The API sends novels encrypted
	fn get_rendered_text(&self, url: &str) -> Result<String> {
		let view = WebView::new();
		view.add_user_script(WebViewUserScript {
			source: FRAMES_SCRIPT.into(),
			for_main_frame_only: true,
			..Default::default()
		})?;
		// The blocking load never returns if the navigation fails
		view.load(Request::get(url)?)?;
		for _ in 0..20 {
			// An eval can fail while the page is busy
			if let Ok(html) = view.eval(
				"document.querySelector('#reader-container [data-reader-line]')?.closest('#reader-container').innerHTML ?? 'pending'",
			) && html != "pending"
			{
				return Ok(html);
			}
			sleep(1);
		}
		bail!("Lua Comic took too long to open this chapter");
	}
}

register_source!(HeanCms<LuaComic>, Home, ListingProvider, DeepLinkHandler);
