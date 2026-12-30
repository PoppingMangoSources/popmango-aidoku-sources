use crate::models::{ChaptersData, GraphQLResponse, SearchData, Series, SeriesData};
use aidoku::{
	Manga, MangaPageResult, Result,
	alloc::string::{String, ToString},
	imports::{
		net::{Request, Response},
		std::send_partial_result,
	},
	prelude::*,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub const BASE_URL: &str = "https://example.com";
pub const API_URL: &str = "https://example.com/graphql";
const PAGE_SIZE: i32 = 24;

// In `filters.json` order.
pub const SORTS: [&str; 3] = ["updated", "popular", "new"];

// What a card shows; the details query asks for the rest.
const SEARCH_QUERY: &str = "query Search($query: String, $sort: String, $page: Int, $limit: Int) {
	series(query: $query, sort: $sort, page: $page, limit: $limit) {
		items { slug title cover status isAdult }
		hasNextPage
	}
}";

const SERIES_QUERY: &str = "query Series($slug: String!) {
	entry(slug: $slug) { slug title cover description status type isAdult authors genres }
}";

const CHAPTERS_QUERY: &str = "query Chapters($slug: String!) {
	entry(slug: $slug) { chapters { id title number createdAt locked } }
}";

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

pub fn request(query: &str, variables: &Value) -> Result<Request> {
	Ok(Request::post(API_URL)?
		.header("Content-Type", "application/json")
		.header("Referer", &format!("{BASE_URL}/"))
		.body(json!({ "query": query, "variables": variables }).to_string()))
}

// GraphQL reports its errors in the body of a 200.
pub fn parse<T: DeserializeOwned>(response: Response) -> Result<T> {
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("STARTER_NAME answered with HTTP {status}");
	}
	let response: GraphQLResponse<T> = response.get_json_owned()?;
	if let Some(error) = response.errors.into_iter().next() {
		bail!("STARTER_NAME: {}", error.message);
	}
	response
		.data
		.ok_or_else(|| error!("STARTER_NAME sent no data"))
}

pub fn search_request(query: Option<&str>, sort: &str, page: i32) -> Result<Request> {
	request(
		SEARCH_QUERY,
		&json!({ "query": query, "sort": sort, "page": page, "limit": PAGE_SIZE }),
	)
}

pub fn search_page(response: Response) -> Result<MangaPageResult> {
	let list = parse::<SearchData>(response)?.series;
	Ok(MangaPageResult {
		has_next_page: list.has_next_page,
		entries: list.items.into_iter().map(Into::into).collect(),
	})
}

pub fn update(mut manga: Manga, needs_details: bool, needs_chapters: bool) -> Result<Manga> {
	let slug = json!({ "slug": manga.key });
	if needs_details {
		let series: Series =
			parse::<SeriesData>(request(SERIES_QUERY, &slug)?.send()?)?.entry;
		manga.copy_from(series.into_details());
		if needs_chapters {
			send_partial_result(&manga);
		}
	}
	if needs_chapters {
		let entry = parse::<ChaptersData>(request(CHAPTERS_QUERY, &slug)?.send()?)?.entry;
		manga.chapters = Some(
			entry
				.chapters
				.into_iter()
				.map(|chapter| chapter.into_chapter(&manga.key))
				.collect(),
		);
	}
	Ok(manga)
}
