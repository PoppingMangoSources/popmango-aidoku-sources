use crate::api::{chapter_url, fetch};
use aidoku::{Page, PageContent, Result, alloc::Vec, prelude::*};

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	fetch(&chapter_url(manga_key, chapter_key))?
		.select(".reader img")
		.into_iter()
		.flatten()
		.map(|image| {
			let url = image
				.attr("abs:data-src")
				.or_else(|| image.attr("abs:src"))
				.unwrap_or_default();
			if url.is_empty() {
				bail!("This chapter has missing pages");
			}
			Ok(Page {
				content: PageContent::url(url),
				..Default::default()
			})
		})
		.collect()
}
