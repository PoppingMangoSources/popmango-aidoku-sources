use crate::{
	Dante, Impl, Params, Row,
	helpers::{SearchParams, credits, date, label, parse_path, rating, status},
	home::{Feeds, components},
	models::{Block, Details, DetailsPage, Entry},
	rsc,
};
use aidoku::{
	ContentRating, DeepLinkHandler, DeepLinkResult, HomeComponent, HomeComponentValue, LinkValue,
	Listing, ListingProvider, MangaStatus, Source, Viewer,
	alloc::{String, Vec, format, vec},
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use serde_json::{Value, from_value, json};

const BASE_URL: &str = "https://example.com";
const HOME_ROWS: &[(&str, Row)] = &[
	("Pinned Collection", Row::Pinned),
	("Top Rated", Row::TopRated),
	("Most Popular", Row::Popular),
	("Latest Updates", Row::Updates),
	("Complete Collection", Row::Completed),
	("Newest", Row::Newest),
	("On Sale Now", Row::OnSale),
	("Latest Novels", Row::Novels),
	("Novel Updates", Row::NovelUpdates),
];
const PARAMS: Params = Params {
	base_url: BASE_URL,
	home_rows: HOME_ROWS,
};

struct Example;

impl Impl for Example {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		PARAMS
	}
}

fn series(id: &str, kind: &str, genres: &[&str]) -> Value {
	json!({
		"id": id, "title": format!(" {id} "), "contentKind": kind, "cover": format!("/covers/{id}.webp"),
		"type": if kind == "novel" { "novel" } else { "Manhwa" }, "status": "Ongoing",
		"description": "**Bold** *line*\r\nNext line", "genres": genres, "author": "Maut, Aurora Studio",
		"artist": "N/A", "createdAt": "2026-12-27T10:11:20.000Z", "latestUpdatedAtTimestamp": 1.0,
		"chapters": 12,
	})
}

fn chapter(id: &str, number: f32, locked: bool) -> Value {
	json!({
		"id": format!("{id}-ch{number}"), "number": number, "title": format!("Chapter {number}"),
		"addedAt": "2026-12-27T10:11:20.000Z", "isLocked": locked,
	})
}

fn entry(value: Value) -> Entry {
	from_value(value).unwrap()
}

fn latest(id: &str, kind: &str, chapters: Vec<Value>) -> Details {
	let mut value = series(id, kind, &["Drama"]);
	value["chapters"] = Value::Array(chapters);
	from_value(value).unwrap()
}

fn feeds() -> Feeds {
	let mut done = series("done", "manga", &["Drama"]);
	done["status"] = json!("completed");
	let mut old = series("old", "manga", &["BL"]);
	old["createdAt"] = json!("30-08-2025, 09:09 am");
	let mut book = series("book", "novel", &["Drama"]);
	book["createdAt"] = json!("02-09-2025, 09:09 am");
	Feeds {
		catalogue: vec![
			entry(old),
			entry(series("adult", "manga", &["Smut"])),
			entry(done),
			entry(book),
		],
		latest: vec![
			latest(
				"adult",
				"manga",
				vec![chapter("adult", 4.0, true), chapter("adult", 3.0, false)],
			),
			latest("shut", "manga", vec![chapter("shut", 9.0, true)]),
			latest("book", "novel", vec![chapter("book", 2.0, false)]),
		],
		pinned: from_value(json!({"pintoons": ["adult", "gone"]})).unwrap(),
		ratings: from_value(json!({"ratings": [
			{"mangaId": "adult", "averageRating": 9.89}, {"mangaId": "old", "averageRating": 9.5},
		]}))
		.unwrap(),
		popular: from_value(json!([{"mangaId": "old", "viewCount": 7}])).unwrap(),
		sales: from_value(json!({"sales": [{"mangaId": "book"}]})).unwrap(),
	}
}

fn row<'a>(layout: &'a [HomeComponent], title: &str) -> &'a HomeComponentValue {
	&layout
		.iter()
		.find(|component| component.title.as_deref() == Some(title))
		.unwrap()
		.value
}

fn keys(value: &HomeComponentValue) -> Vec<&str> {
	match value {
		HomeComponentValue::BigScroller { entries, .. } => {
			entries.iter().map(|manga| manga.key.as_str()).collect()
		}
		HomeComponentValue::MangaChapterList { entries, .. } => entries
			.iter()
			.map(|entry| entry.chapter.key.as_str())
			.collect(),
		HomeComponentValue::MangaList { entries, .. }
		| HomeComponentValue::Scroller { entries, .. } => entries
			.iter()
			.map(|link| match &link.value {
				Some(LinkValue::Manga(manga)) => {
					assert!(link.subtitle.is_none());
					manga.key.as_str()
				}
				_ => panic!("A card doesn't open a series"),
			})
			.collect(),
		_ => panic!("Unexpected component"),
	}
}

