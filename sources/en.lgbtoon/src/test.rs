#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	ContentRating, Home, HomeComponentValue, MangaStatus, Viewer,
	alloc::string::ToString,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use home::{Layout, SECTIONS};
use models::ChapterItem;

const SERIES: &str = "how-to-be-the-chosen-one";
const HOSTED: (&str, &str) = ("01-shoot-for-the-stars", "69414bb8e65ca3a9b14186b0");
const UNHOSTED: &str = "6b2a2207a5276b25ff7911d6";

const UPLOADS: &str = r#"[
	{"id":"69000003aaaaaaaaaaaaaaaa","number":2,"name":"Chapter 2: The Return","source":"MANGADEX"},
	{"id":"68000002aaaaaaaaaaaaaaaa","number":2,"name":"Ch.2","source":"COMIX"},
	{"id":"67000001aaaaaaaaaaaaaaaa","number":1,"name":"SCANSLATION","source":"COMIX"}
]"#;

fn strings(values: &[&str]) -> DefaultValue {
	DefaultValue::StringArray(values.iter().map(|value| value.to_string()).collect())
}

// The runner keeps a value that is set to `Null`, so each default is written out.
fn reset() {
	defaults_set("subgenre", DefaultValue::String("all".into()));
	defaults_set("format", DefaultValue::String("all".into()));
	defaults_set("excludedGenres", strings(&[]));
	defaults_set("excludedTags", strings(&[]));
	defaults_set("excludedCreators", strings(&[]));
	defaults_set("deduplicateChapters", DefaultValue::Bool(false));
}

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> MangaPageResult {
	LGBToon::new()
		.get_search_manga_list(query.map(Into::into), 1, filters)
		.unwrap()
}

