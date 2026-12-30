use crate::{
	models::{ChapterItem, Series},
	rsc::{decode, extract},
};
use aidoku::{
	Manga, MangaPageResult, Result,
	alloc::{String, Vec, string::ToString},
	helpers::uri::QueryParameters,
	imports::{
		html::Document,
		net::{Request, Response},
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
	let flight = decode(&html(response)?);
	let series: Vec<Series> = extract(&flight, r#""series":"#)
		.ok_or_else(|| error!("STARTER_NAME sent no series list"))?;
	Ok(MangaPageResult {
		has_next_page: extract(&flight, r#""hasNextPage":"#).unwrap_or(false),
		entries: series.into_iter().map(Into::into).collect(),
	})
}

// One page carries the details and the chapters, so there is nothing to send early.
pub fn update(mut manga: Manga, needs_details: bool, needs_chapters: bool) -> Result<Manga> {
	let flight = decode(&fetch(&series_url(&manga.key))?);
	if needs_details {
		let series: Series = extract(&flight, r#""initialSeries":"#)
			.ok_or_else(|| error!("STARTER_NAME sent no details for this series"))?;
		manga.copy_from(series.into_details());
	}
	if needs_chapters {
		let chapters: Vec<ChapterItem> = extract(&flight, r#""chapters":"#)
			.ok_or_else(|| error!("STARTER_NAME sent no chapters for this series"))?;
		manga.chapters = Some(
			chapters
				.into_iter()
				.map(|chapter| chapter.into_chapter(&manga.key))
				.collect(),
		);
	}
	Ok(manga)
}
