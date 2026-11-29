#![no_std]
use aidoku::{HomeLayout, Manga, Result, Source, Viewer, imports::net::Request, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params, helpers, home};

mod models;
#[cfg(test)]
mod test;

use models::ChaptersResponse;

const BASE_URL: &str = "https://www.zinmanga.net";

struct ZinManga;

impl Impl for ZinManga {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			next_page_selector: "ul.pagination > li:last-child:not(.disabled) > a[href]".into(),
			order_parameter: "orderby".into(),
			search_page: |page| {
				if page == 1 {
					"".into()
				} else {
					format!("?page={page}").into()
				}
			},
			browse_path: "manga".into(),
			search_manga_selector: "div.c-tabs-item__content, .page-item-detail".into(),
			details_description_selector: "div.summary__content h3:contains(Main Plot) + p".into(),
			default_viewer: Viewer::Webtoon,
			use_load_more_request: LoadMoreStrategy::Never,
			..Default::default()
		}
	}

	// The site capitalizes its headings, and the popular one also names the formats it covers.
	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let mut layout = home::parse(params, &helpers::get_html(Request::get(BASE_URL)?)?);
		if layout.components.is_empty() {
			bail!("The home page had no sections");
		}
		for component in &mut layout.components {
			component.title = component
				.title
				.take()
				.map(|title| title.split(" - ").next().unwrap_or_default().to_uppercase());
		}
		Ok(layout)
	}

	// The series page has no chapters; its script loads them from this API.
	fn get_manga_update(
		&self,
		params: &Params,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		if needs_details {
			let url = format!("{BASE_URL}{}", manga.key);
			let html = helpers::get_html(Request::get(&url)?)?;
			self.apply_manga_details(params, &mut manga, &html, &url);
		}
		if needs_chapters {
			let slug = manga.key.rsplit('/').next().unwrap_or_default();
			let response: ChaptersResponse =
				Request::get(format!("{BASE_URL}/api/comics/{slug}/chapters"))?.json_owned()?;
			manga.chapters = Some(
				response
					.data
					.chapters
					.into_iter()
					.map(|chapter| chapter.into_chapter(BASE_URL, &manga.key))
					.collect(),
			);
		}
		Ok(manga)
	}
}

register_source!(
	Madara<ZinManga>,
	ListingProvider,
	Home,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
