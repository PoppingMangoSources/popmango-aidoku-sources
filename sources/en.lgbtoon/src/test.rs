#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	ContentRating, Home, HomeComponentValue, MangaStatus, Viewer,
	alloc::string::ToString,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use home::{Layout, SECTIONS};
use models::{ChapterItem, Detail, Title, synopsis_markdown};

const SERIES: &str = "how-to-be-the-chosen-one";
const HOSTED: (&str, &str) = ("01-shoot-for-the-stars", "69414bb8e65ca3a9b14186b0");
const FALLBACK_UPLOAD: &str = "68dca46e1ec6dc083a2dd6a2";

const UPLOADS: &str = r#"[
	{"id":"69000004aaaaaaaaaaaaaaaa","number":30,"name":"Chapter 30 - S1 End","source":"GROUP_A"},
	{"id":"69000003aaaaaaaaaaaaaaaa","number":2,"name":"Chapter 2: The Return","source":"GROUP_A"},
	{"id":"68000002aaaaaaaaaaaaaaaa","number":2,"name":"Ch.2","source":"GROUP_B"},
	{"id":"67000001aaaaaaaaaaaaaaaa","number":1,"name":"SCANSLATION","source":"GROUP_B"},
	{"id":"66000005aaaaaaaaaaaaaaaa","number":0,"name":"Prologue","source":"GROUP_B"},
	{"id":"66000004aaaaaaaaaaaaaaaa","number":0,"name":"Notice","source":"GROUP_B"}
]"#;

fn strings(values: &[&str]) -> DefaultValue {
	DefaultValue::StringArray(values.iter().map(|value| value.to_string()).collect())
}

// The runner retains a value set to `Null`, so each default is written explicitly.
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
fn review_filters_and_search_query_contract() {
	reset();
	let filters: serde_json::Value =
		serde_json::from_str(include_str!("../res/filters.json")).unwrap();
	assert_eq!(filters[0]["type"], "sort");
	assert_eq!(filters[0]["canAscend"], false);
	assert!(
		filters
			.as_array()
			.unwrap()
			.iter()
			.any(|f| f["id"] == "keywords" && f["type"] == "text")
	);

	let mut params = SearchParams::new(Some(" Shoot ".into()));
	params.types = vec!["manhwa".into()];
	params.subgenre = Some("boys-love".into());
	params.keywords = Some("omegaverse".into());
	let url = params.url(2, 24);
	assert!(url.contains("keyword=%20Shoot%20"));
	assert!(url.contains("type=manhwa"));
	assert!(url.contains("demographics=boys-love"));
	assert!(url.contains("keywords=omegaverse"));
	assert!(url.contains("sort=chapter_updated_at:desc"));
	assert!(url.contains("page=2&limit=24"));
}

#[aidoku_test]
fn review_deduplication_is_off_by_default_and_preserves_unnumbered_extras() {
	assert_eq!(uploads(false, false).len(), 6);
	for reversed in [false, true] {
		let mut keys: Vec<_> = uploads(true, reversed)
			.into_iter()
			.map(|chapter| chapter.key)
			.collect();
		keys.sort_unstable();
		assert_eq!(
			keys,
			[
				"66000004aaaaaaaaaaaaaaaa",
				"66000005aaaaaaaaaaaaaaaa",
				"67000001aaaaaaaaaaaaaaaa",
				"68000002aaaaaaaaaaaaaaaa",
				"69000004aaaaaaaaaaaaaaaa",
			]
		);
	}
	let settings = include_str!("../res/settings.json");
	assert!(settings.contains(
		"\"key\": \"deduplicateChapters\",\n\t\t\t\t\"title\": \"Deduplicate Chapters\",\n\t\t\t\t\"default\": false"
	));
}

#[aidoku_test]
fn review_chapter_names_dates_and_sources() {
	let chapters = uploads(false, false);
	assert_eq!(chapters[0].title.as_deref(), Some("S1 End"));
	assert_eq!(chapters[0].chapter_number, Some(30.0));
	assert_eq!(chapters[1].title.as_deref(), Some("The Return"));
	assert_eq!(chapters[1].chapter_number, Some(2.0));
	assert_eq!(chapters[1].date_uploaded, Some(0x69000003));
	assert_eq!(chapters[2].title, None);
	assert_eq!(chapters[2].scanlators, Some(vec!["GROUP_B".into()]));
	assert_eq!(chapters[3].title, None);
	assert_eq!(chapters[4].chapter_number, None);
	assert_eq!(chapters[4].title.as_deref(), Some("Prologue"));
	assert_eq!(chapters[5].chapter_number, None);
	assert_eq!(chapters[5].title.as_deref(), Some("Notice"));
	assert_eq!(
		chapters[0].url.as_deref(),
		Some("https://lgbtoon.com/title/x/chapter/30")
	);
}

