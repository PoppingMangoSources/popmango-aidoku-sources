use aidoku::{
	Chapter, Manga, MangaPageResult, MangaStatus, Result, Viewer,
	alloc::{String, Vec, string::ToString},
	helpers::uri::QueryParameters,
	imports::{
		html::{Document, Element},
		net::{Request, Response},
		std::parse_date_with_options,
	},
	prelude::*,
};

pub const BASE_URL: &str = "https://example.com";

// In `filters.json` order.
pub const SORTS: [&str; 3] = ["updated", "popular", "new"];

pub fn series_url(key: &str) -> String {
	format!("{BASE_URL}/series/{key}")
}

pub fn chapter_url(manga_key: &str, key: &str) -> String {
	format!("{BASE_URL}/series/{manga_key}/{key}")
}

pub fn parse_path(url: &str) -> Option<(&str, Option<&str>)> {
	let path = url.strip_prefix(BASE_URL)?.strip_prefix("/series/")?;
	let path = path.split(['?', '#']).next()?.trim_end_matches('/');
	match path.split_once('/') {
		Some((manga, chapter)) if !manga.is_empty() && !chapter.contains('/') => {
			Some((manga, Some(chapter)))
		}
		None if !path.is_empty() => Some((path, None)),
		_ => None,
	}
}

pub fn html(response: &Response) -> Result<Document> {
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("STARTER_NAME answered with HTTP {status}");
	}
	Ok(response.get_html()?)
}

pub fn fetch(url: &str) -> Result<Document> {
	html(
		&Request::get(url)?
			.header("Referer", &format!("{BASE_URL}/"))
			.send()?,
	)
}

pub fn search_request(query: Option<&str>, sort: &str, page: i32) -> Result<Request> {
	let mut params = QueryParameters::new();
	if query.is_some() {
		params.push("q", query);
	}
	params.push_encoded("sort", Some(sort));
	params.push_encoded("page", Some(&page.to_string()));
	Ok(Request::get(format!("{BASE_URL}/series?{params}"))?
		.header("Referer", &format!("{BASE_URL}/")))
}

pub fn search_page(response: &Response) -> Result<MangaPageResult> {
	let page = html(response)?;
	Ok(MangaPageResult {
		entries: page
			.select(".series-card")
			.into_iter()
			.flatten()
			.filter_map(|card| parse_card(&card))
			.collect(),
		has_next_page: page.select_first("a[rel=next]").is_some(),
	})
}

fn parse_card(card: &Element) -> Option<Manga> {
	let link = card.select_first("a[href*='/series/']")?;
	Some(Manga {
		key: parse_path(&link.attr("abs:href")?)?.0.into(),
		title: card.select_first(".title")?.text()?,
		cover: card
			.select_first("img")
			.and_then(|image| image.attr("abs:data-src").or_else(|| image.attr("abs:src"))),
		..Default::default()
	})
}

fn texts(page: &Document, selector: &str) -> Option<Vec<String>> {
	let values: Vec<String> = page
		.select(selector)?
		.filter_map(|item| item.text())
		.filter(|text| !text.is_empty())
		.collect();
	(!values.is_empty()).then_some(values)
}

// One page carries the details and the chapters, so there is nothing to send early.
pub fn update(mut manga: Manga, needs_details: bool, needs_chapters: bool) -> Result<Manga> {
	let page = fetch(&series_url(&manga.key))?;
	if needs_details {
		manga.title = page
			.select_first("h1")
			.and_then(|title| title.text())
			.ok_or_else(|| error!("STARTER_NAME has no such series"))?;
		manga.cover = page
			.select_first(".cover img")
			.and_then(|image| image.attr("abs:src"));
		manga.authors = texts(&page, ".author a");
		manga.description = page
			.select_first(".description")
			.and_then(|text| text.text());
		manga.url = Some(series_url(&manga.key));
		manga.tags = texts(&page, ".genres a");
		manga.status = match page
			.select_first(".status")
			.and_then(|status| status.text())
			.as_deref()
		{
			Some("Ongoing") => MangaStatus::Ongoing,
			Some("Completed") => MangaStatus::Completed,
			Some("Hiatus") => MangaStatus::Hiatus,
			_ => MangaStatus::Unknown,
		};
		manga.viewer = match page
			.select_first(".type")
			.and_then(|kind| kind.text())
			.as_deref()
		{
			Some("Manhwa" | "Manhua") => Viewer::Webtoon,
			Some("Manga") => Viewer::RightToLeft,
			_ => Viewer::Unknown,
		};
	}
	if needs_chapters {
		manga.chapters = Some(
			page.select(".chapters a")
				.into_iter()
				.flatten()
				.filter_map(|row| parse_chapter(&row))
				.collect(),
		);
	}
	Ok(manga)
}

fn parse_chapter(row: &Element) -> Option<Chapter> {
	let url = row.attr("abs:href")?;
	let (manga_key, chapter_key) = parse_path(&url)?;
	let key: String = chapter_key?.into();
	Some(Chapter {
		url: Some(chapter_url(manga_key, &key)),
		chapter_number: row
			.select_first(".number")
			.and_then(|number| number.text())
			.and_then(|text| text.trim_start_matches("Chapter ").parse().ok()),
		date_uploaded: row
			.select_first("time")
			.and_then(|time| time.attr("datetime"))
			.and_then(|date| {
				parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ssXXX", "en_US_POSIX", "UTC")
			}),
		key,
		..Default::default()
	})
}
