use crate::api::BASE_URL;
use aidoku::{
	AidokuError, Chapter, ContentRating, Manga, MangaStatus, MangaWithChapter, Result, Viewer,
	alloc::{String, Vec, collections::BTreeSet, format, vec},
	helpers::string::PlainText,
	imports::std::parse_date_with_options,
	prelude::*,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ApiResponse<T> {
	pub data: T,
	pub pagination: Option<Pagination>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
	pub page: i32,
	pub total_pages: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Home {
	pub spotlight: Vec<Title>,
	pub hot_today: Vec<Title>,
	pub latest_updates: Vec<Title>,
	pub recent_added: Vec<Title>,
	pub sidebar_hot: SidebarHot,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SidebarHot {
	pub all_time: Vec<Title>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Title {
	// Home's sidebar names the link `href`.
	#[serde(alias = "href")]
	series_href: Option<String>,
	title: Option<String>,
	cover: Option<String>,
	#[serde(default)]
	tags: Vec<String>,
	author: Option<String>,
	synopsis: Option<String>,
	status: Option<String>,
	chapter_href: Option<String>,
	latest_chapter_num: Option<f32>,
	updated_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
	id: String,
	slug: String,
	title: String,
	cover_normal: Option<String>,
	author: Option<String>,
	artist: Option<String>,
	#[serde(default)]
	tags: Vec<String>,
	status: Option<String>,
	#[serde(default)]
	adult_content: bool,
	description: Option<String>,
	#[serde(default)]
	pub chapters: Vec<ChapterItem>,
}

#[derive(Deserialize)]
pub struct ChapterItem {
	number: String,
	title: Option<String>,
	#[serde(default)]
	sources: Vec<Upload>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Upload {
	id: String,
	datetime: Option<String>,
	source_name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reader {
	pub id: String,
	pub series_href: String,
	pub pages: Vec<String>,
}

fn status(value: Option<&str>) -> MangaStatus {
	match value.map(str::to_lowercase).as_deref() {
		Some("ongoing") => MangaStatus::Ongoing,
		Some("completed") => MangaStatus::Completed,
		Some("hiatus") => MangaStatus::Hiatus,
		Some("cancelled" | "dropped") => MangaStatus::Cancelled,
		_ => MangaStatus::Unknown,
	}
}

fn date(value: &str) -> Option<i64> {
	parse_date_with_options(value, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")
}

// The last path segment, `<slug>-<id>` for a series.
pub fn key(href: &str) -> Option<&str> {
	href.rsplit('/').next().filter(|key| !key.is_empty())
}

// The site credits unknown authors as "Korean Creator" and repeats names across roles.
fn names(value: Option<String>) -> Option<Vec<String>> {
	let mut names: Vec<String> = Vec::new();
	for name in value?.split(',').map(str::trim) {
		if !name.is_empty() && name != "Korean Creator" && !names.iter().any(|known| known == name)
		{
			names.push(name.into());
		}
	}
	(!names.is_empty()).then_some(names)
}

impl Title {
	pub fn has_any_tag(&self, tags: &[String]) -> bool {
		self.tags.iter().any(|tag| tags.contains(tag))
	}

	pub fn by_author(&self, authors: &[String]) -> bool {
		self.author.as_deref().is_some_and(|author| {
			author
				.split(',')
				.any(|name| authors.contains(&name.trim().to_lowercase()))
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
		manga.authors = names(authors);
		manga.description = description.filter(|text| !text.trim().is_empty());
		Ok(manga)
	}

	pub fn into_latest(mut self) -> Option<MangaWithChapter> {
		let chapter = Chapter {
			key: key(&self.chapter_href.take()?)?.into(),
			chapter_number: self.latest_chapter_num,
			date_uploaded: self.updated_at.take().as_deref().and_then(date),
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
			title.series_href.as_deref().and_then(key),
			title.title.filter(|name| !name.trim().is_empty()),
		) else {
			bail!("Series has no key or title");
		};
		Ok(Manga {
			key: key.into(),
			title: name,
			cover: title.cover,
			status: status(title.status.as_deref()),
			..Default::default()
		})
	}
}

impl From<Detail> for Manga {
	fn from(detail: Detail) -> Self {
		let mut tags = detail.tags;
		tags.sort_unstable();
		tags.dedup();
		let content_rating = if detail.adult_content {
			ContentRating::NSFW
		} else if tags
			.iter()
			.any(|tag| matches!(tag.as_str(), "Ecchi" | "Mature" | "Sexual Violence"))
		{
			ContentRating::Suggestive
		} else {
			ContentRating::Safe
		};
		let key = format!("{}-{}", detail.slug, detail.id);
		Manga {
			url: Some(format!("{BASE_URL}/title-detail/{key}")),
			key,
			title: detail.title,
			cover: detail.cover_normal,
			authors: names(detail.author),
			artists: names(detail.artist),
			description: detail
				.description
				.filter(|text| !text.trim().is_empty())
				.map(|text| text.trim().escape_markdown()),
			tags: Some(tags),
			status: status(detail.status.as_deref()),
			content_rating,
			// Everything on the site is a webtoon.
			viewer: Viewer::Webtoon,
			..Default::default()
		}
	}
}

pub fn chapter_list(items: Vec<ChapterItem>, blocked: &[String], mode: &str) -> Vec<Chapter> {
	let mut chapters = Vec::new();
	for item in items {
		let number = item.number.trim().parse::<f32>().ok();
		// Titles are "Chapter <number>" unless the chapter has a name of its own.
		let title = item.title.filter(|title| {
			let rest = title.strip_prefix("Chapter ").unwrap_or(title).trim();
			!rest.is_empty() && rest.parse::<f32>().ok() != number
		});
		let mut uploads: Vec<Upload> = item
			.sources
			.into_iter()
			.filter(|upload| !upload.id.is_empty())
			.filter(|upload| {
				upload
					.source_name
					.as_deref()
					.is_none_or(|name| !blocked.contains(&name.trim().to_lowercase()))
			})
			.collect();
		// Ids are ObjectIds, so the smallest is the earliest upload.
		uploads.sort_unstable_by(|a, b| a.id.cmp(&b.id));
		match mode {
			"chapter" => uploads.truncate(1),
			"source" => {
				let mut seen = BTreeSet::new();
				uploads.retain(|upload| seen.insert(upload.source_name.clone()));
			}
			_ => {}
		}
		chapters.extend(uploads.into_iter().map(|upload| Chapter {
			url: Some(format!("{BASE_URL}/chapter-detail/{}", upload.id)),
			key: upload.id,
			title: title.clone(),
			chapter_number: number,
			date_uploaded: upload.datetime.as_deref().and_then(date),
			scanlators: upload.source_name.map(|name| vec![name]),
			..Default::default()
		}));
	}
	chapters
}
