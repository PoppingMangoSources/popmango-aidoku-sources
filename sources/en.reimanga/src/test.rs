#![expect(clippy::unwrap_used)]

use super::{
	ReiManga,
	helpers::{chapter_title, compact_count, content_rating},
	home::layout,
	models::{ChapterItem, Series, SeriesDetails},
	reader::ChapterImages,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ImageRequestProvider, Listing, ListingProvider, Manga, MangaPageResult, MangaStatus,
	PageContent, Source, Viewer,
	alloc::{String, Vec, collections::BTreeSet, format, vec},
};
use aidoku_test::aidoku_test;
use serde_json::{from_value, json};

const KEY: &str = "the-remarried-empress-gupnq-75096";

fn manga(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

fn multi(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let ids = |list: &[&str]| list.iter().map(|id| String::from(*id)).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: ids(included),
		excluded: ids(excluded),
	}
}

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
	}
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	ReiManga
		.get_search_manga_list(query.map(Into::into), page, filters)
		.unwrap()
}

fn keys(result: &MangaPageResult) -> Vec<&str> {
	result.entries.iter().map(|e| e.key.as_str()).collect()
}

fn assert_cards(entries: &[Manga]) {
	assert!(!entries.is_empty());
	for entry in entries {
		assert!(!entry.key.is_empty() && !entry.title.is_empty() && entry.cover.is_some());
		assert!(entry.tags.is_none() && entry.description.is_none() && entry.authors.is_none());
	}
}

fn series(extra: &serde_json::Value) -> Series {
	let mut value = json!({ "id": 7, "title": "A Title", "name_url": "a-title" });
	value
		.as_object_mut()
		.unwrap()
		.extend(extra.as_object().unwrap().clone());
	from_value(value).unwrap()
}

#[aidoku_test]
fn review_home_order_and_components() {
	let feed = || vec![series(&json!({ "chapter_number": "2", "rating": "8.0" }))];
	let home = layout([feed(), feed(), feed(), feed(), feed()]);
	let titles: Vec<&str> = home
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect();
	assert_eq!(
		titles,
		[
			"Featured",
			"Most Read This Week",
			"New Manga",
			"Latest Updates",
			"Top Rated"
		]
	);
	assert!(matches!(
		home.components[0].value,
		HomeComponentValue::BigScroller { .. }
	));
	assert!(matches!(
		home.components[1].value,
		HomeComponentValue::MangaList {
			page_size: Some(4),
			..
		}
	));
	assert!(matches!(
		home.components[2].value,
		HomeComponentValue::Scroller { .. }
	));
	assert!(matches!(
		home.components[3].value,
		HomeComponentValue::MangaChapterList { .. }
	));
	assert!(matches!(
		home.components[4].value,
		HomeComponentValue::Scroller { .. }
	));
	assert!(
		layout([vec![], vec![], vec![], vec![], vec![]])
			.components
			.is_empty()
	);
}

#[aidoku_test]
fn review_featured_pills() {
	let featured = series(&json!({
		"rating": 6.94, "view_count": 3979232, "genres": ["Romance", "Drama"], "description": "One\nTwo"
	}))
	.into_featured();
	assert_eq!(
		featured.tags.unwrap(),
		["★ 6.9", "4.0M Views", "Drama", "Romance"]
	);
	assert_eq!(featured.description.as_deref(), Some("One  \nTwo"));
	// A new series has neither
	let bare = series(&json!({ "rating": 0, "view_count": 0, "description": "" })).into_featured();
	assert_eq!(bare.tags.unwrap(), Vec::<String>::new());
	assert_eq!(bare.description, None);
	assert_eq!(compact_count(999), "999");
	assert_eq!(compact_count(36_629), "36.6K");
}

