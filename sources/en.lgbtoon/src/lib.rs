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
use models::{Detail, Reader, chapter_list};

struct LGBToon;

// A series is `/title/<slug>`, a chapter `/title/<slug>/chapter/<id>`.
fn parse_path(url: &str) -> Option<(&str, Option<&str>)> {
	let path = url.strip_prefix(BASE_URL)?.strip_prefix("/title/")?;
	let path = path.split(['?', '#']).next()?.trim_end_matches('/');
	match path.split_once("/chapter/") {
		Some((slug, id)) if !slug.is_empty() && !id.is_empty() => Some((slug, Some(id))),
		None if !path.is_empty() && !path.contains('/') => Some((path, None)),
		_ => None,
	}
}

fn detail(slug: &str) -> Result<Detail> {
	rsc::extract(
		&Request::get(format!("{BASE_URL}/title/{slug}"))?.html()?,
		&["synopsisHtml", "chapters"],
	)
	.ok_or_else(|| error!("LGBToon did not return this series"))
}

impl Source for LGBToon {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		if let Some((slug, _)) = query.as_deref().and_then(parse_path)
			&& let Ok(found) = detail(slug)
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
		let mut types = Vec::new();
		for filter in filters {
			match filter {
				FilterValue::Sort { index, .. } => {
					if let Some(sort) = SORTS.get(index as usize) {
						search.sort = sort;
					}
				}
				FilterValue::Select { id, value } if id == "demographic" && !value.is_empty() => {
					search.subgenre = (value != "any").then_some(value);
				}
				FilterValue::MultiSelect {
					id,
					included,
					excluded,
				} => match id.as_str() {
					"type" => types.extend(included),
					"genre" | "theme" => {
						search.included_tags.extend(included);
						search.excluded_tags.extend(excluded);
					}
					_ => {}
				},
				FilterValue::Text { id, value } if id == "author" => search.author = Some(value),
				_ => {}
			}
		}
		if !types.is_empty() {
			search.types = types;
		}
		// A tag included in a search overrides its exclusion in settings.
		let included = &search.included_tags;
		search.excluded_tags.retain(|tag| !included.contains(tag));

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
				&manga.key,
				chapters,
				settings::deduplicate_chapters(),
			));
		}
		Ok(manga)
	}

	fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let url = format!("{BASE_URL}/title/{}/chapter/{}", manga.key, chapter.key);
		let reader: Reader =
			rsc::extract(&Request::get(url)?.html()?, &["chapterId", "initialPages"])
				.ok_or_else(|| error!("LGBToon did not return this chapter"))?;
		// The site lists uploads it doesn't host and opens another chapter in their place.
		if reader.chapter_id != chapter.key {
			bail!("LGBToon doesn't host this upload; try another source for this chapter");
		}
		if reader.initial_pages.is_empty() || reader.initial_pages.iter().any(String::is_empty) {
			bail!("This chapter is missing pages");
		}
		Ok(reader
			.initial_pages
			.into_iter()
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect())
	}
}

impl ListingProvider for LGBToon {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let Some(sort) = SORTS.iter().find(|sort| **sort == listing.id) else {
			bail!("Unknown listing");
		};
		SearchParams::sorted(sort).page(page)
	}
}

impl ImageRequestProvider for LGBToon {
	// The image hosts refuse requests the site didn't refer.
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", &format!("{BASE_URL}/")))
	}
}

impl DeepLinkHandler for LGBToon {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		Ok(parse_path(&url).map(|(slug, chapter)| match chapter {
			Some(key) => DeepLinkResult::Chapter {
				manga_key: slug.into(),
				key: key.into(),
			},
			None => DeepLinkResult::Manga { key: slug.into() },
		}))
	}
}

register_source!(
	LGBToon,
	Home,
	ListingProvider,
	ImageRequestProvider,
	DeepLinkHandler
);