fn block(value: Value) -> String {
	from_value::<Block>(value).unwrap().markdown()
}

#[aidoku_test]
fn review_home_rows_follow_the_params() {
	let layout = components(&PARAMS, feeds());
	let titles: Vec<_> = layout
		.iter()
		.map(|component| component.title.as_deref().unwrap())
		.collect();
	assert_eq!(
		titles,
		HOME_ROWS
			.iter()
			.map(|(title, _)| *title)
			.collect::<Vec<_>>()
	);
	for (title, expected) in [
		("Pinned Collection", vec!["/manga/adult"]),
		("Top Rated", vec!["/manga/adult", "/manga/old"]),
		("Most Popular", vec!["/manga/old"]),
		("Latest Updates", vec!["/read/adult-ch3"]),
		("Complete Collection", vec!["/manga/done"]),
		("On Sale Now", vec!["/novel/book"]),
		("Latest Novels", vec!["/novel/book"]),
		("Novel Updates", vec!["/novel/book/2"]),
	] {
		assert_eq!(keys(row(&layout, title)), expected, "{title}");
	}
	// Dates compare as dates: "30-08-2025" is older than "02-09-2025". The runner can't read the
	// other two's ISO dates, so they come last here.
	assert_eq!(
		keys(row(&layout, "Newest"))[..2],
		["/novel/book", "/manga/old"]
	);
	assert!(matches!(
		row(&layout, "Top Rated"),
		HomeComponentValue::MangaList {
			ranking: true,
			page_size: Some(3),
			..
		}
	));
}

#[aidoku_test]
fn review_big_scroller_shows_what_the_catalogue_has() {
	let layout = components(&PARAMS, feeds());
	let HomeComponentValue::BigScroller { entries, .. } = row(&layout, "Pinned Collection") else {
		panic!("Pinned Collection is not a big scroller");
	};
	let manga = &entries[0];
	assert_eq!(manga.title, "adult");
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://example.com/covers/adult.webp")
	);
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert_eq!(manga.description.as_deref(), Some("Bold line\r\nNext line"));
	assert_eq!(
		manga.tags.as_deref().unwrap(),
		["★ 9.89", "Manhwa", "12 Chapters", "Smut"]
	);
}

#[aidoku_test]
fn review_settings_reach_every_home_row() {
	defaults_set("hideLocked", DefaultValue::Bool(false));
	defaults_set("labelNovels", DefaultValue::Bool(false));
	defaults_set(
		"excludedGenres",
		DefaultValue::StringArray(vec!["Smut".into()]),
	);
	let layout = components(&PARAMS, feeds());
	assert!(
		layout
			.iter()
			.all(|component| component.title.as_deref() != Some("Pinned Collection"))
	);
	assert_eq!(keys(row(&layout, "Top Rated")), ["/manga/old"]);
	assert_eq!(
		keys(row(&layout, "Latest Updates")),
		["/read/adult-ch4", "/read/shut-ch9"]
	);
	let HomeComponentValue::MangaChapterList { entries, .. } = row(&layout, "Novel Updates") else {
		panic!("Novel Updates is not a chapter list");
	};
	assert_eq!(entries[0].manga.title, "book");
	defaults_set("labelNovels", DefaultValue::Bool(true));
	assert_eq!(
		entry(series("book", "novel", &[])).card(BASE_URL).title,
		"book (Novel)"
	);
	for title in ["Book [Novel]", "Book (Novel)"] {
		assert_eq!(
			entry(series(title, "novel", &[])).card(BASE_URL).title,
			title
		);
	}
}

#[aidoku_test]
fn review_search_matches_every_axis() {
	let book = entry(series("book", "novel", &["\u{200b}Age gap", "Drama"]));
	let search = |change: fn(&mut SearchParams)| {
		let mut search = SearchParams::new(None);
		change(&mut search);
		search.matches(&book)
	};
	assert!(search(|_| {}));
	assert!(search(|s| s.genres = vec!["Age Gap".into(), "BL".into()]));
	assert!(!search(|s| s.genres = vec!["BL".into()]));
	assert!(!search(|s| s.excluded_genres = vec!["Age Gap".into()]));
	assert!(search(|s| s.types = vec!["Manhwa".into(), "Novel".into()]));
	assert!(!search(|s| s.types = vec!["Manhwa".into()]));
	assert!(search(|s| s.novels = Some(true)));
	assert!(!search(|s| s.novels = Some(false)));
	assert!(search(|s| s.status = Some("ongoing".into())));
	assert!(!search(|s| s.status = Some("completed".into())));
	assert!(SearchParams::new(Some("BOO".into())).matches(&book));
	assert!(!SearchParams::new(Some("zzz".into())).matches(&book));
}

