use crate::{
	Params,
	helpers::{cards, chapter_key, chapter_url, chapters, details, html, novel_key, novel_url},
	home, markdown,
};
use aidoku::{
	Chapter, DeepLinkResult, FilterValue, HomeLayout, Listing, Manga, MangaPageResult, Page,
	PageContent, Result,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::QueryParameters,
	prelude::*,
};

// The value of each option of the sort filter, in order; only some sites have the last one
const SORTS: [&str; 7] = [
	"",
	"title",
	"titlereverse",
	"update",
	"latest",
	"popular",
	"rating",
];

pub trait Impl {
	fn new() -> Self;

	fn params(&self) -> Params;

	fn get_search_manga_list(
		&self,
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let mut qs = QueryParameters::new();
		if query.is_some() {
			qs.push("s", query.as_deref());
		}
		for filter in filters {
			match filter {
				FilterValue::Sort { id, index, .. } => {
					qs.push_encoded(&id, SORTS.get(index as usize).copied());
				}
				FilterValue::Select { id, value } if !value.is_empty() => {
					qs.push_encoded(&id, Some(&value));
				}
				FilterValue::MultiSelect { id, included, .. } => {
					for value in included {
						qs.push(&id, Some(&value));
					}
				}
				_ => {}
			}
		}
		// A search and the novel list are different pages
		if query.is_some() {
			let path = if page > 1 {
				format!("page/{page}/")
			} else {
				String::new()
			};
			return self.parse_list(params, &format!("{}/{path}?{qs}", params.base_url));
		}
		qs.push_encoded("page", Some(&page.to_string()));
		self.parse_list(params, &format!("{}/series/?{qs}", params.base_url))
	}

	fn get_manga_list(
		&self,
		params: &Params,
		listing: Listing,
		page: i32,
	) -> Result<MangaPageResult> {
		self.parse_list(
			params,
			&format!(
				"{}/series/?order={}&page={page}",
				params.base_url, listing.id
			),
		)
	}

	fn parse_list(&self, params: &Params, url: &str) -> Result<MangaPageResult> {
		let html = html(url)?;
		Ok(MangaPageResult {
			entries: cards(params, html.select("article.maindet")),
			has_next_page: html
				.select_first(".hpage a.r, .pagination a.next")
				.is_some(),
		})
	}

	fn get_manga_update(
		&self,
		params: &Params,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let html = html(&novel_url(params, &manga.key))?;
		if needs_details {
			details(params, &html, &mut manga)?;
		}
		if needs_chapters {
			manga.chapters = Some(chapters(params, &html));
		}
		Ok(manga)
	}

	fn get_page_list(&self, params: &Params, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let text = html(&chapter_url(params, &chapter.key))?
			.select_first("div.epcontent")
			.map(|content| markdown::parse(&content))
			.filter(|text| !text.is_empty())
			.ok_or_else(|| error!("Chapter text not found"))?;
		Ok(vec![Page {
			content: PageContent::text(text),
			..Default::default()
		}])
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		home::get_home(params)
	}

	fn handle_deep_link(&self, params: &Params, url: String) -> Result<Option<DeepLinkResult>> {
		if params.novel_path != "/"
			&& let Some(key) = novel_key(params, &url)
		{
			return Ok(Some(DeepLinkResult::Manga { key }));
		}
		let Some(key) = chapter_key(params, &url) else {
			return Ok(None);
		};
		// A chapter's url doesn't name its novel, and can look like one
		let html = html(&chapter_url(params, &key))?;
		if html.select_first(".eplister").is_some() {
			return Ok(Some(DeepLinkResult::Manga { key }));
		}
		Ok(html
			.select_first(".naveps .nvsc a")
			.and_then(|link| novel_key(params, &link.attr("abs:href")?))
			.map(|manga_key| DeepLinkResult::Chapter { manga_key, key }))
	}
}
