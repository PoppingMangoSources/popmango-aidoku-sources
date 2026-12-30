use crate::models::{ChapterList, Series, SeriesList};
use aidoku::{
	Manga, MangaPageResult, Result,
	alloc::{String, string::ToString},
	helpers::uri::QueryParameters,
	imports::{
		net::{Request, Response},
		std::send_partial_result,
	},
	prelude::*,
};
use serde::de::DeserializeOwned;

pub const BASE_URL: &str = "https://example.com";
pub const API_URL: &str = "https://example.com/api";
const PAGE_SIZE: i32 = 24;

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

pub fn get(path: &str) -> Result<Request> {
	Ok(Request::get(format!("{API_URL}{path}"))?
		.header("Accept", "application/json")
		.header("Referer", &format!("{BASE_URL}/")))
}

pub fn parse<T: DeserializeOwned>(response: Response) -> Result<T> {
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("STARTER_NAME answered with HTTP {status}");
	}
	response.get_json_owned()
}

pub fn search_request(query: Option<&str>, sort: &str, page: i32) -> Result<Request> {
	let mut params = QueryParameters::new();
	if query.is_some() {
		params.push("q", query);
	}
	params.push_encoded("sort", Some(sort));
	params.push_encoded("page", Some(&page.to_string()));
	params.push_encoded("limit", Some(&PAGE_SIZE.to_string()));
	get(&format!("/series?{params}"))
}

pub fn search_page(response: Response) -> Result<MangaPageResult> {
	let list = parse::<SeriesList>(response)?;
	Ok(MangaPageResult {
		has_next_page: list.page < list.total_pages,
		entries: list.data.into_iter().map(Into::into).collect(),
	})
}

pub fn update(mut manga: Manga, needs_details: bool, needs_chapters: bool) -> Result<Manga> {
	if needs_details {
		let series = parse::<Series>(get(&format!("/series/{}", manga.key))?.send()?)?;
		manga.copy_from(series.into_details());
		if needs_chapters {
			send_partial_result(&manga);
		}
	}
	if needs_chapters {
		let list =
			parse::<ChapterList>(get(&format!("/series/{}/chapters", manga.key))?.send()?)?;
		manga.chapters = Some(
			list.chapters
				.into_iter()
				.map(|chapter| chapter.into_chapter(&manga.key))
				.collect(),
		);
	}
	Ok(manga)
}
