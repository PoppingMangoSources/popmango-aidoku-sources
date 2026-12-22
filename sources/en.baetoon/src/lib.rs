#![no_std]
mod api;
mod home;
mod models;
mod rsc;
mod settings;
#[cfg(test)]
mod test;

use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
	ListingProvider, Manga, MangaPageResult, Page, PageContent, PageContext, Result, Source,
	alloc::{String, Vec, vec},
	imports::net::Request,
	prelude::*,
};
use api::{BASE_URL, SORTS, SearchParams};
use models::{Detail, Reader, chapter_list, key};

struct BaeToon;

enum Path<'a> {
	Series(&'a str),
	Chapter(&'a str),
}

fn parse_path(url: &str) -> Option<Path<'_>> {
	let path = url.strip_prefix(BASE_URL)?.split(['?', '#']).next()?;
	let path = path.trim_end_matches('/');
	if let Some(key) = path.strip_prefix("/title-detail/") {
		(!key.is_empty() && !key.contains('/')).then_some(Path::Series(key))
	} else {
		let id = path.strip_prefix("/chapter-detail/")?;
		(!id.is_empty() && !id.contains('/')).then_some(Path::Chapter(id))
	}
}

fn detail(key: &str) -> Result<Detail> {
	rsc::extract(
		&Request::get(format!("{BASE_URL}/title-detail/{key}"))?.html()?,
		&["description", "chapters"],
	)
	.ok_or_else(|| error!("BaeToon did not return this series"))
}

fn reader(id: &str) -> Result<Reader> {
	let reader: Reader = rsc::extract(
		&Request::get(format!("{BASE_URL}/chapter-detail/{id}"))?.html()?,
		&["pages", "seriesHref"],
	)
	.ok_or_else(|| error!("BaeToon did not return this chapter"))?;
	if reader.id != id {
		bail!("BaeToon opened another chapter in place of this one");
	}
	Ok(reader)
}

impl Source for BaeToon {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		if let Some(Path::Series(key)) = query.as_deref().and_then(parse_path)
			&& let Ok(found) = detail(key)
		{
			let Manga {
				key,
				title,
				cover,
				status,
				content_rating,
				..
			} = found.into();
			return Ok(MangaPageResult {
				entries: vec![Manga {
					key,
					title,
					cover,
					status,
					content_rating,
					..Default::default()
				}],
				has_next_page: false,
			});
		}

		let mut search = SearchParams::new(query);
		for filter in filters {
			match filter {
				FilterValue::Sort { index, .. } => {
					if let Some(sort) = SORTS.get(index as usize) {
						search.sort = sort;
					}
				}
				FilterValue::Select { id, value } if id == "tag" && !value.is_empty() => {
					search.tag = Some(value);
				}
				FilterValue::Text { id, value } => match id.as_str() {
					"author" => search.author = Some(value),
					"keywords" => search.keywords = Some(value),
					_ => {}
				},
				_ => {}
			}
		}
		// A genre chosen in a search overrides its exclusion in settings.
		if let Some(tag) = &search.tag {
			search.exclusions.tags.retain(|excluded| excluded != tag);
		}

		search.page(page)
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let mut detail = detail(&manga.key)?;
		let chapters = core::mem::take(&mut detail.chapters);
		if needs_details {
			manga.copy_from(detail.into());
		}
		if needs_chapters {
			manga.chapters = Some(chapter_list(
				chapters,
				&settings::blocked_sources(),
				&settings::deduplication(),
			));
		}
		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let pages = reader(&chapter.key)?.pages;
		if pages.is_empty() || pages.iter().any(String::is_empty) {
			bail!("This chapter is missing pages");
		}
		Ok(pages
			.into_iter()
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect())
	}
}

impl ListingProvider for BaeToon {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let Some(sort) = SORTS.iter().find(|sort| **sort == listing.id) else {
			bail!("Unknown listing");
		};
		SearchParams::sorted(sort).page(page)
	}
}

impl ImageRequestProvider for BaeToon {
	// The image hosts refuse requests the site didn't refer.
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", &format!("{BASE_URL}/")))
	}
}

impl DeepLinkHandler for BaeToon {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		Ok(match parse_path(&url) {
			Some(Path::Series(key)) => Some(DeepLinkResult::Manga { key: key.into() }),
			// A chapter link doesn't name its series, so the chapter page is asked for it.
			Some(Path::Chapter(id)) => {
				let reader = reader(id)?;
				key(&reader.series_href).map(|manga_key| DeepLinkResult::Chapter {
					manga_key: manga_key.into(),
					key: id.into(),
				})
			}
			None => None,
		})
	}
}

register_source!(
	BaeToon,
	Home,
	ListingProvider,
	ImageRequestProvider,
	DeepLinkHandler
);
