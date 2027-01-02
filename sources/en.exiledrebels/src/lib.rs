#![no_std]
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeLayout, Manga,
	MangaPageResult, Page, PageContent, Result, Source,
	alloc::{String, Vec, vec},
	helpers::uri::QueryParameters,
	imports::net::Request,
	prelude::*,
};

mod helpers;
mod home;
mod markdown;
mod models;
#[cfg(test)]
mod test;

use helpers::{cards, chapter_post, chapters, checked, details, novel_slug, novels, slug};
use models::Entry;

const BASE_URL: &str = "https://exiledrebelsscanlations.com";

const SORTS: [&str; 3] = ["date", "modified", "title"];

struct ExiledRebels;

// A genre is a menu of novels on the site
fn genre(name: &str) -> Result<String> {
	let html = checked(Request::get(BASE_URL)?.send()?)?.get_html()?;
	let slugs: Vec<String> = html
		.select("li.menu-item-has-children")
		.into_iter()
		.flatten()
		.find(|menu| {
			menu.select_first("a")
				.and_then(|link| link.text())
				.as_deref() == Some(name)
		})
		.and_then(|menu| menu.select(".sub-menu a"))
		.into_iter()
		.flatten()
		.filter_map(|link| novel_slug(&link.attr("href")?).map(Into::into))
		.collect();
	if slugs.is_empty() {
		bail!("The site has no {name} menu");
	}
	Ok(slugs.join(","))
}

impl Source for ExiledRebels {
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
		// The novels are the pages under this one
		qs.push_encoded("parent", Some("7878"));
		qs.push_encoded("per_page", Some("20"));
		qs.push_encoded("page", Some(&format!("{page}")));
		if query.is_some() {
			qs.push("search", query.as_deref());
		}
		for filter in filters {
			match filter {
				FilterValue::Sort {
					id,
					index,
					ascending,
				} => {
					qs.push_encoded(&id, SORTS.get(index as usize).copied());
					qs.push_encoded("order", Some(if ascending { "asc" } else { "desc" }));
				}
				FilterValue::Select { id, value } if !value.is_empty() => {
					qs.push_encoded(&id, Some(&genre(&value)?));
				}
				_ => {}
			}
		}
		let response = checked(novels(&qs)?.send()?)?;
		let pages = response
			.get_header("X-WP-TotalPages")
			.and_then(|pages| pages.parse().ok())
			.unwrap_or(page);
		Ok(MangaPageResult {
			entries: cards(response.get_json_owned()?),
			has_next_page: page < pages,
		})
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let mut qs = QueryParameters::new();
		qs.push("slug", Some(&manga.key));
		let entry = checked(novels(&qs)?.send()?)?
			.get_json_owned::<Vec<Entry>>()?
			.into_iter()
			.next()
			.ok_or_else(|| error!("Novel not found"))?;
		let html = entry
			.html()
			.ok_or_else(|| error!("The novel's page is empty"))?;
		let chapters = chapters(&html);
		if needs_details {
			details(&mut manga, &html, true);
			manga.url = Some(format!("{BASE_URL}/novels/{}/", manga.key));
			if let Some(card) = entry.into_card(Some(&html)) {
				manga.title = card.title;
				manga.cover = card.cover.or(manga.cover);
			}
			// Some new novels have their cover only on their chapters
			if manga.cover.is_none()
				&& let Some(latest) = chapters.first()
				&& let Ok(Some(post)) = chapter_post(&latest.key)
			{
				manga.cover = post.manga.cover;
			}
		}
		if needs_chapters {
			manga.chapters = Some(chapters);
		}
		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let html =
			checked(Request::get(format!("{BASE_URL}/{}/", chapter.key))?.send()?)?.get_html()?;
		let text = html
			.select_first("#wtr-content, .entry-content")
			.map(|content| markdown::parse(&content))
			.filter(|text| !text.is_empty())
			.ok_or_else(|| error!("Chapter text not found"))?;
		Ok(vec![Page {
			content: PageContent::text(text),
			..Default::default()
		}])
	}
}

impl Home for ExiledRebels {
	fn get_home(&self) -> Result<HomeLayout> {
		home::get_home()
	}
}

impl DeepLinkHandler for ExiledRebels {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		if let Some(slug) = novel_slug(&url) {
			return Ok(Some(DeepLinkResult::Manga { key: slug.into() }));
		}
		let Some(slug) = slug(&url) else {
			return Ok(None);
		};
		// A chapter's address doesn't name its novel
		Ok(chapter_post(slug)?.map(|post| DeepLinkResult::Chapter {
			manga_key: post.manga.key,
			key: post.chapter.key,
		}))
	}
}

register_source!(ExiledRebels, Home, DeepLinkHandler);
