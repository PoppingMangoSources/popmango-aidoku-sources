#![no_std]
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeLayout, Listing,
	ListingProvider, Manga, MangaPageResult, Page, PageContent, Result, Source,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::QueryParameters,
	prelude::*,
};

mod helpers;
mod home;
mod markdown;
#[cfg(test)]
mod test;

use helpers::{chapter_url, chapters, details, html, list, story_url};

const BASE_URL: &str = "https://www.divinedaolibrary.com";

const SORTS: [&str; 5] = ["relevance", "date", "modified", "title", "comment_count"];

struct DivineDaoLibrary;

impl Source for DivineDaoLibrary {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let mut qs = QueryParameters::new();
		// The story list is a tenth of the search's size, but only sorts
		let mut is_search = query.is_some();
		let mut search = query.unwrap_or_default();
		for filter in filters {
			match filter {
				FilterValue::Sort {
					id,
					index,
					ascending,
				} if index > 0 => {
					qs.push_encoded(&id, SORTS.get(index as usize).copied());
					qs.push_encoded("order", Some(if ascending { "asc" } else { "desc" }));
				}
				FilterValue::Select { id, value } if !value.is_empty() => {
					is_search = true;
					qs.push_encoded(&id, Some(&value));
				}
				FilterValue::Check { id, value } if value > 0 => {
					is_search = true;
					qs.push_encoded(&id, Some("1"));
				}
				// The site's own author filter only knows who posts the stories
				FilterValue::Text { value, .. } => {
					is_search = true;
					search.push(' ');
					search.push_str(&value);
				}
				FilterValue::MultiSelect {
					id,
					included,
					excluded,
				} => {
					is_search = true;
					if !included.is_empty() {
						qs.push_encoded(&id, Some(&included.join(",")));
					}
					if !excluded.is_empty() {
						qs.push_encoded(&format!("ex_{id}"), Some(&excluded.join(",")));
					}
				}
				_ => {}
			}
		}
		if !is_search {
			return list(&format!("{BASE_URL}/stories/page/{page}/?{qs}"));
		}
		qs.push("s", Some(search.trim()));
		qs.push_encoded("post_type", Some("fcn_story"));
		list(&format!("{BASE_URL}/page/{page}/?{qs}"))
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let html = html(&story_url(&manga.key))?;
		if needs_details {
			details(&html, &mut manga)?;
		}
		if needs_chapters {
			manga.chapters = Some(chapters(&html));
		}
		Ok(manga)
	}

	fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let text = html(&chapter_url(&manga.key, &chapter.key))?
			.select_first("#chapter-content > div")
			.map(|content| markdown::parse(&content))
			.filter(|text| !text.is_empty())
			.ok_or_else(|| error!("Chapter text not found"))?;
		Ok(vec![Page {
			content: PageContent::text(text),
			..Default::default()
		}])
	}
}

impl ListingProvider for DivineDaoLibrary {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		list(&match listing.id.as_str() {
			"latest" => format!("{BASE_URL}/stories/page/{page}/"),
			id => format!("{BASE_URL}/collection/{id}/?pg={page}"),
		})
	}
}

impl Home for DivineDaoLibrary {
	fn get_home(&self) -> Result<HomeLayout> {
		home::get_home()
	}
}

impl DeepLinkHandler for DivineDaoLibrary {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		Ok(helpers::keys(&url).map(|(story, chapter)| match chapter {
			Some(chapter) => DeepLinkResult::Chapter {
				manga_key: story.to_string(),
				key: chapter.to_string(),
			},
			None => DeepLinkResult::Manga {
				key: story.to_string(),
			},
		}))
	}
}

register_source!(DivineDaoLibrary, ListingProvider, Home, DeepLinkHandler);
