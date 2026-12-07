#![no_std]

mod helpers;
mod home;
mod settings;

use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
	ListingProvider, Manga, MangaPageResult, MangaStatus, Page, PageContent, PageContext, Result,
	Source,
	alloc::{String, Vec, format, string::ToString, vec},
	helpers::uri::QueryParameters,
	imports::{
		html::Document,
		net::{Request, TimeUnit, set_rate_limit},
		std::{parse_date_with_options, send_partial_result},
	},
	prelude::*,
};

use helpers::{
	absolute_url, attr, collect_text, non_blank, page_urls, parse_content_rating, parse_list,
	parse_number, parse_status, parse_viewer, path_key,
};

const BASE_URL: &str = "https://mangakatana.com";

struct MangaKatana;

fn sort_value(index: i32) -> &'static str {
	match index {
		1 => "new",
		2 => "az",
		3 => "numc",
		_ => "latest",
	}
}

fn build_search_url(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> String {
	if let Some(query) = query {
		let mut search_by = String::from("m_name");
		for filter in filters {
			if let FilterValue::Select { id, value } = filter
				&& id == "search_by"
				&& !value.is_empty()
			{
				search_by = value;
			}
		}
		let mut parameters = QueryParameters::new();
		parameters.push("search", Some(query));
		parameters.push("search_by", Some(&search_by));
		return format!("{BASE_URL}/page/{page}?{parameters}");
	}

	let mut included = Vec::new();
	let mut excluded = Vec::new();
	let mut include_mode = String::new();
	let mut order = "latest";
	let mut statuses = Vec::new();
	let mut chapters = String::new();
	for filter in filters {
		match filter {
			FilterValue::MultiSelect {
				id,
				included: values,
				excluded: rejected,
			} if id == "genre" => {
				included = values;
				excluded = rejected;
			}
			FilterValue::Select { id, value } if id == "include_mode" => {
				include_mode = value;
			}
			FilterValue::Sort { id, index, .. } if id == "order" => {
				order = sort_value(index);
			}
			FilterValue::MultiSelect { id, included, .. } if id == "status" => {
				statuses = included;
			}
			FilterValue::Select { id, value } if id == "chapters" => {
				chapters = value;
			}
			_ => {}
		}
	}

	let mut parameters = QueryParameters::new();
	parameters.push("filter", Some("1"));
	if !included.is_empty() {
		parameters.push("include", Some(&included.join("_")));
	}
	if !excluded.is_empty() {
		parameters.push("exclude", Some(&excluded.join("_")));
	}
	if include_mode == "or" {
		parameters.push("include_mode", Some("or"));
	}
	if order != "latest" {
		parameters.push("order", Some(order));
	}
	for status in statuses {
		parameters.push("status", Some(&status));
	}
	if !chapters.is_empty() && chapters != "1" {
		parameters.push("chapters", Some(&chapters));
	}
	format!("{BASE_URL}/manga/page/{page}?{parameters}")
}

fn parse_single_result(document: &Document) -> Option<MangaPageResult> {
	let title = document
		.select_first("h1.heading")
		.and_then(|element| non_blank(element.text()))?;
	let href = document
		.select_first("link[rel=canonical]")
		.and_then(|element| attr(&element, "href"))
		.or_else(|| {
			document
				.select_first("meta[property='og:url']")
				.and_then(|element| attr(&element, "content"))
		})?;
	let cover = document
		.select_first("div.media div.cover img")
		.and_then(|image| attr(&image, "abs:src").or_else(|| attr(&image, "src")))
		.map(|url| absolute_url(&url));
	Some(MangaPageResult {
		entries: vec![Manga {
			key: path_key(&href),
			title,
			cover,
			..Default::default()
		}],
		has_next_page: false,
	})
}

fn chapter_url(chapter: &Chapter) -> String {
	let mut url = absolute_url(&chapter.key);
	let server = settings::image_server();
	if !server.trim().is_empty() {
		let mut parameters = QueryParameters::new();
		parameters.push("sv", Some(server.trim()));
		url.push('?');
		url.push_str(&parameters.to_string());
	}
	url
}

impl Source for MangaKatana {
	fn new() -> Self {
		set_rate_limit(2, 1, TimeUnit::Seconds);
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let url = build_search_url(query.as_deref(), page, filters);
		let document = Request::get(url)?.html()?;
		let result = parse_list(&document);
		if result.entries.is_empty()
			&& let Some(single) = parse_single_result(&document)
		{
			return Ok(single);
		}
		Ok(result)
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
				.select_first("h1.heading")
				.and_then(|element| non_blank(element.text()))
			{
				manga.title = title;
			} else if manga.title.trim().is_empty() {
				bail!("The manga title was missing");
			}
			manga.cover = document
				.select_first("div.media div.cover img")
				.and_then(|image| attr(&image, "abs:src").or_else(|| attr(&image, "src")))
				.map(|url| absolute_url(&url));
			manga.authors = collect_text(&document, ".author");
			let summary = document
				.select(".summary > p")
				.map(|elements| {
					elements
						.filter_map(|element| non_blank(element.text()))
						.collect::<Vec<String>>()
						.join("\n")
				})
				.unwrap_or_default();
			let alternate = document
				.select_first(".alt_name")
				.and_then(|element| non_blank(element.text()))
				.unwrap_or_default();
			manga.description = if summary.is_empty() && alternate.is_empty() {
				None
			} else if alternate.is_empty() {
				Some(summary)
			} else if summary.is_empty() {
				Some(format!("Alt name(s): {alternate}"))
			} else {
				Some(format!("{summary}\n\nAlt name(s): {alternate}"))
			};
			manga.status = document
				.select_first(".value.status")
				.and_then(|element| element.text())
				.map(|status| parse_status(&status))
				.unwrap_or(MangaStatus::Unknown);
			let tags = collect_text(&document, ".genres > a").unwrap_or_default();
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
			manga.chapters = document.select("tr:has(.chapter)").map(|elements| {
				elements
					.filter_map(|element| {
						let link = element.select_first(".chapter a")?;
						let href = attr(&link, "abs:href").or_else(|| attr(&link, "href"))?;
						let title = non_blank(link.text());
						let date_uploaded = element
							.select_first(".update_time")
							.and_then(|element| element.text())
							.and_then(|date| {
								parse_date_with_options(
									date.trim(),
									"MMM-dd-yyyy",
									"en_US_POSIX",
									"current",
								)
							});
						Some(Chapter {
							key: path_key(&href),
							title: title.clone(),
							chapter_number: title.as_deref().and_then(parse_number),
							date_uploaded,
							url: Some(absolute_url(&href)),
							..Default::default()
						})
					})
					.collect()
			});
		}
		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let document = Request::get(chapter_url(&chapter))?.html()?;
		let urls = document
			.select("script")
			.map(|scripts| {
				scripts
					.filter_map(|script| script.data())
					.find_map(|script| {
						let urls = page_urls(&script);
						(!urls.is_empty()).then_some(urls)
					})
					.unwrap_or_default()
			})
			.unwrap_or_default();
		if urls.is_empty() {
			bail!("The chapter had no readable pages");
		}
		Ok(urls
			.into_iter()
			.map(|url| Page {
				content: PageContent::url(absolute_url(&url)),
				..Default::default()
			})
			.collect())
	}
}