#[aidoku_test]
fn review_ratings_credits_and_synopsis_html() {
	let adult: Title = serde_json::from_str(
		r#"{"slug":"demo","title":"Demo","tags":["Manga","Adult","Smut"],"author":"Creator","is18plus":false}"#,
	)
	.unwrap();
	let featured = adult.into_featured().unwrap();
	assert_eq!(featured.content_rating, ContentRating::NSFW);
	assert_eq!(featured.authors, None);

	let detail: Detail = serde_json::from_str(
		r#"{
			"slug":"demo",
			"title":"Demo",
			"type":"manhwa",
			"status":"releasing",
			"contentRating":"safe",
			"is18plus":false,
			"genres":[{"title":"Drama"},{"title":"Mature"}],
			"themes":[{"title":"Long Strip"}],
			"authors":[{"title":"Mangobear, Horizon"}],
			"artists":[{"title":"Updating"}],
			"synopsisHtml":"<p>First&#x27;s line<br/>Second line</p><p>Next paragraph</p>",
			"chapters":[]
		}"#,
	)
	.unwrap();
	let manga = Manga::from(detail);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(
		manga.authors,
		Some(vec!["Mangobear".into(), "Horizon".into()])
	);
	assert_eq!(manga.artists, None);
	assert_eq!(
		manga.description.as_deref(),
		Some("First's line  \nSecond line  \n  \nNext paragraph")
	);
	assert_eq!(
		synopsis_markdown("<p>A</p><p>B</p>").as_deref(),
		Some("A  \n  \nB")
	);
}

#[aidoku_test]
fn review_synopsis_keeps_the_sites_markdown() {
	let kept = "*\"Six months...\"* After a stand.\n\n---\n**Links:**\n- [Lezhin](https://a.b/c_d)";
	let synopsis = synopsis_markdown(&format!("<p>{kept}</p>")).unwrap();
	assert_eq!(synopsis, kept.replace('\n', "  \n"));
	assert_eq!(
		synopsis_markdown("<p><b>Graduation.</b>\nEsper & Guide <i>now</i></p>").as_deref(),
		Some("**Graduation.**  \nEsper & Guide *now*")
	);
	assert_eq!(synopsis_markdown("<p> \n</p>"), None);
}

#[aidoku_test]
fn review_chapter_names_drop_the_number_they_repeat() {
	let title = |number: f32, name: &str| {
		let items = serde_json::from_value(serde_json::json!([
			{"id": "69000004aaaaaaaaaaaaaaaa", "number": number, "name": name}
		]))
		.unwrap();
		chapter_list("x", items, false).remove(0).title
	};
	assert_eq!(title(97.0, "Vol.1 Ch.97"), None);
	assert_eq!(title(29.8, "Chapter 29.800000000000004"), None);
	assert_eq!(title(-1.0, "Chapter -1"), None);
	assert_eq!(title(51.0, "Chapter 51 SS END").as_deref(), Some("SS END"));
	assert_eq!(
		title(5.5, "Chapter 05.5 - MelonBooks Leaflet").as_deref(),
		Some("MelonBooks Leaflet")
	);
	assert_eq!(
		title(12.0, "Chapter: 100 Years Later").as_deref(),
		Some("100 Years Later")
	);
	assert_eq!(
		title(42.5, "Volume 9 Extras").as_deref(),
		Some("Volume 9 Extras")
	);
}

#[aidoku_test]
fn review_fallback_uploads_are_the_same_chapter() {
	let items: Vec<ChapterItem> = serde_json::from_str(
		r#"[
			{"id":"1","number":0,"name":"Prologue"},
			{"id":"2","number":0,"name":"Notice"},
			{"id":"3","number":0,"name":"Prologue"},
			{"id":"4","number":0,"name":"Chapter 0"},
			{"id":"5","number":2,"name":"Chapter 2: The Return"},
			{"id":"6","number":2,"name":"SCANSLATION"}
		]"#,
	)
	.unwrap();
	let same = |a: usize, b: usize| items[a].is_same_chapter(&items[b]);
	assert!(same(0, 2) && same(4, 5));
	assert!(!same(0, 1) && !same(0, 3) && !same(3, 4));
}