#[aidoku_test]
fn review_details() {
	let details: SeriesDetails = from_value(json!({ "manga": {
		"id": 7, "title": "A Title", "name_url": "a-title", "completed": 1, "is_adult": 0,
		"genres": [{ "name": "Romance" }], "tags": [{ "name": "Long Strip" }, { "name": "Ecchi" }],
		"authors": [{ "name": "One", "type": 0 }, { "name": "One", "type": 1 }, { "name": "Two", "type": 1 }],
	} }))
	.unwrap();
	let details = details.manga.into_details();
	assert_eq!(details.key, "a-title-7");
	assert_eq!(details.status, MangaStatus::Completed);
	assert_eq!(details.content_rating, ContentRating::Suggestive);
	assert_eq!(details.viewer, Viewer::Webtoon);
	assert_eq!(details.authors.unwrap(), ["One", "Two"]);
	assert_eq!(details.tags.unwrap(), ["Ecchi", "Long Strip", "Romance"]);
	assert_eq!(content_rating(true, &[]), ContentRating::NSFW);
	assert_eq!(content_rating(false, &[]), ContentRating::Unknown);
}

#[aidoku_test]
fn review_chapter_titles() {
	for (name, number, expected) in [
		("Chapter 256", 256.0, None),
		("Ch 97 ", 97.0, None),
		("Ch.92 : (Uncensored) ", 92.0, Some("(Uncensored)")),
		("85 (Uncensored)", 85.0, Some("(Uncensored)")),
		(
			"Side Story 1 (Official)",
			103.0,
			Some("Side Story 1 (Official)"),
		),
		("5 Days Later", 5.0, Some("5 Days Later")),
		("author's note ", 102.5, Some("author's note")),
	] {
		assert_eq!(
			chapter_title(name, Some(number)).as_deref(),
			expected,
			"{name}"
		);
	}
	let chapter: Chapter = from_value::<ChapterItem>(json!({
		"id": 100336618, "name": "Chapter 256", "chapter_number": "256",
		"created_at": "2026-12-31T17:10:15.000Z"
	}))
	.unwrap()
	.into();
	assert_eq!(chapter.key, "100336618");
	assert_eq!(chapter.chapter_number, Some(256.0));
}

#[aidoku_test]
fn review_page_sources() {
	let packed: ChapterImages = from_value(json!({
		"images": [{ "image_url": null }, { "image_url": null }, { "image_url": null }],
		"pack": {
			"urls": ["https://cdn.test/1.rpk", "https://cdn.test/2.rpk"],
			"index": { "p": [[10, 800, 900], [5, 800, 900], [7, 800, 900]], "s": [2, 1] }
		}
	}))
	.unwrap();
	assert_eq!(
		packed.into_urls().unwrap(),
		[
			"https://cdn.test/1.rpk#bytes=0-9",
			"https://cdn.test/1.rpk#bytes=10-14",
			"https://cdn.test/2.rpk#bytes=0-6"
		]
	);
	let images = |value| from_value::<ChapterImages>(value).ok().unwrap().into_urls();
	assert_eq!(
		images(json!({ "images": [{ "image_url": "https://cdn.test/1.webp" }], "pack": null }))
			.unwrap(),
		["https://cdn.test/1.webp"]
	);
	assert!(images(json!({ "images": [{ "image_url": null }] })).is_err());
	assert!(images(json!({ "images": [] })).is_err());
}

#[aidoku_test]
fn review_deep_links() {
	let link = |url: &str| ReiManga.handle_deep_link(url.into()).unwrap();
	assert_eq!(
		link(&format!("https://reimanga.net/manga/{KEY}?from=home")),
		Some(DeepLinkResult::Manga { key: KEY.into() })
	);
	assert_eq!(
		link(&format!("https://reimanga.net/manga/{KEY}/100336618")),
		Some(DeepLinkResult::Chapter {
			manga_key: KEY.into(),
			key: "100336618".into()
		})
	);
	assert_eq!(link("https://reimanga.net/latest-update"), None);
}

