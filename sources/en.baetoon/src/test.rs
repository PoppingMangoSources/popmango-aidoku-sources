#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	Home, HomeComponentValue, MangaStatus, Viewer,
	alloc::string::ToString,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use models::ChapterItem;

const SERIES: &str = "overgeared-68516516702284f83417b77b";
const CHAPTER: &str = "6b253ef641dc5171e85a9ade";

const UPLOADS: &str = r#"[
	{"number":"2","title":"Chapter 2","sources":[
		{"id":"69000003aaaaaaaaaaaaaaaa","datetime":"2026-01-03T00:00:00.000Z","sourceName":"mangahub"},
		{"id":"69000002aaaaaaaaaaaaaaaa","datetime":"2026-01-02T00:00:00.000Z","sourceName":"mangahub"},
		{"id":"69000004aaaaaaaaaaaaaaaa","datetime":"2026-01-04T00:00:00.000Z","sourceName":"mangakatana"}
	]},
	{"number":"1.5","title":"Chapter 1.5: The Return","sources":[
		{"id":"69000001aaaaaaaaaaaaaaaa","datetime":"2026-01-01T00:00:00.000Z","sourceName":"MangaKatana"}
	]}
]"#;

fn strings(values: &[&str]) -> DefaultValue {
	DefaultValue::StringArray(values.iter().map(|value| value.to_string()).collect())
}

