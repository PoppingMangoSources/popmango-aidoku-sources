use crate::{
	api::{BASE_URL, CDN_URL},
	settings,
};
use aidoku::{
	Chapter, ContentRating, HashMap, Manga, MangaStatus, Viewer,
	alloc::{String, Vec, format, string::ToString},
	imports::std::parse_date_with_options,
};
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::Value;

/// Server components write an unset value as `"$undefined"` and a shared one as a `"$..."`
/// reference, which read as missing.
fn present<'de, D: Deserializer<'de>, T: DeserializeOwned>(
	deserializer: D,
) -> Result<Option<T>, D::Error> {
	Ok(serde_json::from_value(Value::deserialize(deserializer)?).ok())
}

/// Chapter and volume numbers come as strings.
fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f32>, D::Error> {
	Ok(match Value::deserialize(deserializer)? {
		Value::Number(number) => number.as_f64().map(|number| number as f32),
		Value::String(text) => text.trim().parse().ok(),
		_ => None,
	})
}

#[derive(Deserialize, Default)]
pub struct Editions {
	e: Option<String>,
	o: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
	pub id: String,
	title: String,
	cover: Option<String>,
	status: Option<String>,
	#[serde(default)]
	authors: Vec<String>,
	#[serde(default)]
	artists: Vec<String>,
	original_language: Option<String>,
	pub publisher: Option<String>,
	#[serde(default)]
	pub tag_names: Vec<String>,
	#[serde(default, deserialize_with = "present")]
	adult: Option<bool>,
	#[serde(default, deserialize_with = "present")]
	suggestive: Option<bool>,
	#[serde(default, deserialize_with = "present")]
	native: Option<String>,
	#[serde(default, deserialize_with = "present")]
	editions: Option<Editions>,
}

/// What the settings leave out of a feed that doesn't filter for them.
pub struct Shown {
	pub ratings: Vec<String>,
	pub origins: Vec<String>,
	pub tags: Vec<String>,
	pub publishers: Vec<String>,
}

impl Shown {
	pub fn new() -> Self {
		Self {
			ratings: settings::content_ratings(),
			origins: settings::origins(),
			tags: settings::blocked_tags(),
			publishers: settings::blocked_publishers(),
		}
	}

	pub fn allows(&self, card: &Card) -> bool {
		let allows = |rating: &str| self.ratings.iter().any(|value| value == rating);
		// Cards flag erotica and pornographic titles alike as adult.
		let rating_allowed = if card.adult == Some(true) {
			allows("erotica") || allows("pornographic")
		} else if card.suggestive == Some(true) {
			allows("suggestive")
		} else {
			allows("safe")
		};
		rating_allowed
			&& card
				.original_language
				.as_ref()
				.is_none_or(|origin| self.origins.contains(origin))
			&& !card.tag_names.iter().any(|tag| self.tags.contains(tag))
			&& card
				.publisher
				.as_ref()
				.is_none_or(|publisher| !self.publishers.contains(publisher))
	}
}

impl Card {
	fn title(&mut self) -> String {
		match self.native.take() {
			Some(native) if settings::native_titles() && !native.is_empty() => native,
			_ => core::mem::take(&mut self.title),
		}
	}

	fn cover(&self, editions: Option<&Editions>) -> Option<String> {
		let editions = editions.or(self.editions.as_ref());
		let edition = if settings::original_covers() {
			editions.and_then(|editions| editions.o.as_deref().map(|o| format!("ed-o-{o}.webp")))
		} else {
			editions.and_then(|editions| editions.e.as_deref().map(|e| format!("ed-e-{e}.webp")))
		};
		let file = edition.or_else(|| self.cover.clone())?;
		// Covers are bare file names, so the size starts the query.
		Some(format!("{CDN_URL}/api/cover/{}/{file}?s=512", self.id))
	}

	fn content_rating(&self) -> ContentRating {
		if self.adult == Some(true) {
			ContentRating::NSFW
		} else if self.suggestive == Some(true) {
			ContentRating::Suggestive
		} else {
			ContentRating::Safe
		}
	}

	pub fn into_manga(mut self) -> Manga {
		Manga {
			title: self.title(),
			cover: self.cover(None),
			url: Some(format!("{BASE_URL}/manga/{}", self.id)),
			content_rating: self.content_rating(),
			key: self.id,
			..Default::default()
		}
	}

	/// The card with everything it carries, for featured rows and details.
	pub fn into_full_manga(
		mut self,
		editions: Option<&Editions>,
		extra_tags: Vec<String>,
	) -> Manga {
		let viewer = if self.tag_names.iter().any(|tag| tag == "Longstrip") {
			Viewer::Webtoon
		} else {
			match self.original_language.as_deref() {
				Some("ko" | "zh") => Viewer::Webtoon,
				Some("ja") => Viewer::RightToLeft,
				Some("en") => Viewer::LeftToRight,
				_ => Viewer::Unknown,
			}
		};
		let mut tags = core::mem::take(&mut self.tag_names);
		tags.extend(extra_tags);
		tags.sort_unstable_by_key(|tag| tag.to_lowercase());
		tags.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
		let mut artists = core::mem::take(&mut self.artists);
		artists.retain(|artist| !self.authors.contains(artist));
		Manga {
			title: self.title(),
			cover: self.cover(editions),
			url: Some(format!("{BASE_URL}/manga/{}", self.id)),
			artists: (!artists.is_empty()).then_some(artists),
			tags: (!tags.is_empty()).then_some(tags),
			status: match self.status.as_deref() {
				Some("ongoing") => MangaStatus::Ongoing,
				Some("completed") => MangaStatus::Completed,
				Some("hiatus") => MangaStatus::Hiatus,
				Some("cancelled") => MangaStatus::Cancelled,
				_ => MangaStatus::Unknown,
			},
			content_rating: self.content_rating(),
			viewer,
			authors: (!self.authors.is_empty()).then_some(self.authors),
			key: self.id,
			..Default::default()
		}
	}
}

