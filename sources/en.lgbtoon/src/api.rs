use crate::{
	models::{ApiResponse, Title, TitleList},
	settings,
};
use aidoku::{
	Manga, MangaPageResult, Result,
	alloc::{String, Vec, format, string::ToString},
	helpers::uri::QueryParameters,
	imports::net::{Request, Response},
	prelude::*,
};
use serde::de::DeserializeOwned;

pub const BASE_URL: &str = "https://lgbtoon.com";

// Sorts in `filters.json` order; the API has no ascending order.
pub const SORTS: [&str; 5] = [
	"chapter_updated_at:desc",
	"views_7d:desc",
	"created_at:desc",
	"views_total:desc",
	"follows_total:desc",
];

pub struct SearchParams {
	pub query: Option<String>,
	pub sort: &'static str,
	pub types: Vec<String>,
	pub subgenre: Option<String>,
	pub included_tags: Vec<String>,
	pub excluded_tags: Vec<String>,
	pub author: Option<String>,
	pub excluded_creators: Vec<String>,
}

impl SearchParams {
	pub fn new(query: Option<String>) -> Self {
		Self {
			query,
			sort: SORTS[0],
			types: settings::format().into_iter().collect(),
			subgenre: settings::subgenre(),
			included_tags: Vec::new(),
			excluded_tags: settings::excluded_tags(),
			author: None,
			excluded_creators: settings::excluded_creators(),
		}
	}

	pub fn sorted(sort: &'static str) -> Self {
		Self {
			sort,
			..Self::new(None)
		}
	}

	pub fn url(&self, page: i32, limit: u8) -> String {
		let mut query = QueryParameters::new();
		let mut set = |name: &str, value: &str| {
			if !value.is_empty() {
				query.push(name, Some(value));
			}
		};
		if let Some(keyword) = &self.query {
			set("keyword", keyword.trim());
		}
		set("type", &self.types.join(","));
		set("demographics", self.subgenre.as_deref().unwrap_or_default());
		set("tag", &self.included_tags.join(","));
		set("genres_ex", &self.excluded_tags.join(","));
		if let Some(author) = &self.author {
			set("author", author.trim());
		}
		set("sort", self.sort);
		set("page", &page.to_string());
		set("limit", &limit.to_string());
		format!("{BASE_URL}/api/titles?{query}")
	}

	pub fn titles(&self, response: Response) -> Result<(Vec<Title>, bool)> {
		let list = parse::<ApiResponse<TitleList>>(response)?.data;
		let more = list.page < list.total_pages;
		let titles = list
			.items
			.into_iter()
			.filter(|title| !title.by_creator(&self.excluded_creators))
			.collect();
		Ok((titles, more))
	}

	pub fn page(&self, page: i32) -> Result<MangaPageResult> {
		let (titles, has_next_page) = self.titles(Request::get(self.url(page, 24))?.send()?)?;
		Ok(MangaPageResult {
			entries: titles
				.into_iter()
				.filter_map(|title| Manga::try_from(title).ok())
				.collect(),
			has_next_page,
		})
	}
}

fn parse<T: DeserializeOwned>(response: Response) -> Result<T> {
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("LGBToon returned status {status}");
	}
	response.get_json_owned()
}