fn multi(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let owned = |values: &[&str]| values.iter().map(|value| value.to_string()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: owned(included),
		excluded: owned(excluded),
	}
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn update(key: &str, details: bool, chapters: bool) -> Manga {
	LGBToon::new()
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

fn uploads(deduplicate: bool, reversed: bool) -> Vec<Chapter> {
	let mut items: Vec<ChapterItem> = serde_json::from_str(UPLOADS).unwrap();
	if reversed {
		items.reverse();
	}
	chapter_list("x", items, deduplicate)
}

#[aidoku_test]
fn review_home_rows_keep_the_requested_order_and_layouts() {
	let rows: Vec<_> = SECTIONS
		.iter()
		.map(|(sort, title, subtitle, _)| (*sort, *title, *subtitle))
		.collect();
	assert_eq!(
		rows,
		[
			(SORTS[1], "Trending (Week)", "Trending Now"),
			(SORTS[0], "Latest Updates", "Fresh Chapters"),
			(SORTS[2], "New", "Recently Added"),
		]
	);
	assert!(matches!(
		SECTIONS.map(|(.., layout)| layout),
		[Layout::Featured, Layout::Chapters, Layout::Row]
	));
}

#[aidoku_test]
fn review_deduplication_is_off_by_default_and_keeps_the_earliest_upload() {
	assert_eq!(uploads(false, false).len(), 3);
	for reversed in [false, true] {
		let mut keys: Vec<_> = uploads(true, reversed)
			.into_iter()
			.map(|chapter| chapter.key)
			.collect();
		keys.sort_unstable();
		assert_eq!(
			keys,
			["67000001aaaaaaaaaaaaaaaa", "68000002aaaaaaaaaaaaaaaa"]
		);
	}
	let settings = include_str!("../res/settings.json");
	assert!(settings.contains("\"key\": \"deduplicateChapters\",\n\t\t\t\t\"title\": \"Deduplicate Chapters\",\n\t\t\t\t\"default\": false"));
}

#[aidoku_test]
fn review_chapter_names_dates_and_sources() {
	let chapters = uploads(false, false);
	assert_eq!(chapters[0].title.as_deref(), Some("The Return"));
	assert_eq!(chapters[1].title, None);
	assert_eq!(chapters[2].title, None);
	assert_eq!(chapters[0].chapter_number, Some(2.0));
	assert_eq!(chapters[0].date_uploaded, Some(0x69000003));
	assert_eq!(chapters[1].scanlators, Some(vec!["COMIX".into()]));
	assert_eq!(
		chapters[0].url.as_deref(),
		Some("https://lgbtoon.com/title/x/chapter/69000003aaaaaaaaaaaaaaaa")
	);
}

#[aidoku_test]
fn deep_links() {
	let source = LGBToon::new();
	let link = |url: &str| source.handle_deep_link(url.into()).unwrap();
	assert!(matches!(
		link("https://lgbtoon.com/title/how-to-be-the-chosen-one/"),
		Some(DeepLinkResult::Manga { key }) if key == SERIES
	));
	assert!(matches!(
		link("https://lgbtoon.com/title/01-shoot-for-the-stars/chapter/69414bb8e65ca3a9b14186b0?x=1"),
		Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == HOSTED.0 && key == HOSTED.1
	));
	assert!(link("https://lgbtoon.com/browse").is_none());
	assert!(link("https://lgbtoon.com/title/").is_none());
}

#[aidoku_test]
fn browse_pages_and_sorts() {
	reset();
	// Follower counts barely move between two requests, unlike update times.
	let followed = || {
		vec![FilterValue::Sort {
			id: "sort".into(),
			index: 4,
			ascending: false,
		}]
	};
	let first = search(None, followed());
	assert_eq!(first.entries.len(), 24);
	assert!(first.has_next_page);
	let second = LGBToon::new()
		.get_search_manga_list(None, 2, followed())
		.unwrap();
	assert!(
		second
			.entries
			.iter()
			.all(|manga| first.entries.iter().all(|other| other.key != manga.key))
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
fn keyword_and_nothing_found() {
	reset();
	let result = search(Some("Shoot for the Stars"), Vec::new());
	assert!(result.entries.iter().any(|manga| manga.key == HOSTED.0));
	let none = search(Some("zzqqxxnotatitle"), Vec::new());
	assert!(none.entries.is_empty() && !none.has_next_page);
}

#[aidoku_test]
fn pasted_series_link() {
	reset();
	let result = search(
		Some("https://lgbtoon.com/title/how-to-be-the-chosen-one"),
		Vec::new(),
	);
	assert_eq!(result.entries.len(), 1);
	assert_eq!(result.entries[0].key, SERIES);
	assert!(result.entries[0].description.is_none());
}

#[aidoku_test]
fn filters_narrow_results() {
	reset();
	let titles = |filters| {
		search(None, filters)
			.entries
			.into_iter()
			.map(|manga| manga.key)
			.collect::<Vec<_>>()
	};
	let all = titles(Vec::new());
	for filters in [
		vec![multi("type", &["manhua"], &[])],
		vec![select("demographic", "girls-love")],
		vec![multi("genre", &["Isekai"], &[])],
		vec![multi("theme", &["Zombies"], &[])],
		vec![multi("genre", &[], &["Romance"])],
		vec![FilterValue::Text {
			id: "author".into(),
			value: "Pak Mi Nam".into(),
		}],
	] {
		let found = titles(filters);
		assert!(!found.is_empty());
		assert_ne!(found, all);
	}
}

#[aidoku_test]
fn settings_apply_and_filters_override_them() {
	reset();
	defaults_set("subgenre", DefaultValue::String("girls-love".into()));
	let gl = search(None, Vec::new());
	let bl = search(None, vec![select("demographic", "boys-love")]);
	let any = search(None, vec![select("demographic", "any")]);
	assert!(!gl.entries.is_empty() && !bl.entries.is_empty());
	assert!(
		gl.entries
			.iter()
			.all(|manga| bl.entries.iter().all(|other| other.key != manga.key))
	);
	assert!(!any.entries.is_empty());

	reset();
	defaults_set("format", DefaultValue::String("manga".into()));
	let manga = search(None, Vec::new());
	let manhwa = search(None, vec![multi("type", &["manhwa"], &[])]);
	assert!(
		manga
			.entries
			.iter()
			.all(|title| manhwa.entries.iter().all(|other| other.key != title.key))
	);

	reset();
	defaults_set("excludedTags", strings(&["Harem"]));
	let without = search(Some("How to Be the Chosen One"), Vec::new());
	assert!(without.entries.iter().all(|manga| manga.key != SERIES));
	let with = search(
		Some("How to Be the Chosen One"),
		vec![multi("theme", &["Harem"], &[])],
	);
	assert!(with.entries.iter().any(|manga| manga.key == SERIES));

	reset();
	defaults_set("excludedCreators", strings(&[" pak mi nam "]));
	let hidden = search(Some("How to Be the Chosen One"), Vec::new());
	assert!(hidden.entries.iter().all(|manga| manga.key != SERIES));
	reset();
}

#[aidoku_test]
fn details_from_title_page() {
	reset();
	let manga = update(SERIES, true, false);
	assert_eq!(manga.title, "How to be the Chosen One");
	assert!(manga.cover.is_some());
	assert_eq!(manga.authors, Some(vec!["Pak Mi Nam".into()]));
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.content_rating, ContentRating::Safe);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	let tags = manga.tags.unwrap();
	assert!(tags.contains(&"Harem".into()) && tags.is_sorted());
	// The runner's fragments have no body, so descriptions are checked in the app.
	assert!(manga.chapters.is_none());
}

#[aidoku_test]
fn review_flight_text_rows_resolve_references() {
	let html = r#"<script>self.__next_f.push([1,"1:T8,two\nline2:[\"$\",\"div\",null,{\"synopsisHtml\":\"$1\",\"chapters\":[]}]\n"])</script>"#;
	let doc = aidoku::imports::html::Html::parse(html).unwrap();
	let value: serde_json::Value = rsc::extract(&doc, &["synopsisHtml", "chapters"]).unwrap();
	assert_eq!(value["synopsisHtml"], "two\nline");
	// A long synopsis on this series is such a reference.
	assert!(update("winterfield", true, false).title == "Winterfield");
}

#[aidoku_test]
fn chapters_only_update() {
	reset();
	let manga = update(HOSTED.0, false, true);
	assert!(manga.description.is_none());
	let chapters = manga.chapters.unwrap();
	assert!(chapters.iter().any(|chapter| chapter.key == HOSTED.1));
	assert!(chapters.iter().all(|chapter| chapter.language.is_none()));

	defaults_set("deduplicateChapters", DefaultValue::Bool(true));
	let deduplicated = update(HOSTED.0, false, true).chapters.unwrap();
	assert!(deduplicated.len() < chapters.len());
	reset();
}

#[aidoku_test]
fn unknown_series_fails() {
	assert!(
		LGBToon::new()
			.get_manga_update(
				Manga {
					key: "zzqqxx-no-such-series".into(),
					..Default::default()
				},
				true,
				true,
			)
			.is_err()
	);
}

#[aidoku_test]
fn pages_of_a_hosted_chapter() {
	let pages = LGBToon::new()
		.get_page_list(
			Manga {
				key: HOSTED.0.into(),
				..Default::default()
			},
			Chapter {
				key: HOSTED.1.into(),
				..Default::default()
			},
		)
		.unwrap();
	assert!(!pages.is_empty());
}

#[aidoku_test]
fn unhosted_upload_fails_instead_of_opening_another_chapter() {
	let result = LGBToon::new().get_page_list(
		Manga {
			key: HOSTED.0.into(),
			..Default::default()
		},
		Chapter {
			key: UNHOSTED.into(),
			..Default::default()
		},
	);
	assert!(result.is_err());
}

#[aidoku_test]
fn home_rows() {
	reset();
	let home = LGBToon::new().get_home().unwrap();
	assert_eq!(home.components.len(), 3);
	let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
		panic!("featured row");
	};
	assert!(
		entries
			.iter()
			.any(|manga| manga.description.is_some() && manga.tags.is_some())
	);
	let HomeComponentValue::MangaChapterList { entries, .. } = &home.components[1].value else {
		panic!("latest row");
	};
	// The runner's date parser can't read ISO fractions, so dates are checked in the app.
	assert!(!entries.is_empty());
	assert!(entries.iter().all(|entry| {
		!entry.chapter.key.is_empty()
			&& entry.chapter.chapter_number.is_some()
			&& entry.chapter.url.is_none()
	}));
	let HomeComponentValue::Scroller { entries, .. } = &home.components[2].value else {
		panic!("new row");
	};
	assert!(entries.iter().all(|link| link.subtitle.is_none()));
}

#[aidoku_test]
fn listings_and_unknown_listing() {
	reset();
	let source = LGBToon::new();
	for sort in SORTS {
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