#[derive(Deserialize)]
pub struct CardList {
	#[serde(default)]
	pub items: Vec<Card>,
	/// Browse numbers its pages from zero.
	pub pages: Option<i32>,
}

#[derive(Deserialize)]
pub struct LatestItem {
	pub manga: Card,
	#[serde(default)]
	pub chapters: Vec<ChapterEntry>,
}

#[derive(Deserialize)]
pub struct LatestList {
	#[serde(default)]
	pub items: Vec<LatestItem>,
}

#[derive(Deserialize)]
pub struct ChapterEntry {
	pub id: String,
	#[serde(default, deserialize_with = "number")]
	volume: Option<f32>,
	#[serde(default, deserialize_with = "number")]
	number: Option<f32>,
	title: Option<String>,
	pub pages: Option<i32>,
	date: Option<String>,
	#[serde(default)]
	pub groups: Vec<String>,
	/// Another group's upload of a chapter the site lists once.
	#[serde(default)]
	pub alt: bool,
}

impl ChapterEntry {
	/// Official numbering can restart each volume.
	fn slot(&self, numbers_reset: bool) -> String {
		match numbers_reset {
			true => format!("{:?}|{:?}", self.volume, self.number),
			false => format!("{:?}", self.number),
		}
	}

	pub fn into_chapter(self) -> Chapter {
		let scanlators: Vec<String> = self
			.groups
			.into_iter()
			.map(|group| group.trim().to_string())
			.filter(|group| !group.is_empty())
			.collect();
		Chapter {
			url: Some(format!("{BASE_URL}/read/{}", self.id)),
			key: self.id,
			title: self.title.filter(|title| !title.trim().is_empty()),
			chapter_number: self.number,
			volume_number: self.volume,
			date_uploaded: self.date.as_deref().and_then(|date| {
				parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")
					.or_else(|| {
						parse_date_with_options(
							date,
							"yyyy-MM-dd'T'HH:mm:ssXXX",
							"en_US_POSIX",
							"UTC",
						)
					})
			}),
			scanlators: (!scanlators.is_empty()).then_some(scanlators),
			..Default::default()
		}
	}
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterList {
	#[serde(default)]
	pub chapters: Vec<ChapterEntry>,
	#[serde(default)]
	pub numbers_reset: bool,
}

impl ChapterList {
	/// Newest first, one row per group and chapter as the site lists them. Deduplicating keeps
	/// the upload the site shows for each number, or another group's once that one is blocked;
	/// unnumbered chapters all stay.
	pub fn into_chapters(self, blocked_groups: &[String], deduplicate: bool) -> Vec<Chapter> {
		let mut kept: Vec<ChapterEntry> = Vec::new();
		let mut slots: HashMap<String, usize> = HashMap::new();
		for entry in self.chapters {
			if entry
				.groups
				.iter()
				.any(|group| blocked_groups.contains(&group.trim().to_lowercase()))
			{
				continue;
			}
			if !deduplicate || entry.number.is_none() {
				kept.push(entry);
				continue;
			}
			match slots.get(&entry.slot(self.numbers_reset)) {
				Some(&index) => {
					if kept[index].alt && !entry.alt {
						kept[index] = entry;
					}
				}
				None => {
					slots.insert(entry.slot(self.numbers_reset), kept.len());
					kept.push(entry);
				}
			}
		}
		kept.into_iter()
			.rev()
			.map(ChapterEntry::into_chapter)
			.collect()
	}
}

#[derive(Deserialize)]
pub struct Tag {
	pub name: String,
	pub group: String,
}

#[derive(Deserialize)]
pub struct TagList {
	pub tags: Vec<Tag>,
}

#[derive(Deserialize)]
pub struct Publisher {
	pub name: String,
}

#[derive(Deserialize)]
pub struct PublisherList {
	pub publishers: Vec<Publisher>,
}

/// The title's page: its card beside related rows.
#[derive(Deserialize)]
pub struct MangaPage {
	pub manga: Card,
}

#[derive(Deserialize)]
pub struct Synopsis {
	pub text: String,
}

#[derive(Deserialize)]
pub struct DetailedTag {
	pub name: String,
	#[serde(default)]
	pub spoiler: bool,
	#[serde(default)]
	pub rated: u8,
}

#[derive(Deserialize)]
pub struct DetailedTags {
	pub tags: Vec<DetailedTag>,
}

#[derive(Deserialize)]
pub struct CoverEditions {
	pub editions: Editions,
}

#[derive(Deserialize)]
pub struct Rankings {
	pub first: Vec<Card>,
}
