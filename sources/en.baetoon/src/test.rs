#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	ContentRating, Home, HomeComponentValue, MangaStatus, Viewer,
	alloc::string::ToString,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use api::Exclusions;
use home::build_home;
use models::{ChapterItem, Detail, Home as HomeData};

const SERIES: &str = "68516516702284f83417b77b";
const CHAPTER: &str = "6b253ef641dc5171e85a9ade";

const UPLOADS: &str = r#"[
	{"number":"2","title":"Chapter 2","sources":[
		{"id":"69000003aaaaaaaaaaaaaaaa","datetime":"2026-01-03T00:00:00.000Z","pagesCount":25,"sourceName":"alpha"},
		{"id":"69000002aaaaaaaaaaaaaaaa","datetime":"2026-01-02T00:00:00.000Z","pagesCount":1,"sourceName":"ALPHA"},
		{"id":"69000004aaaaaaaaaaaaaaaa","datetime":"2026-01-04T00:00:00.000Z","pagesCount":25,"sourceName":"beta"}
	]},
	{"number":"1.5","title":"The Return","sources":[
		{"id":"69000001aaaaaaaaaaaaaaaa","datetime":"2026-01-01T00:00:00.000Z","pagesCount":18,"sourceName":"Beta"}
	]}
]"#;

const HOME_FIXTURE: &str = r#"{
	"spotlight": [{
		"id": "alpha-1",
		"title": "Alpha",
		"cover": "https://img.example/1.webp",
		"tags": ["Manhwa", "Mature", "Action"],
		"author": "Korean Creator, Writer A, Korean Studio",
		"synopsis": "Hero summary",
		"status": "Ongoing"
	}],
	"hotToday": [
		{"id": "t-1", "title": "T1"},
		{"id": "t-2", "title": "T2"},
		{"id": "t-3", "title": "T3"},
		{"id": "t-4", "title": "T4"},
		{"id": "t-5", "title": "T5"},
		{"id": "t-6", "title": "T6"},
		{"id": "t-7", "title": "T7"},
		{"id": "t-8", "title": "T8"},
		{"id": "t-9", "title": "T9"},
		{"id": "t-10", "title": "T10"},
		{"id": "t-11", "title": "T11"}
	],
	"latestUpdates": [{
		"id": "latest-1",
		"title": "Latest One",
		"chapterHref": "/chapter-detail/69000001aaaaaaaaaaaaaaaa",
		"latestChapterNum": 12,
		"updatedAt": "2026-12-22T00:00:00.000Z"
	}],
	"sidebarHot": {
		"allTime": [{"id": "hot-1", "title": "Hot One", "tags": ["Action"]}]
	},
	"recentAdded": [{"id": "new-1", "title": "New One"}]
}"#;

fn strings(values: &[&str]) -> DefaultValue {
	DefaultValue::StringArray(values.iter().map(|value| value.to_string()).collect())
}

