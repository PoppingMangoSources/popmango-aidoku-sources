use crate::api::BASE_URL;
use aidoku::{
	AidokuError, Chapter, ContentRating, HashMap, Manga, MangaStatus, MangaWithChapter, Result,
	Viewer,
	alloc::{String, Vec, format, vec},
	imports::{html::Html, std::parse_date_with_options},
	prelude::*,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ApiResponse<T> {
	pub data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TitleList {
	pub items: Vec<Title>,
	pub page: i32,
	pub total_pages: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Title {
	slug: Option<String>,
	title: Option<String>,
	cover: Option<String>,
	#[serde(default)]
	tags: Vec<String>,
	author: Option<String>,
	synopsis: Option<String>,
	status: Option<String>,
	#[serde(default)]
	is18plus: bool,
	chapter_href: Option<String>,
	latest_chapter_num: Option<f32>,
	updated_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
	slug: String,
	title: String,
	poster: Option<String>,
	#[serde(rename = "type")]
	kind: Option<String>,
	status: Option<String>,
	content_rating: Option<String>,
	#[serde(default)]
	is18plus: bool,
	#[serde(default)]
	genres: Vec<Entity>,
	#[serde(default)]
	themes: Vec<Entity>,
	#[serde(default)]
	authors: Vec<Entity>,
	#[serde(default)]
	artists: Vec<Entity>,
	synopsis_html: Option<String>,
	#[serde(default)]
	pub chapters: Vec<ChapterItem>,
}

#[derive(Deserialize)]
struct Entity {
	title: String,
}

#[derive(Deserialize)]
pub struct ChapterItem {
	id: String,
	number: f32,
	name: Option<String>,
	source: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reader {
	pub chapter_id: String,
	pub initial_pages: Vec<String>,
}

fn status(value: Option<&str>) -> MangaStatus {
	match value.map(str::to_lowercase).as_deref() {
		Some("ongoing" | "releasing") => MangaStatus::Ongoing,
		Some("completed" | "finished") => MangaStatus::Completed,
		Some("on_hiatus") => MangaStatus::Hiatus,
		Some("discontinued") => MangaStatus::Cancelled,
		_ => MangaStatus::Unknown,
	}
}

fn manga_url(slug: &str) -> String {
	format!("{BASE_URL}/title/{slug}")
}

// The site fills empty credits with "Updating".
fn names(values: impl Iterator<Item = String>) -> Option<Vec<String>> {
	let mut names: Vec<String> = Vec::new();
	for value in values {
		let name = value.trim();
		if !name.is_empty() && name != "Updating" && !names.iter().any(|known| known == name) {
			names.push(name.into());
		}
	}
	(!names.is_empty()).then_some(names)
}

impl Title {
	pub fn by_creator(&self, creators: &[String]) -> bool {
		self.author.as_deref().is_some_and(|author| {
			author
				.split(',')
				.any(|name| creators.contains(&name.trim().to_lowercase()))
		})
	}

	pub fn into_featured(mut self) -> Result<Manga> {
		let mut tags = core::mem::take(&mut self.tags);
		let authors = self.author.take();
		let description = self.synopsis.take();
		let mut manga = Manga::try_from(self)?;
		tags.sort_unstable();
		tags.dedup();
		manga.tags = Some(tags);
		manga.authors = authors.and_then(|author| names(author.split(',').map(String::from)));
		manga.description = description.filter(|text| !text.trim().is_empty());
		Ok(manga)
	}

	pub fn into_latest(mut self) -> Option<MangaWithChapter> {
		let key = self.chapter_href.take()?.rsplit('/').next()?.into();
		let chapter = Chapter {
			key,
			chapter_number: self.latest_chapter_num,
			date_uploaded: self.updated_at.take().and_then(|date| {
				parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")
			}),
			..Default::default()
		};
		Some(MangaWithChapter {
			manga: Manga::try_from(self).ok()?,
			chapter,
		})
	}
}

impl TryFrom<Title> for Manga {
	type Error = AidokuError;

	fn try_from(title: Title) -> Result<Self> {
		let (Some(key), Some(name)) = (
			title.slug.filter(|slug| !slug.is_empty()),
			title.title.filter(|name| !name.trim().is_empty()),
		) else {
			bail!("Series has no key or title");
		};
		Ok(Manga {
			key,
			title: name,
			cover: title.cover,
			status: status(title.status.as_deref()),
			content_rating: if title.is18plus {
				ContentRating::NSFW
			} else {
				ContentRating::Unknown
			},
			..Default::default()
		})
	}
}

impl From<Detail> for Manga {
	fn from(detail: Detail) -> Self {
		let mut tags: Vec<_> = detail
			.genres
			.into_iter()
			.chain(detail.themes)
			.map(|entity| entity.title)
			.collect();
		tags.sort_unstable();
		tags.dedup();
		let viewer = match detail.kind.as_deref().map(str::to_lowercase).as_deref() {
			Some("manhwa" | "manhua") => Viewer::Webtoon,
			_ if tags.iter().any(|tag| tag == "Long Strip") => Viewer::Webtoon,
			Some("manga") => Viewer::RightToLeft,
			_ => Viewer::Unknown,
		};
		let content_rating = match detail.content_rating.as_deref() {
			_ if detail.is18plus => ContentRating::NSFW,
			Some("safe") => ContentRating::Safe,
			Some("suggestive") => ContentRating::Suggestive,
			Some("erotica" | "pornographic") => ContentRating::NSFW,
			_ => ContentRating::Unknown,
		};
		Manga {
			url: Some(manga_url(&detail.slug)),
			key: detail.slug,
			title: detail.title,
			cover: detail.poster,
			authors: names(detail.authors.into_iter().map(|entity| entity.title)),
			artists: names(detail.artists.into_iter().map(|entity| entity.title)),
			description: detail.synopsis_html.and_then(|html| {
				Html::parse_fragment(&html)
					.ok()
					.and_then(|doc| doc.select_first("body").and_then(|body| body.text()))
			}),
			tags: Some(tags),
			status: status(detail.status.as_deref()),
			content_rating,
			viewer,
			..Default::default()
		}
	}
}

pub fn chapter_list(slug: &str, items: Vec<ChapterItem>, deduplicate: bool) -> Vec<Chapter> {
	let items = if deduplicate {
		// Keeps the earliest upload of each number; ObjectIds sort by creation time.
		let mut kept: Vec<ChapterItem> = Vec::new();
		let mut positions: HashMap<u32, usize> = HashMap::new();
		for item in items {
			match positions.get(&item.number.to_bits()) {
				Some(&position) => {
					if item.id < kept[position].id {
						kept[position] = item;
					}
				}
				None => {
					positions.insert(item.number.to_bits(), kept.len());
					kept.push(item);
				}
			}
		}
		kept
	} else {
		items
	};
	items
		.into_iter()
		.filter(|item| !item.id.is_empty())
		.map(|item| Chapter {
			url: Some(format!("{}/chapter/{}", manga_url(slug), item.id)),
			// Ids are ObjectIds, which begin with their creation time in hex seconds.
			date_uploaded: item
				.id
				.get(..8)
				.and_then(|time| i64::from_str_radix(time, 16).ok()),
			// Names are "Ch.39", a source's label such as "SCANSLATION", or "Chapter 35: Title".
			title: item
				.name
				.and_then(|name| Some(name.split_once(':')?.1.trim().into()))
				.filter(|title: &String| !title.is_empty()),
			key: item.id,
			chapter_number: Some(item.number),
			scanlators: item.source.map(|source| vec![source]),
			..Default::default()
		})
		.collect()
}
