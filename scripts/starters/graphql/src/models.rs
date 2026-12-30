use crate::api::{chapter_url, series_url};
use aidoku::{
	Chapter, ContentRating, Manga, MangaStatus, Viewer,
	alloc::{String, Vec},
	imports::std::parse_date_with_options,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct GraphQLResponse<T> {
	pub data: Option<T>,
	#[serde(default)]
	pub errors: Vec<GraphQLError>,
}

#[derive(Deserialize)]
pub struct GraphQLError {
	pub message: String,
}

#[derive(Deserialize)]
pub struct SearchData {
	pub series: SeriesList,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesList {
	pub items: Vec<Series>,
	pub has_next_page: bool,
}

#[derive(Deserialize)]
pub struct SeriesData {
	pub entry: Series,
}

#[derive(Deserialize)]
pub struct ChaptersData {
	pub entry: ChapterList,
}

#[derive(Deserialize)]
pub struct ChapterList {
	pub chapters: Vec<ChapterItem>,
}

#[derive(Deserialize)]
pub struct PagesData {
	pub pages: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Series {
	slug: String,
	title: String,
	cover: Option<String>,
	description: Option<String>,
	status: Option<String>,
	#[serde(rename = "type")]
	kind: Option<String>,
	#[serde(default)]
	is_adult: bool,
	#[serde(default)]
	authors: Vec<String>,
	#[serde(default)]
	genres: Vec<String>,
}

impl Series {
	pub fn into_details(mut self) -> Manga {
		self.genres.sort_unstable();
		Manga {
			authors: Some(core::mem::take(&mut self.authors)),
			description: self.description.take(),
			url: Some(series_url(&self.slug)),
			tags: Some(core::mem::take(&mut self.genres)),
			viewer: match self.kind.as_deref() {
				Some("Manhwa" | "Manhua" | "Webtoon") => Viewer::Webtoon,
				Some("Manga") => Viewer::RightToLeft,
				_ => Viewer::Unknown,
			},
			..self.into()
		}
	}
}

// What a card shows, and nothing else.
impl From<Series> for Manga {
	fn from(series: Series) -> Self {
		Self {
			key: series.slug,
			title: series.title,
			cover: series.cover,
			status: match series.status.as_deref() {
				Some("ongoing") => MangaStatus::Ongoing,
				Some("completed") => MangaStatus::Completed,
				Some("hiatus") => MangaStatus::Hiatus,
				Some("cancelled") => MangaStatus::Cancelled,
				_ => MangaStatus::Unknown,
			},
			// A flag that isn't set doesn't make a series safe.
			content_rating: if series.is_adult {
				ContentRating::NSFW
			} else {
				ContentRating::Unknown
			},
			..Default::default()
		}
	}
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterItem {
	id: String,
	title: Option<String>,
	number: Option<f32>,
	created_at: Option<String>,
	#[serde(default)]
	locked: bool,
}

impl ChapterItem {
	pub fn into_chapter(self, manga_key: &str) -> Chapter {
		Chapter {
			url: Some(chapter_url(manga_key, &self.id)),
			key: self.id,
			title: self.title.filter(|title| !title.is_empty()),
			chapter_number: self.number,
			date_uploaded: self.created_at.and_then(|date| {
				parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ssXXX", "en_US_POSIX", "UTC")
			}),
			locked: self.locked,
			..Default::default()
		}
	}
}