// The runner retains a value set to `Null`, so each default is written explicitly.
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
	let mut raw: Vec<serde_json::Value> = serde_json::from_str(UPLOADS).unwrap();
	if reversed {
		raw.reverse();
		for item in &mut raw {
			if let Some(sources) = item["sources"].as_array_mut() {
				sources.reverse();
			}
		}
	}
	let items: Vec<ChapterItem> = serde_json::from_value(serde_json::Value::Array(raw)).unwrap();
	let blocked: Vec<String> = blocked.iter().map(|name| name.to_lowercase()).collect();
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
	let data: HomeData = serde_json::from_str(HOME_FIXTURE).unwrap();
	let home = build_home(
		data,
		&Exclusions {
			tags: Vec::new(),
			authors: Vec::new(),
		},
	)
	.unwrap();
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
	assert_eq!(entries.len(), 1);
	assert_eq!(entries[0].content_rating, ContentRating::Suggestive);
	assert_eq!(entries[0].authors, Some(vec!["Writer A".into()]));
	assert_eq!(entries[0].description.as_deref(), Some("Hero summary"));

	let HomeComponentValue::Scroller { entries, .. } = values[1] else {
		panic!("top 10");
	};
	assert_eq!(entries.len(), 10);
	assert!(entries.iter().all(|link| link.subtitle.is_none()));

	let HomeComponentValue::MangaChapterList {
		entries, page_size, ..
	} = values[2]
	else {
		panic!("latest");
	};
	assert_eq!(*page_size, Some(5));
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
fn review_filters_and_search_query_contract() {
	reset();
	let filters: serde_json::Value =
		serde_json::from_str(include_str!("../res/filters.json")).unwrap();
	assert_eq!(filters[0]["type"], "sort");
	assert_eq!(filters[0]["canAscend"], false);

	let mut params = SearchParams::new(Some(" overgeared ".into()));
	params.tag = Some("Action".into());
	params.author = Some("Team Argo".into());
	params.keywords = Some("virtual reality".into());
	let url = params.url(2);
	assert!(url.contains("text=%20overgeared%20"));
	assert!(url.contains("tag=Action"));
	assert!(url.contains("author=Team%20Argo"));
	assert!(url.contains("keywords=virtual%20reality"));
	assert!(url.contains("sort=recent-add&page=2&limit=24"));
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
		// `69000003` beats `69000002` for `alpha`/`ALPHA` because 25 pages > 1-page stub.
		assert_eq!(
			uploads("source", &[], reversed),
			[
				"69000001aaaaaaaaaaaaaaaa",
				"69000003aaaaaaaaaaaaaaaa",
				"69000004aaaaaaaaaaaaaaaa"
			]
		);
		// Equal 25-page count breaks ties by earliest ObjectId (`69000003` < `69000004`).
		assert_eq!(
			uploads("chapter", &[], reversed),
			["69000001aaaaaaaaaaaaaaaa", "69000003aaaaaaaaaaaaaaaa"]
		);
		assert_eq!(
			uploads("chapter", &["ALPHA"], reversed),
			["69000001aaaaaaaaaaaaaaaa", "69000004aaaaaaaaaaaaaaaa"]
		);
		assert_eq!(
			uploads("all", &["beta"], reversed),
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
	assert_eq!(chapters[0].scanlators, Some(vec!["alpha".into()]));
	assert!(chapters.iter().all(|chapter| chapter.language.is_none()));
	let named = chapters.last().unwrap();
	assert_eq!(named.title.as_deref(), Some("The Return"));
	assert_eq!(named.chapter_number, Some(1.5));
	assert_eq!(
		named.url.as_deref(),
		Some("https://baetoon.com/chapter-detail/69000001aaaaaaaaaaaaaaaa")
	);
}

#[aidoku_test]
fn review_descriptions_keep_the_sites_markdown() {
	let described = |text: &str| {
		let detail: Detail = serde_json::from_value(serde_json::json!({
			"id": "1", "slug": "demo", "title": "Demo", "description": text
		}))
		.unwrap();
		Manga::from(detail).description
	};
	assert_eq!(
		described("Grid's *luck*\r\n**Links:**\n\n---\n- [Kakao](https://a.b/c_d) ").as_deref(),
		Some("Grid's *luck*  \n**Links:**  \n  \n---  \n- [Kakao](https://a.b/c_d)")
	);
	assert_eq!(described(" \n"), None);
}

#[aidoku_test]
fn review_keys_are_the_sites_ids_and_placeholder_credits_are_dropped() {
	let detail: Detail = serde_json::from_value(serde_json::json!({
		"id": "68516516702284f83417b77b", "slug": "some-title", "title": "Demo",
		"author": "Korean Creator", "artist": "Korean Studio"
	}))
	.unwrap();
	let manga = Manga::from(detail);
	assert_eq!(manga.key, SERIES);
	assert_eq!(
		manga.url.as_deref(),
		Some("https://baetoon.com/title-detail/some-title-68516516702284f83417b77b")
	);
	assert_eq!((manga.authors, manga.artists), (None, None));
}

#[aidoku_test]
fn review_deep_link_paths() {
	assert!(matches!(
		parse_path("https://baetoon.com/title-detail/overgeared-68516516702284f83417b77b?x=1"),
		Some(Path::Series(key)) if key == SERIES
	));
	assert!(matches!(
		parse_path("https://baetoon.com/chapter-detail/6b253ef641dc5171e85a9ade/"),
		Some(Path::Chapter(key)) if key == CHAPTER
	));
	assert!(parse_path("https://baetoon.com/advanced-search").is_none());
	assert!(parse_path("https://baetoon.com/title-detail/a/b").is_none());
	assert!(parse_path("https://baetoon.com/title-detail/").is_none());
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
}

#[aidoku_test]
fn home_rows() {
	reset();
	let home = BaeToon::new().get_home().unwrap();
	assert_eq!(home.components.len(), 5);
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
fn exclusions_apply_and_filters_override_them() {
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
	let overridden = search(Some("overgeared"), vec![text("author", "Team Argo")]);
	assert!(overridden.entries.iter().any(|manga| manga.key == SERIES));
	reset();
}

#[aidoku_test]
fn details_from_title_api() {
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
fn search_details_and_older_keys_agree_on_the_id() {
	reset();
	for card in search(None, Vec::new()).entries.into_iter().take(3) {
		assert!(!card.key.contains('-'));
		assert_eq!(update(&card.key, true, false).key, card.key);
	}
	// Titles saved before the key was the bare id still open.
	let saved = update("overgeared-68516516702284f83417b77b", true, true);
	assert_eq!(saved.key, SERIES);
	assert!(saved.chapters.is_some_and(|chapters| !chapters.is_empty()));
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

	let target_group = all
		.iter()
		.find_map(|ch| ch.scanlators.as_ref()?.first().cloned())
		.unwrap();
	defaults_set("blockedSources", strings(&[&target_group.to_uppercase()]));
	let blocked = update(SERIES, false, true).chapters.unwrap();
	assert!(blocked.iter().all(|chapter| {
		chapter.scanlators.as_ref().is_none_or(|names| {
			names
				.iter()
				.all(|name| !name.eq_ignore_ascii_case(&target_group))
		})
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
