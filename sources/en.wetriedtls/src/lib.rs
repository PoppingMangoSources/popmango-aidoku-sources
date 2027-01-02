#![no_std]
use aidoku::{
	Chapter, ImageResponse, Manga, Page, PageContext, Result, Source,
	alloc::{String, Vec, string::ToString},
	imports::canvas::ImageRef,
	prelude::*,
};
use heancms::{Feed, HeanCms, Impl, Layout, Paginated, Params, SeriesChapter, fetch, show_locked};

mod models;
mod reader;
#[cfg(test)]
mod test;

use models::SeriesId;
use reader::Tiles;

struct WeTriedTls;

impl Impl for WeTriedTls {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: "https://wetriedtls.com",
			api_url: "https://api.wetriedtls.com",
			sorts: &[
				("created_at", "desc"),
				("latest", "desc"),
				("total_views", "desc"),
				("title", "asc"),
				("chapters_desc", "desc"),
				("chapters_asc", "desc"),
			],
			home_rows: &[
				(
					Some("Featured"),
					Layout::Scroller(None),
					Feed::Api("/new", None),
				),
				(
					Some("Comics"),
					Layout::Scroller(Some("Comic")),
					Feed::Api("/latest?series_type=Comic", Some("/data")),
				),
				(
					Some("Top Ongoing (Week)"),
					Layout::Ranking,
					Feed::Api("/rankings", Some("/ongoing/weekly")),
				),
				(
					Some("Top New"),
					Layout::Scroller(None),
					Feed::Api("/rankings", Some("/new")),
				),
				(
					Some("Top Completed (All Time)"),
					Layout::Scroller(None),
					Feed::Api("/rankings", Some("/completed/all")),
				),
				(
					Some("Latest Updates"),
					Layout::Updates("latest"),
					Feed::Api("/latest?perPage=24", Some("/data")),
				),
				(
					Some("Sty Approved"),
					Layout::Scroller(None),
					Feed::Api("/collections/sty-approved", Some("/series")),
				),
				(
					Some("Award-Winning Novels"),
					Layout::Scroller(None),
					Feed::Api("/collections/award-winning-novels", Some("/series")),
				),
			],
			// Covers are up to 2 MB
			resize_covers: true,
			..Default::default()
		}
	}

	fn get_chapters(&self, params: &Params, slug: &str) -> Result<Vec<SeriesChapter>> {
		// The chapter lists refuse a slug that starts with a number
		let series: String = if slug.starts_with(|c: char| c.is_ascii_digit()) {
			fetch::<SeriesId>(params, &format!("/series/{slug}"))?
				.id
				.to_string()
		} else {
			slug.into()
		};
		let mut chapters = Vec::new();
		// Chapters still for sale are listed apart
		if show_locked() {
			chapters
				.extend(fetch::<Paginated<_>>(params, &format!("/chapters/{series}/paid"))?.data);
		}
		for page in 1.. {
			let result: Paginated<_> = fetch(
				params,
				&format!("/chapters/{series}?page={page}&perPage=1000"),
			)?;
			chapters.extend(result.data);
			if page >= result.meta.last_page {
				break;
			}
		}
		Ok(chapters)
	}

	fn get_page_list(&self, params: &Params, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		reader::pages(params, &manga.key, &chapter.key)
	}

	fn process_page_image(
		&self,
		_params: &Params,
		response: ImageResponse,
		context: Option<PageContext>,
	) -> Result<ImageRef> {
		Ok(match context.as_ref().and_then(Tiles::from_context) {
			Some(tiles) => tiles.unscramble(&response.image),
			None => response.image,
		})
	}
}

register_source!(
	HeanCms<WeTriedTls>,
	Home,
	ListingProvider,
	PageImageProcessor,
	DeepLinkHandler
);