#[aidoku_test]
fn review_details_and_chapters() {
	let mut comic = latest("a", "manga", Vec::new());
	let manga = comic.details(BASE_URL);
	assert_eq!(manga.key, "/manga/a");
	assert_eq!(manga.url.as_deref(), Some("https://example.com/manga/a"));
	assert_eq!(
		manga.description.as_deref(),
		Some("**Bold** *line*  \nNext line")
	);
	assert_eq!(manga.authors.unwrap(), ["Maut", "Aurora Studio"]);
	assert_eq!(manga.artists, None);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	comic.r#type = Some("Manga".into());
	assert_eq!(comic.details(BASE_URL).viewer, Viewer::RightToLeft);

	let named = |title: &str| {
		let mut value = chapter("a", 27.0, true);
		value["title"] = json!(title);
		latest("a", "manga", vec![value]).chapters[0].chapter("/manga/a")
	};
	let plain = named("Chapter 27");
	assert_eq!(plain.key, "/read/a-ch27");
	assert_eq!(plain.title, None);
	assert_eq!(plain.chapter_number, Some(27.0));
	assert!(plain.locked);
	assert_eq!(named("Ch.27").title, None);
	for title in ["Ch.27 : Season 2", "Prologue + Chapter 1", "The End"] {
		assert_eq!(named(title).title.as_deref(), Some(title));
	}
}

#[aidoku_test]
fn review_flight_text_rows_resolve() {
	let text = "A story:\nwith “quotes”";
	let mut details = series("a", "manga", &[]);
	details["description"] = json!("$1f");
	details["chapters"] = json!([]);
	let flight = format!(
		"0:{{\"P\":null}}\n1f:T{:x},{text}2:[\"$\",\"$L1\",null,{}]\n",
		text.len(),
		json!({"dataDetails": details})
	);
	let page: DetailsPage = rsc::objects(&flight, &["dataDetails"]).pop().unwrap();
	assert_eq!(
		page.data_details.details(BASE_URL).description.as_deref(),
		Some("A story:  \nwith “quotes”")
	);
	assert!(rsc::objects::<DetailsPage>("0:{}\n", &["dataDetails"]).is_empty());
}

#[aidoku_test]
fn review_novel_blocks_become_markdown() {
	assert_eq!(block(json!({"kind": "hr"})), "---");
	assert_eq!(
		block(json!({"kind": "heading", "level": 3, "text": "One"})),
		"### One"
	);
	assert_eq!(block(json!({"kind": "quote", "text": "Hi"})), "> Hi");
	assert_eq!(
		block(json!({
			"kind": "paragraph", "text": "😀 a word* here",
			"spans": [
				{"start": 3, "end": 5, "kind": "italic"},
				{"start": 5, "end": 9, "kind": "bold"},
				{"start": 11, "end": 15, "kind": "highlight"},
			],
		})),
		"😀 *a* **word**\\* here"
	);
}

#[aidoku_test]
fn review_links_map_to_the_same_keys() {
	let source = Dante::<Example>::new();
	let open = |path: &str| {
		source
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	let manga = |key: &str| Some(DeepLinkResult::Manga { key: key.into() });
	let chapter = |manga_key: &str, key: &str| {
		Some(DeepLinkResult::Chapter {
			manga_key: manga_key.into(),
			key: key.into(),
		})
	};
	assert_eq!(open("/manga/a-ch-b/?x=1"), manga("/manga/a-ch-b"));
	assert_eq!(open("/novel/book"), manga("/novel/book"));
	assert_eq!(
		open("/read/a-ch-b-ch12#top"),
		chapter("/manga/a-ch-b", "/read/a-ch-b-ch12")
	);
	assert_eq!(
		open("/novel/book/2/"),
		chapter("/novel/book", "/novel/book/2")
	);
	assert_eq!(open("/genre"), None);
	assert_eq!(parse_path(&PARAMS, "a title"), None);
}

#[aidoku_test]
fn review_labels_credits_and_states() {
	assert_eq!(label("\u{200b}older top "), "Older Top");
	assert_eq!(label("Age-gap"), "Age-Gap");
	assert_eq!(label("BL"), "BL");
	assert_eq!(
		credits(Some("COMO  /  Dori, COMO")).unwrap(),
		["COMO", "Dori"]
	);
	assert_eq!(credits(Some("N/A")), None);
	assert_eq!(credits(Some("")), None);
	assert_eq!(status("ONGOING"), MangaStatus::Ongoing);
	assert_eq!(status("Hot"), MangaStatus::Unknown);
	assert_eq!(rating(&[]), ContentRating::Unknown);
	assert_eq!(rating(&["Drama".into()]), ContentRating::Safe);
	assert_eq!(rating(&["Mature".into()]), ContentRating::Suggestive);
	assert_eq!(date("28-08-2025, 09:09 am"), Some(1_756_372_140));
}

#[aidoku_test]
fn review_unknown_listing_errors() {
	let listing = Listing {
		id: "nope".into(),
		..Default::default()
	};
	assert!(Dante::<Example>::new().get_manga_list(listing, 1).is_err());
}
