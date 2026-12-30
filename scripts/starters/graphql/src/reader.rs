use crate::{
	api::{parse, request},
	models::PagesData,
};
use aidoku::{Page, PageContent, Result, alloc::Vec, prelude::*};
use serde_json::json;

const PAGES_QUERY: &str = "query Pages($slug: String!, $chapter: String!) {
	pages(slug: $slug, chapter: $chapter)
}";

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let variables = json!({ "slug": manga_key, "chapter": chapter_key });
	let pages = parse::<PagesData>(request(PAGES_QUERY, &variables)?.send()?)?.pages;
	if pages.iter().any(|url| url.is_empty()) {
		bail!("This chapter has missing pages");
	}
	Ok(pages
		.into_iter()
		.map(|url| Page {
			content: PageContent::url(url),
			..Default::default()
		})
		.collect())
}
