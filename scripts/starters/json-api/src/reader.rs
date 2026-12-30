use crate::{
	api::{get, parse},
	models::ReaderPages,
};
use aidoku::{Page, PageContent, Result, alloc::Vec, prelude::*};

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let path = format!("/series/{manga_key}/chapters/{chapter_key}/pages");
	let list = parse::<ReaderPages>(get(&path)?.send()?)?;
	if list.pages.iter().any(|url| url.is_empty()) {
		bail!("This chapter has missing pages");
	}
	Ok(list
		.pages
		.into_iter()
		.map(|url| Page {
			content: PageContent::url(url),
			..Default::default()
		})
		.collect())
}