// The runner keeps a value that is set to `Null`, so each default is written out.
fn reset() {
	defaults_set("deduplicateChapters", DefaultValue::String("source".into()));
	defaults_set("blockedSources", strings(&[]));
	defaults_set("excludedGenres", strings(&[]));
	defaults_set("excludedTags", strings(&[]));
	defaults_set("excludedAuthors", strings(&[]));
}

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> MangaPageResult {
	BaeToon::new()
		.get_search_manga_list(query.map(Into::into), 1, filters)
		.unwrap()
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn text(id: &str, value: &str) -> FilterValue {
	FilterValue::Text {
		id: id.into(),
		value: value.into(),
	}
}

fn uploads(mode: &str, blocked: &[&str], reversed: bool) -> Vec<String> {
	let mut items: Vec<ChapterItem> = serde_json::from_str(UPLOADS).unwrap();
	if reversed {
		items.reverse();
	}
	let blocked: Vec<String> = blocked.iter().map(|name| name.to_string()).collect();
	let mut keys: Vec<String> = chapter_list(items, &blocked, mode)
		.into_iter()
		.map(|chapter| chapter.key)
		.collect();
	keys.sort_unstable();
	keys
}

fn update(key: &str, details: bool, chapters: bool) -> Manga {
	BaeToon::new()
		.get_manga_update(
			Manga {
				key: key.into(),
				..Default::default()
			},
			details,
			chapters,
		)
		.unwrap()
}

#[aidoku_test]
fn review_home_sections_keep_the_requested_order_and_layouts() {
	reset();
	let home = BaeToon::new().get_home().unwrap();
	let titles: Vec<_> = home
		.components
		.iter()
		.map(|component| component.title.as_deref().unwrap())
		.collect();
	assert_eq!(
		titles,
		[
			"Featured",
			"Top 10 Trending",
			"Latest Korean Manhwa Releases",
			"Hot Action & Fantasy Manhwa (All-Time)",
			"Newly Added Korean Manhwa",
		]
	);
	let values: Vec<_> = home.components.iter().map(|c| &c.value).collect();
	let HomeComponentValue::BigScroller { entries, .. } = values[0] else {
		panic!("featured");
	};
	assert!(!entries.is_empty());
	assert!(entries.iter().all(|manga| {
		manga.tags.as_ref().is_some_and(|tags| !tags.is_empty()) && manga.description.is_some()
	}));
	let HomeComponentValue::Scroller { entries, .. } = values[1] else {
		panic!("top 10");
	};
	assert!(!entries.is_empty() && entries.len() <= 10);
	let HomeComponentValue::MangaChapterList {
		entries, page_size, ..
	} = values[2]
	else {
		panic!("latest");
	};
	assert_eq!(*page_size, Some(5));
	// The runner's date parser can't read ISO fractions, so dates are checked in the app.
	assert!(entries.iter().all(|entry| {
		!entry.chapter.key.is_empty()
			&& entry.chapter.chapter_number.is_some()
			&& entry.chapter.url.is_none()
	}));
	for value in [values[3], values[4]] {
		let HomeComponentValue::Scroller { entries, .. } = value else {
			panic!("row");
		};
		assert!(!entries.is_empty() && entries.iter().all(|link| link.subtitle.is_none()));
	}
}

#[aidoku_test]
fn review_upload_modes_default_to_one_per_source() {
	reset();
	let settings: serde_json::Value =
		serde_json::from_str(include_str!("../res/settings.json")).unwrap();
	let uploads_setting = &settings[0]["items"][0];
	assert_eq!(uploads_setting["key"], "deduplicateChapters");
	assert_eq!(
		uploads_setting["titles"],
		serde_json::json!(["All Uploads", "One Per Source", "One Per Chapter"])
	);
	assert_eq!(uploads_setting["default"], "source");
	assert_eq!(settings::deduplication(), "source");
	for reversed in [false, true] {
		assert_eq!(uploads("all", &[], reversed).len(), 4);
		assert_eq!(
			uploads("source", &[], reversed),
			[
				"69000001aaaaaaaaaaaaaaaa",
				"69000002aaaaaaaaaaaaaaaa",
				"69000004aaaaaaaaaaaaaaaa"
			]
		);
		assert_eq!(
			uploads("chapter", &[], reversed),
			["69000001aaaaaaaaaaaaaaaa", "69000002aaaaaaaaaaaaaaaa"]
		);
		// Blocked sources go before choosing the upload that's kept.
		assert_eq!(
			uploads("chapter", &["mangahub"], reversed),
			["69000001aaaaaaaaaaaaaaaa", "69000004aaaaaaaaaaaaaaaa"]
		);
		assert_eq!(
			uploads("all", &["mangakatana"], reversed),
			["69000002aaaaaaaaaaaaaaaa", "69000003aaaaaaaaaaaaaaaa"]
		);
	}
}

#[aidoku_test]
fn review_chapter_titles_and_sources() {
	let items: Vec<ChapterItem> = serde_json::from_str(UPLOADS).unwrap();
	let chapters = chapter_list(items, &[], "all");
	assert_eq!(chapters[0].title, None);
	assert_eq!(chapters[0].chapter_number, Some(2.0));
	assert_eq!(chapters[0].scanlators, Some(vec!["mangahub".into()]));
	assert!(chapters.iter().all(|chapter| chapter.language.is_none()));
	let named = chapters.last().unwrap();
	assert_eq!(named.title.as_deref(), Some("Chapter 1.5: The Return"));
	assert_eq!(named.chapter_number, Some(1.5));
	assert_eq!(
		named.url.as_deref(),
		Some("https://baetoon.com/chapter-detail/69000001aaaaaaaaaaaaaaaa")
	);
}

#[aidoku_test]
fn deep_links() {
	let source = BaeToon::new();
	let link = |url: &str| source.handle_deep_link(url.into()).unwrap();
	assert!(matches!(
		link("https://baetoon.com/title-detail/overgeared-68516516702284f83417b77b?x=1"),
		Some(DeepLinkResult::Manga { key }) if key == SERIES
	));
	assert!(matches!(
		link("https://baetoon.com/chapter-detail/6b253ef641dc5171e85a9ade"),
		Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == SERIES && key == CHAPTER
	));
	assert!(link("https://baetoon.com/advanced-search").is_none());
	assert!(link("https://baetoon.com/title-detail/").is_none());
}

#[aidoku_test]
fn browse_pages_and_sorts() {
	reset();
	let first = search(None, Vec::new());
	assert_eq!(first.entries.len(), 24);
	assert!(first.has_next_page);
	let alphabetical = |page| {
		BaeToon::new()
			.get_search_manga_list(
				None,
				page,
				vec![FilterValue::Sort {
					id: "sort".into(),
					index: 4,
					ascending: false,
				}],
			)
			.unwrap()
	};
	let (one, two) = (alphabetical(1), alphabetical(2));
	assert!(
		two.entries
			.iter()
			.all(|manga| one.entries.iter().all(|other| other.key != manga.key))
	);
	for index in 0..SORTS.len() as i32 {
		let result = search(
			None,
			vec![FilterValue::Sort {
				id: "sort".into(),
				index,
				ascending: false,
			}],
		);
		assert!(!result.entries.is_empty(), "sort {index}");
		assert!(result.entries.iter().all(|manga| {
			manga.description.is_none() && manga.tags.is_none() && manga.authors.is_none()
		}));
	}
}

#[aidoku_test]
fn search_and_filters() {
	reset();
	let found = search(Some("overgeared"), Vec::new());
	assert!(found.entries.iter().any(|manga| manga.key == SERIES));
	let none = search(Some("zzqqxxnotatitle"), Vec::new());
	assert!(none.entries.is_empty() && !none.has_next_page);
	let all = search(None, Vec::new());
	for filters in [
		vec![select("tag", "Isekai")],
		vec![text("author", "SIU")],
		vec![text("keywords", "revenge")],
		vec![select("tag", "Action"), text("keywords", "revenge")],
	] {
		let result = search(None, filters);
		assert!(!result.entries.is_empty());
		assert_ne!(
			result.entries.iter().map(|m| &m.key).collect::<Vec<_>>(),
			all.entries.iter().map(|m| &m.key).collect::<Vec<_>>()
		);
	}
}

#[aidoku_test]
fn pasted_series_link() {
	reset();
	let result = search(
		Some("https://baetoon.com/title-detail/overgeared-68516516702284f83417b77b"),
		Vec::new(),
	);
	assert_eq!(result.entries.len(), 1);
	assert_eq!(result.entries[0].key, SERIES);
	assert!(result.entries[0].description.is_none());
}

#[aidoku_test]
fn exclusions_apply_and_a_chosen_genre_overrides_them() {
	reset();
	defaults_set("excludedGenres", strings(&["Action"]));
	let hidden = search(Some("overgeared"), Vec::new());
	assert!(hidden.entries.iter().all(|manga| manga.key != SERIES));
	let shown = search(Some("overgeared"), vec![select("tag", "Action")]);
	assert!(shown.entries.iter().any(|manga| manga.key == SERIES));

	reset();
	defaults_set("excludedTags", strings(&["Long Strip"]));
	let hidden = search(Some("overgeared"), Vec::new());
	assert!(hidden.entries.iter().all(|manga| manga.key != SERIES));

	reset();
	defaults_set("excludedAuthors", strings(&[" team argo "]));
	let hidden = search(Some("overgeared"), Vec::new());
	assert!(hidden.entries.iter().all(|manga| manga.key != SERIES));
	reset();
}

#[aidoku_test]
fn details_from_title_page() {
	reset();
	let manga = update(SERIES, true, false);
	assert_eq!(manga.title, "Overgeared");
	assert!(manga.cover.is_some());
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	let authors = manga.authors.unwrap();
	assert!(authors.contains(&"Team Argo".into()));
	assert_eq!(authors.len(), 3);
	let tags = manga.tags.unwrap();
	assert!(tags.contains(&"Action".into()) && tags.is_sorted());
	assert!(manga.description.is_some_and(|text| text.contains("Grid")));
	assert!(manga.chapters.is_none());
}

#[aidoku_test]
fn chapters_follow_the_upload_setting() {
	reset();
	let per_source = update(SERIES, false, true).chapters.unwrap();
	assert!(per_source.iter().any(|chapter| chapter.key == CHAPTER));
	defaults_set("deduplicateChapters", DefaultValue::String("all".into()));
	let all = update(SERIES, false, true).chapters.unwrap();
	defaults_set(
		"deduplicateChapters",
		DefaultValue::String("chapter".into()),
	);
	let per_chapter = update(SERIES, false, true).chapters.unwrap();
	assert!(per_chapter.len() < per_source.len() && per_source.len() < all.len());
	defaults_set("blockedSources", strings(&["MangaHub"]));
	let blocked = update(SERIES, false, true).chapters.unwrap();
	assert!(blocked.iter().all(|chapter| {
		chapter
			.scanlators
			.as_ref()
			.is_none_or(|names| names.iter().all(|name| name != "mangahub"))
	}));
	reset();
}

#[aidoku_test]
fn unknown_series_fails() {
	assert!(
		BaeToon::new()
			.get_manga_update(
				Manga {
					key: "zzqqxx-000000000000000000000000".into(),
					..Default::default()
				},
				true,
				true,
			)
			.is_err()
	);
}

#[aidoku_test]
fn pages_from_a_key_only_chapter() {
	let pages = BaeToon::new()
		.get_page_list(
			Manga::default(),
			Chapter {
				key: CHAPTER.into(),
				..Default::default()
			},
		)
		.unwrap();
	assert_eq!(pages.len(), 18);
}

#[aidoku_test]
fn listings_and_unknown_listing() {
	reset();
	let source = BaeToon::new();
	for sort in [SORTS[0], SORTS[1]] {
		let listing = Listing {
			id: sort.into(),
			name: sort.into(),
			..Default::default()
		};
		assert!(
			!source
				.get_manga_list(listing, 1)
				.unwrap()
				.entries
				.is_empty()
		);
	}
	assert!(
		source
			.get_manga_list(
				Listing {
					id: "unknown".into(),
					name: "Unknown".into(),
					..Default::default()
				},
				1,
			)
			.is_err()
	);
}
