use crate::{
	models::{ApiResponse, Title},
	settings,
};
use aidoku::{
	Manga, MangaPageResult, Result,
	alloc::{String, Vec, format, string::ToString},
	helpers::uri::QueryParameters,
	imports::net::Request,
	prelude::*,
};
use serde::de::DeserializeOwned;

pub const BASE_URL: &str = "https://baetoon.com";

// Sorts in `filters.json` order; the API has no ascending order.
pub const SORTS: [&str; 5] = [
	"recent-add",
	"lastest-updates",
	"most-view",
	"top-rates",
	"a-z",
];

pub struct Exclusions {
	pub tags: Vec<String>,
	pub authors: Vec<String>,
}

impl Exclusions {
	pub fn new() -> Self {
		Self {
			tags: settings::excluded_tags(),
			authors: settings::excluded_authors(),
		}
	}

	// The API has no exclusion parameters.
	pub fn allows(&self, title: &Title) -> bool {
		!title.has_any_tag(&self.tags) && !title.by_author(&self.authors)
	}
}

pub struct SearchParams {
	pub query: Option<String>,
	pub sort: &'static str,
	pub tag: Option<String>,
	pub author: Option<String>,
	pub keywords: Option<String>,
	pub exclusions: Exclusions,
}

impl SearchParams {
	pub fn new(query: Option<String>) -> Self {
		Self {
			query,
			sort: SORTS[0],
			tag: None,
			author: None,
			keywords: None,
			exclusions: Exclusions::new(),
		}
	}

	pub fn sorted(sort: &'static str) -> Self {
		Self {
			sort,
			..Self::new(None)
		}
	}

	pub fn url(&self, page: i32) -> String {
		let mut query = QueryParameters::new();
		let mut set = |name: &str, value: Option<&str>| {
			if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
				query.push(name, Some(value));
			}
		};
		set("text", self.query.as_deref());
		set("tag", self.tag.as_deref());
		set("author", self.author.as_deref());
		set("keywords", self.keywords.as_deref());
		query.push_encoded("sort", Some(self.sort));
		query.push_encoded("page", Some(&page.to_string()));
		query.push_encoded("limit", Some("24"));
		format!("{BASE_URL}/api/titles/search?{query}")
	}

	pub fn page(&self, page: i32) -> Result<MangaPageResult> {
		let response: ApiResponse<Vec<Title>> = get(&self.url(page))?;
		Ok(MangaPageResult {
			entries: response
				.data
				.into_iter()
				.filter(|title| self.exclusions.allows(title))
				.filter_map(|title| Manga::try_from(title).ok())
				.collect(),
			has_next_page: response
				.pagination
				.is_some_and(|pagination| pagination.page < pagination.total_pages),
		})
	}
}

pub fn get<T: DeserializeOwned>(url: &str) -> Result<T> {
	let response = Request::get(url)?.send()?;
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("BaeToon returned status {status}");
	}
	response.get_json_owned()
}
