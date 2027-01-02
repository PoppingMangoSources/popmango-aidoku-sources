#![no_std]
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeLayout, Listing,
	ListingProvider, Manga, MangaPageResult, Page, PageContent, Result, Source,
	alloc::{String, Vec, vec},
	helpers::{
		string::PlainText,
		uri::{QueryParameters, encode_uri_component},
	},
	prelude::*,
};

mod helpers;
mod home;
mod models;
#[cfg(test)]
mod test;

use helpers::{chapters, next_data};
use models::{BrowseProps, ChapterProps, NovelProps, SearchProps};

const BASE_URL: &str = "https://readnovel.eu";
const CDN_URL: &str = "https://cdn.wuxiaworld.eu";

const SORTS: [&str; 9] = [
	"popular", "monthly", "views", "trending", "rating", "latest", "new", "chapters", "name",
];

struct ReadNovel;

impl Source for ReadNovel {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		// The site's search takes no filters or sort
		if let Some(query) = query {
			let query = encode_uri_component(query);
			let props: SearchProps = next_data(&format!("/search/{query}?page={page}"))?.0;
			return Ok(props.result.into());
		}
		let mut qs = QueryParameters::new();
		for filter in filters {
			match filter {
				FilterValue::Sort { id, index, .. } => {
					qs.push_encoded(&id, SORTS.get(index as usize).copied());
				}
				FilterValue::Select { id, value } if !value.is_empty() => {
					qs.push_encoded(&id, Some(&value));
				}
				FilterValue::Check { id, value } if value > 0 => {
					qs.push_encoded(&id, Some("any"));
				}
				FilterValue::MultiSelect {
					id,
					included,
					excluded,
				} => {
					if !included.is_empty() {
						qs.push_encoded(&id, Some(&included.join(",")));
					}
					if !excluded.is_empty() {
						qs.push_encoded(&format!("x{id}"), Some(&excluded.join(",")));
					}
				}
				_ => {}
			}
		}
		qs.push_encoded("page", Some(&format!("{page}")));
		let props: BrowseProps = next_data(&format!("/browse?{qs}"))?.0;
		Ok(props.listing.into())
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let (NovelProps { novel, toc }, build_id) = next_data(&format!("/novel/{}", manga.key))?;
		if needs_details {
			manga.copy_from(novel.into_details());
		}
		if needs_chapters {
			manga.chapters = Some(chapters(&manga.key, toc, &build_id)?);
		}
		Ok(manga)
	}

	fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let props: ChapterProps = next_data(&format!("/chapter/{}-{}", manga.key, chapter.key))?.0;
		// Paragraphs are plain text
		let text = props
			.data
			.chapter
			.paragraphs
			.iter()
			.map(|paragraph| paragraph.escape_markdown())
			.collect::<Vec<_>>()
			.join("\n\n");
		if text.is_empty() {
			bail!("This chapter has no text");
		}
		Ok(vec![Page {
			content: PageContent::text(text),
			..Default::default()
		}])
	}
}

impl ListingProvider for ReadNovel {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let props: BrowseProps = next_data(&format!("/browse?sort={}&page={page}", listing.id))?.0;
		Ok(props.listing.into())
	}
}

impl Home for ReadNovel {
	fn get_home(&self) -> Result<HomeLayout> {
		home::get_home()
	}
}

impl DeepLinkHandler for ReadNovel {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		let Some(path) = url
			.strip_prefix(BASE_URL)
			.and_then(|path| path.split(['?', '#']).next())
		else {
			return Ok(None);
		};
		let path = path.trim_end_matches('/');
		if let Some(slug) = path.strip_prefix("/novel/") {
			return Ok(Some(DeepLinkResult::Manga { key: slug.into() }));
		}
		Ok(path
			.strip_prefix("/chapter/")
			.and_then(|path| path.rsplit_once('-'))
			.map(|(slug, number)| DeepLinkResult::Chapter {
				manga_key: slug.into(),
				key: number.into(),
			}))
	}
}

register_source!(ReadNovel, ListingProvider, Home, DeepLinkHandler);
