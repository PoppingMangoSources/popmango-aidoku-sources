use crate::{
	BASE_URL, CDN_URL,
	helpers::{chapter_name, date},
};
use aidoku::{
	Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, MangaWithChapter,
	alloc::{String, Vec, format, string::ToString},
	helpers::string::PlainText,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NextData<T> {
	pub props: PageProps<T>,
	#[serde(rename = "buildId")]
	pub build_id: String,
}

#[derive(Deserialize)]
pub struct PageProps<T> {
	#[serde(rename = "pageProps")]
	pub page_props: T,
}

#[derive(Deserialize)]
pub struct HomeProps {
	pub home: Sections,
}

#[derive(Deserialize)]
pub struct Sections {
	pub hero: Vec<Novel>,
	pub latest: Vec<Novel>,
	pub popular: Vec<Novel>,
	pub fresh: Vec<Novel>,
}

#[derive(Deserialize)]
pub struct BrowseProps {
	pub listing: NovelPage,
}

#[derive(Deserialize)]
pub struct SearchProps {
	pub result: NovelPage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovelPage {
	items: Vec<Novel>,
	page: i32,
	total_pages: i32,
}

impl From<NovelPage> for MangaPageResult {
	fn from(page: NovelPage) -> Self {
		Self {
			has_next_page: page.page < page.total_pages,
			entries: page.items.into_iter().map(Into::into).collect(),
		}
	}
}

#[derive(Deserialize)]
pub struct Named {
	name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Novel {
	slug: String,
	title: String,
	cover_key: Option<String>,
	cover_original: Option<String>,
	status: Option<String>,
	latest_chapter_number: Option<f32>,
	latest_chapter_title: Option<String>,
	latest_chapter_at: Option<String>,
	author_name: Option<String>,
	excerpt: Option<String>,
	genre_names: Option<Vec<String>>,
	// Only on a novel's own page
	author: Option<Named>,
	description: Option<String>,
	genres: Option<Vec<Named>>,
	tags: Option<Vec<Named>>,
	is_adult: Option<bool>,
}

fn rating(genres: &[String], adult: bool) -> ContentRating {
	let has = |names: &[&str]| genres.iter().any(|genre| names.contains(&genre.as_str()));
	if adult || has(&["Adult", "Smut"]) {
		ContentRating::NSFW
	} else if has(&["Ecchi", "Mature"]) {
		ContentRating::Suggestive
	} else {
		ContentRating::Unknown
	}
}

impl From<Novel> for Manga {
	fn from(novel: Novel) -> Self {
		Self {
			key: novel.slug,
			title: novel.title,
			cover: novel
				.cover_key
				.map(|key| format!("{CDN_URL}/{key}-480.webp"))
				.or(novel.cover_original.filter(|url| url.starts_with("http"))),
			status: match novel.status.as_deref() {
				Some("ONGOING") => MangaStatus::Ongoing,
				Some("COMPLETED") => MangaStatus::Completed,
				Some("HIATUS") => MangaStatus::Hiatus,
				Some("DROPPED") => MangaStatus::Cancelled,
				_ => MangaStatus::Unknown,
			},
			..Default::default()
		}
	}
}

impl Novel {
	pub fn into_featured(mut self) -> Manga {
		let description = self.excerpt.take();
		let authors = self.author_name.take().map(|name| [name].into());
		let tags = self.genre_names.take();
		Manga {
			description,
			authors,
			content_rating: rating(tags.as_deref().unwrap_or_default(), false),
			tags,
			..self.into()
		}
	}

	pub fn into_update(mut self) -> Option<MangaWithChapter> {
		let number = self.latest_chapter_number?;
		let chapter = Item {
			number,
			title: self.latest_chapter_title.take(),
			created_at: self.latest_chapter_at.take(),
		};
		Some(MangaWithChapter {
			manga: self.into(),
			chapter: chapter.into(),
		})
	}

	pub fn into_details(mut self) -> Manga {
		let names = |list: Option<Vec<Named>>| -> Vec<String> {
			list.into_iter().flatten().map(|item| item.name).collect()
		};
		let mut tags = names(self.genres.take());
		let content_rating = rating(&tags, self.is_adult == Some(true));
		tags.extend(names(self.tags.take()));
		// Plain text, one break to a line
		let description = self
			.description
			.take()
			.map(|text| text.trim().escape_markdown().replace('\n', "  \n"));
		let authors = self.author.take().map(|author| [author.name].into());
		let url = Some(format!("{BASE_URL}/novel/{}", self.slug));
		Manga {
			authors,
			description,
			url,
			tags: Some(tags),
			content_rating,
			..self.into()
		}
	}
}

#[derive(Deserialize)]
pub struct NovelProps {
	pub novel: Novel,
	pub toc: Toc,
}

#[derive(Deserialize)]
pub struct TocPage {
	#[serde(rename = "pageProps")]
	pub page_props: TocProps,
}

#[derive(Deserialize)]
pub struct TocProps {
	pub toc: Toc,
}

#[derive(Deserialize)]
pub struct Toc {
	pub items: Vec<Item>,
	pub ranges: Vec<Range>,
}

#[derive(Deserialize)]
pub struct Range {
	pub page: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
	number: f32,
	title: Option<String>,
	created_at: Option<String>,
}

impl From<Item> for Chapter {
	fn from(item: Item) -> Self {
		let mut chapter = Self {
			key: item.number.to_string(),
			date_uploaded: item.created_at.as_deref().and_then(date),
			..Default::default()
		};
		match item.title {
			Some(title) => chapter_name(&mut chapter, title),
			None => chapter.chapter_number = Some(item.number),
		}
		chapter
	}
}

#[derive(Deserialize)]
pub struct ChapterProps {
	pub data: ChapterData,
}

#[derive(Deserialize)]
pub struct ChapterData {
	pub chapter: ChapterText,
}

#[derive(Deserialize)]
pub struct ChapterText {
	pub paragraphs: Vec<String>,
}