#[aidoku_test]
fn review_flight_text_rows_resolve_references() {
	let flight = "1:T8,two\nline2:[\"$\",\"div\",null,{\"synopsisHtml\":\"$1\",\"literal\":\"$$5\",\"chapters\":[]}]\n";
	let value: serde_json::Value = rsc::extract(flight, &["synopsisHtml", "chapters"]).unwrap();
	assert_eq!(value["synopsisHtml"], "two\nline");
	assert_eq!(value["literal"], "$5");
}

#[aidoku_test]
fn review_deep_links() {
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
	let Some(DeepLinkResult::Chapter { manga_key, key }) =
		link("https://lgbtoon.com/title/winterfield/chapter/43")
	else {
		panic!("a link by number opens its chapter");
	};
	let chapters = update(&manga_key, false, true).chapters.unwrap();
	let opened = chapters
		.into_iter()
		.find(|chapter| chapter.key == key)
		.unwrap();
	assert_eq!(opened.chapter_number, Some(43.0));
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
		vec![FilterValue::Text {
			id: "keywords".into(),
			value: "omegaverse".into(),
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
	let overridden = search(
		Some("How to Be the Chosen One"),
		vec![FilterValue::Text {
			id: "author".into(),
			value: "Pak Mi Nam".into(),
		}],
	);
	assert!(overridden.entries.iter().any(|manga| manga.key == SERIES));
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
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert!(
		manga
			.description
			.as_deref()
			.is_some_and(|d| d.contains("Cho Sunwon"))
	);
	let tags = manga.tags.unwrap();
	assert!(tags.contains(&"Harem".into()) && tags.is_sorted());
	assert!(manga.chapters.is_none());

	let winterfield = update("winterfield", true, false);
	assert_eq!(winterfield.title, "Winterfield");
	assert_eq!(
		winterfield.authors,
		Some(vec!["Mangobear".into(), "Horizon".into()])
	);
	assert!(
		winterfield
			.description
			.as_deref()
			.is_some_and(|d| !d.starts_with('$'))
	);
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
fn pages_open_whichever_upload_is_ready() {
	for chapter_key in [HOSTED.1, FALLBACK_UPLOAD, "6b2a2207a5276b25ff7911d6"] {
		let pages = LGBToon::new()
			.get_page_list(
				Manga {
					key: HOSTED.0.into(),
					..Default::default()
				},
				Chapter {
					key: chapter_key.into(),
					..Default::default()
				},
			)
			.unwrap();
		assert!(!pages.is_empty());
	}
}

// Each image path names the chapter it belongs to: `/storage/<series>/<volume>/<number>/...`.
#[aidoku_test]
fn latest_chapters_open_the_chapter_asked_for() {
	reset();
	let chapters = update("winterfield", false, true).chapters.unwrap();
	for chapter in chapters.into_iter().take(6) {
		let number = chapter.chapter_number.unwrap();
		let pages = LGBToon::new()
			.get_page_list(
				Manga {
					key: "winterfield".into(),
					..Default::default()
				},
				Chapter {
					key: chapter.key,
					..Default::default()
				},
			)
			.unwrap();
		assert!(pages.iter().all(|page| {
			matches!(&page.content, aidoku::PageContent::Url(url, _) if url.contains(&format!("/{number}/")))
		}));
	}
}

#[aidoku_test]
fn unlisted_chapter_fails() {
	let result = LGBToon::new().get_page_list(
		Manga {
			key: HOSTED.0.into(),
			..Default::default()
		},
		Chapter {
			key: "000000000000000000000000".into(),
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
	assert!(entries.iter().all(|manga| {
		manga
			.authors
			.as_ref()
			.is_none_or(|a| !a.iter().any(|n| n == "Creator"))
	}));
	let HomeComponentValue::MangaChapterList { entries, .. } = &home.components[1].value else {
		panic!("latest row");
	};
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
	for id in ["boys-love", "girls-love", SORTS[0], SORTS[1], SORTS[2]] {
		let listing = Listing {
			id: id.into(),
			name: id.into(),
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
