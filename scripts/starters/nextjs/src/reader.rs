use crate::{
	api::{chapter_url, fetch},
	rsc::{decode, extract},
};
use aidoku::{
	Page, PageContent, Result,
	alloc::{String, Vec},
	prelude::*,
};

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let flight = decode(&fetch(&chapter_url(manga_key, chapter_key))?);
	let pages: Vec<String> = extract(&flight, r#""images":"#)
		.ok_or_else(|| error!("STARTER_NAME sent no pages for this chapter"))?;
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
