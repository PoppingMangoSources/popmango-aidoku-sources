#![no_std]

mod helpers;
mod home;

use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
	ListingProvider, Manga, MangaPageResult, Page, PageContent, PageContext, Result, Source,
	alloc::{String, Vec, format, string::ToString},
	helpers::uri::QueryParameters,
	imports::{html::Document, net::Request, std::send_partial_result},
	prelude::*,
};

use helpers::{
	absolute_url, attr, non_blank, parse_card, parse_content_rating, parse_number, parse_status,
	parse_viewer, path_key,
};

const BASE_URL: &str = "https://mangapill.com";

struct MangaPill;

fn build_search_url(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> String {
	let mut parameters = QueryParameters::new();
	let page = page.to_string();
	parameters.push("page", Some(&page));
	if query.is_some() {
		parameters.push("q", query);
	} else {
		for filter in filters {
			match filter {
				FilterValue::Select { id, value } if !value.is_empty() => {
					parameters.push(&id, Some(&value));
				}
				FilterValue::MultiSelect { id, included, .. } => {
					for value in included {
						parameters.push(&id, Some(&value));
					}
				}
				_ => {}
			}
		}
	}
	format!("{BASE_URL}/search?{parameters}")
}

fn parse_list(document: &Document) -> MangaPageResult {
	let entries = document
		.select(".grid > div:not([class])")
		.map(|elements| {
			elements
				.filter_map(|element| parse_card(&element))
				.collect()
		})
		.unwrap_or_default();
	let has_next_page = document
		.select("a.btn.btn-sm")
		.map(|elements| {
			elements
				.filter_map(|element| element.text())
				.any(|text| text.trim().eq_ignore_ascii_case("next"))
		})
		.unwrap_or(false);
	MangaPageResult {
		entries,
		has_next_page,
	}
}

fn chapter_manga_key(key: &str) -> Option<String> {
	let path = path_key(key);
	let parts: Vec<&str> = path.strip_prefix("/chapters/")?.splitn(2, '/').collect();
	let id = parts.first()?.split('-').next()?;
	let slug = parts.get(1)?.rsplit_once("-chapter-")?.0;
	Some(format!("/manga/{id}/{slug}"))
}

impl Source for MangaPill {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let url = build_search_url(query.as_deref(), page, filters);
		Ok(parse_list(&Request::get(url)?.html()?))
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let url = absolute_url(&manga.key);
		let document = Request::get(&url)?.html()?;
		if needs_details {
			if let Some(title) = document
				.select_first("div.container h1")
				.and_then(|element| non_blank(element.text()))
			{
				manga.title = title;
			} else if manga.title.trim().is_empty() {
				bail!("The manga title was missing");
			}
			manga.cover = document
				.select_first("div.container > div:first-child > div:first-child > img")
				.and_then(|image| attr(&image, "data-src").or_else(|| attr(&image, "src")))
				.map(|url| absolute_url(&url));
			manga.description = document
				.select_first(
					"div.container > div:first-child > div:last-child > div:nth-child(2) > p",
				)
				.and_then(|element| non_blank(element.text()));
			manga.status = document
				.select_first(
					"div.container > div:first-child > div:last-child > div:nth-child(3) > div:nth-child(2) > div",
				)
				.and_then(|element| element.text())
				.map(|status| parse_status(&status))
				.unwrap_or(aidoku::MangaStatus::Unknown);
			let tags: Vec<String> = document
				.select("a[href*='genre']")
				.map(|elements| {
					elements
						.filter_map(|element| non_blank(element.text()))
						.collect()
				})
				.unwrap_or_default();
			manga.content_rating = parse_content_rating(&tags);
			manga.viewer = parse_viewer(&tags);
			if !tags.is_empty() {
				manga.tags = Some(tags);
			}
			manga.url = Some(url);
			if needs_chapters {
				send_partial_result(&manga);
			}
		}

		if needs_chapters {
			manga.chapters = document.select("#chapters > div > a").map(|elements| {
				elements
					.filter_map(|element| {
						let key = attr(&element, "href")?;
						let title = non_blank(element.text());
						Some(Chapter {
							key: path_key(&key),
							title: title.clone(),
							chapter_number: title.as_deref().and_then(parse_number),
							url: Some(absolute_url(&key)),
							..Default::default()
						})
					})
					.collect()
			});
		}
		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let document = Request::get(absolute_url(&chapter.key))?.html()?;
		let pages: Vec<Page> = document
			.select("picture img[data-src]")
			.map(|elements| {
				elements
					.filter_map(|image| {
						let url = attr(&image, "data-src")?;
						Some(Page {
							content: PageContent::url(absolute_url(&url)),
							..Default::default()
						})
					})
					.collect()
			})
			.unwrap_or_default();
		if pages.is_empty() {
			bail!("The chapter had no readable pages");
		}
		Ok(pages)
	}
}

impl ListingProvider for MangaPill {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let url = match listing.id.as_str() {
			"chapters" => format!("{BASE_URL}/chapters?page={page}"),
			"new" => format!("{BASE_URL}/mangas/new?page={page}"),
			"trending" => BASE_URL.into(),
			_ => bail!("Unknown listing: {}", listing.id),
		};
		let document = Request::get(url)?.html()?;
		if listing.id == "trending" {
			let entries = document
				.select("div:has(h4:contains(Trending Mangas)) > .grid > div:not([class])")
				.map(|elements| {
					elements
						.filter_map(|element| parse_card(&element))
						.collect()
				})
				.unwrap_or_default();
			Ok(MangaPageResult {
				entries,
				has_next_page: false,
			})
		} else {
			Ok(parse_list(&document))
		}
	}
}

impl DeepLinkHandler for MangaPill {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		if !url.starts_with(BASE_URL) && !url.starts_with("https://www.mangapill.com") {
			return Ok(None);
		}
		let key = path_key(&url);
		if key.starts_with("/manga/") {
			Ok(Some(DeepLinkResult::Manga { key }))
		} else if key.starts_with("/chapters/") {
			Ok(chapter_manga_key(&key).map(|manga_key| DeepLinkResult::Chapter { manga_key, key }))
		} else {
			Ok(None)
		}
	}
}

impl ImageRequestProvider for MangaPill {
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", &format!("{BASE_URL}/")))
	}
}

register_source!(
	MangaPill,
	ListingProvider,
	Home,
	DeepLinkHandler,
	ImageRequestProvider
);

#[cfg(test)]
mod test;