impl ListingProvider for MangaKatana {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let url = match listing.id.as_str() {
			"latest" => format!("{BASE_URL}/page/{page}"),
			"new" if page == 1 => format!("{BASE_URL}/new-manga"),
			"new" => format!("{BASE_URL}/new-manga/page/{page}"),
			"directory" => format!("{BASE_URL}/manga/page/{page}"),
			_ => bail!("Unknown listing: {}", listing.id),
		};
		Ok(parse_list(&Request::get(url)?.html()?))
	}
}

impl DeepLinkHandler for MangaKatana {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		if !url.starts_with(BASE_URL) && !url.starts_with("https://www.mangakatana.com") {
			return Ok(None);
		}
		let key = path_key(&url);
		let parts: Vec<&str> = key.trim_start_matches('/').split('/').collect();
		if parts.first() != Some(&"manga") || parts.len() < 2 {
			return Ok(None);
		}
		if parts.len() > 2 {
			Ok(Some(DeepLinkResult::Chapter {
				manga_key: format!("/manga/{}", parts[1]),
				key,
			}))
		} else {
			Ok(Some(DeepLinkResult::Manga { key }))
		}
	}
}

impl ImageRequestProvider for MangaKatana {
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", &format!("{BASE_URL}/")))
	}
}

register_source!(
	MangaKatana,
	ListingProvider,
	Home,
	DeepLinkHandler,
	ImageRequestProvider
);

#[cfg(test)]
mod test;
