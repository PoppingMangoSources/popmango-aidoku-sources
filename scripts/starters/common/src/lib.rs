use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
	ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
	alloc::{String, Vec},
	imports::net::Request,
	prelude::*,
};
use api::{BASE_URL, SORTS, parse_path, search_page, search_request};

struct StarterSource;

impl Source for StarterSource {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let mut sort = SORTS[0];
		for filter in filters {
			if let FilterValue::Sort { index, .. } = filter
				&& let Some(value) = SORTS.get(index as usize)
			{
				sort = value;
			}
		}
		search_page(search_request(query.as_deref(), sort, page)?.send()?)
	}

	fn get_manga_update(
		&self,
		manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		api::update(manga, needs_details, needs_chapters)
	}

	fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let pages = reader::pages(&manga.key, &chapter.key)?;
		if pages.is_empty() {
			bail!("This chapter has no pages");
		}
		Ok(pages)
	}
}

impl ListingProvider for StarterSource {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let Some(sort) = SORTS.iter().find(|sort| **sort == listing.id) else {
			bail!("Unknown listing");
		};
		search_page(search_request(None, sort, page)?.send()?)
	}
}

impl ImageRequestProvider for StarterSource {
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", &format!("{BASE_URL}/")))
	}
}

impl DeepLinkHandler for StarterSource {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		Ok(parse_path(&url).map(|(manga, chapter)| match chapter {
			Some(chapter) => DeepLinkResult::Chapter {
				manga_key: manga.into(),
				key: chapter.into(),
			},
			None => DeepLinkResult::Manga { key: manga.into() },
		}))
	}
}

register_source!(
	StarterSource,
	Home,
	ListingProvider,
	ImageRequestProvider,
	DeepLinkHandler
);