#[aidoku_test]
fn live_browse_sorts_and_pages() {
	let mut firsts = BTreeSet::new();
	for index in 0..5 {
		let result = search(None, 1, vec![sort(index)]);
		assert_cards(&result.entries);
		assert!(result.has_next_page);
		firsts.insert(result.entries[0].key.clone());
	}
	assert!(firsts.len() > 3);
	let (one, two) = (
		search(None, 1, vec![sort(2)]),
		search(None, 2, vec![sort(2)]),
	);
	assert!(keys(&one).iter().all(|key| !keys(&two).contains(key)));
	assert!(keys(&search(Some("remarried empress"), 1, vec![])).contains(&KEY));
	assert!(search(Some("zzqqxxnothing"), 1, vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_filters() {
	let wide = search(None, 1, vec![sort(2), multi("genre", &["romance"], &[])]);
	let narrow = search(
		None,
		1,
		vec![
			sort(2),
			multi("genre", &["romance"], &["drama"]),
			multi("tag", &["long-strip"], &["smut"]),
		],
	);
	assert_cards(&narrow.entries);
	assert_ne!(keys(&wide), keys(&narrow));
	let first = ReiManga
		.get_manga_update(manga(&narrow.entries[0].key), true, false)
		.unwrap();
	let tags = first.tags.unwrap();
	for tag in ["Romance", "Long Strip"] {
		assert!(tags.iter().any(|name| name == tag), "{tags:?}");
	}
	for tag in ["Drama", "Smut"] {
		assert!(!tags.iter().any(|name| name == tag), "{tags:?}");
	}
	let all = search(None, 1, vec![sort(2)]);
	let without = search(None, 1, vec![sort(2), multi("genre", &[], &["drama"])]);
	assert_cards(&without.entries);
	assert_ne!(keys(&all), keys(&without));
	let status = |value: &str| FilterValue::Select {
		id: "status".into(),
		value: value.into(),
	};
	let completed = search(None, 1, vec![sort(2), status("completed")]);
	let ongoing = search(None, 1, vec![sort(2), status("ongoing")]);
	assert!(
		keys(&completed)
			.iter()
			.all(|key| !keys(&ongoing).contains(key))
	);
}

#[aidoku_test]
fn live_home_and_listings() {
	let home = ReiManga.get_home().unwrap();
	assert_eq!(home.components.len(), 5);
	let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
		panic!("no featured row");
	};
	for entry in entries {
		assert!(entry.description.is_some(), "{}", entry.key);
		let tags = entry.tags.as_ref().unwrap();
		assert!(tags[0].starts_with("★") && tags[1].ends_with(" Views"));
	}
	let HomeComponentValue::MangaChapterList { entries, .. } = &home.components[3].value else {
		panic!("no latest row");
	};
	assert!(!entries.is_empty());
	for entry in entries {
		assert!(entry.chapter.chapter_number.is_some());
	}
	for id in ["newest", "latest", "scored"] {
		let listing = Listing {
			id: id.into(),
			..Default::default()
		};
		let page = ReiManga.get_manga_list(listing, 2).unwrap();
		assert_cards(&page.entries);
	}
}

#[aidoku_test]
fn live_series_and_reader() {
	let series = ReiManga.get_manga_update(manga(KEY), true, true).unwrap();
	assert_eq!(series.title, "The Remarried Empress");
	assert!(series.description.is_some() && series.authors.is_some());
	let chapters = series.chapters.unwrap();
	assert!(chapters.len() > 200);
	assert!(chapters[0].chapter_number > chapters[1].chapter_number);

	for chapter in [chapters[0].clone(), chapters[chapters.len() - 1].clone()] {
		let pages = ReiManga.get_page_list(manga(KEY), chapter).unwrap();
		assert!(pages.len() > 3);
		let urls: BTreeSet<String> = pages
			.iter()
			.map(|page| match &page.content {
				PageContent::Url(url, _) => url.clone(),
				_ => panic!("unexpected page"),
			})
			.collect();
		assert_eq!(urls.len(), pages.len());
		for url in urls.into_iter().take(2) {
			let response = ReiManga
				.get_image_request(url.clone(), None)
				.unwrap()
				.send()
				.unwrap();
			assert!(
				(200..300).contains(&response.status_code()),
				"{}",
				response.status_code()
			);
			let data = response.get_data().unwrap();
			assert_eq!(&data[..4], b"RIFF");
			if let Some((_, range)) = url.split_once("#bytes=") {
				let (start, end) = range.split_once('-').unwrap();
				let size = end.parse::<usize>().unwrap() - start.parse::<usize>().unwrap() + 1;
				assert_eq!(data.len(), size);
			}
		}
	}
	assert!(
		ReiManga
			.get_manga_update(manga("nothing-999999999"), true, false)
			.is_err()
	);
}
