use super::*;
use crate::{helpers::chapter_title, models::ComicList};
use aidoku::{ContentRating, MangaStatus, Viewer};
use aidoku::{
	Home, HomeComponentValue, HomeLayout, LinkValue,
	alloc::vec,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use serde_json::{Value, json};

fn titles(layout: &HomeLayout) -> Vec<&str> {
	layout
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect()
}

fn comic(slug: &str, chapters: &Value) -> Value {
	json!({
		"slug": slug, "title": slug, "cover": "https://example.com/a.webp", "type": "Manhwa",
		"status": "Ongoing", "blurb": "A story", "chapterLabel": "Side Story 1", "chapterCount": 107, "rating": 9.75,
		"genres": ["Adult", "Drama"], "tags": ["Slow Burn"], "chapters": chapters,
	})
}

fn chapter(number: f32, title: &str, premium: bool) -> Value {
	json!({
		"slug": format!("x-chapter-{number}"), "number": number, "title": title,
		"isPremium": premium, "publishedAt": "2026-12-27T10:11:20.000Z",
	})
}

// Packs a value the way the site's page data does
fn flatten(value: &Value, table: &mut Vec<Value>) -> usize {
	let index = table.len();
	table.push(Value::Null);
	table[index] = match value {
		Value::Object(fields) => Value::Object(
			fields
				.iter()
				.map(|(name, value)| (name.clone(), json!(flatten(value, table))))
				.collect(),
		),
		Value::Array(items) => Value::Array(
			items
				.iter()
				.map(|item| json!(flatten(item, table)))
				.collect(),
		),
		value => value.clone(),
	};
	index
}

fn search(filters: Vec<FilterValue>, page: i32) -> MangaPageResult {
	SpringToons::new()
		.get_search_manga_list(None, page, filters)
		.unwrap()
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn multi(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let list = |values: &[&str]| values.iter().map(|value| (*value).into()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: list(included),
		excluded: list(excluded),
	}
}

fn total(query: &str) -> i32 {
	fetch::<ComicList>(&format!("comics?limit=1&{query}"))
		.unwrap()
		.total
}

fn count(filters: &[FilterValue]) -> i32 {
	let mut page = 1;
	let mut count = 0;
	loop {
		let result = search(filters.to_vec(), page);
		count += result.entries.len() as i32;
		if !result.has_next_page {
			return count;
		}
		page += 1;
	}
}

#[aidoku_test]
fn review_home_keeps_the_requested_order() {
	let updates = json!([
		comic(
			"a",
			&json!([
				chapter(4.0, "Chapter 4", true),
				chapter(3.0, "Chapter 3", false)
			])
		),
		comic("b", &json!([chapter(9.0, "Chapter 9", true)])),
	]);
	let row = json!([comic("a", &json!([]))]);
	let mut table = Vec::new();
	flatten(
		&json!({
			"featured": row, "projectPopular": row, "recentlyUpdated": updates,
			"projectCompleted": row, "recentlyAdded": row,
		}),
		&mut table,
	);
	let trending = || vec![serde_json::from_value(comic("t", &json!([]))).unwrap()];
	let layout = home::layout(&table, trending(), true);
	assert_eq!(
		titles(&layout),
		[
			"Featured",
			"Popular",
			"Trending Weekly",
			"Recently Updated",
			"Completed",
			"Recently Added"
		]
	);
	let HomeComponentValue::BigScroller { entries, .. } = &layout.components[0].value else {
		panic!("Featured is not a big scroller");
	};
	assert_eq!(
		entries[0].tags.as_deref().unwrap(),
		[
			"★ 9.75",
			"Manhwa",
			"Side Story 1",
			"107 Chapters",
			"Adult",
			"Drama"
		]
	);
	assert_eq!(entries[0].status, MangaStatus::Ongoing);
	assert_eq!(entries[0].content_rating, ContentRating::NSFW);
	assert_eq!(entries[0].description.as_deref(), Some("A story"));
	let HomeComponentValue::Scroller { entries, listing } = &layout.components[2].value else {
		panic!("Trending Weekly is not a scroller");
	};
	let Some(LinkValue::Manga(manga)) = &entries[0].value else {
		panic!("not a series link");
	};
	assert_eq!(manga.key, "t");
	assert_eq!(listing.as_ref().unwrap().id, "trending");

	let updated = |layout: &HomeLayout| -> Vec<Option<f32>> {
		let HomeComponentValue::MangaChapterList { entries, .. } = &layout.components[3].value
		else {
			panic!("Recently Updated is not a chapter list");
		};
		entries
			.iter()
			.map(|entry| entry.chapter.chapter_number)
			.collect()
	};
	assert_eq!(updated(&layout), [Some(3.0)]);
	assert_eq!(
		updated(&home::layout(&table, trending(), false)),
		[Some(4.0), Some(9.0)]
	);
}

#[aidoku_test]
fn review_chapter_titles_and_extras() {
	for (title, number, expected) in [
		("Chapter 46", 46.0, None),
		("Chapter 42.5", 42.5, None),
		("Chapter 12 [END]", 12.0, Some("[END]")),
		("The Dog's Mask Chapter 46", 46.0, None),
		("Chapter 12", 1.0, Some("Chapter 12")),
		("Prologue", 0.0, Some("Prologue")),
	] {
		assert_eq!(chapter_title(title, number), expected);
	}
	let extra: Chapter =
		serde_json::from_value::<models::ChapterItem>(chapter(1003.0, "Side Story 3 [END]", false))
			.unwrap()
			.into();
	assert_eq!(extra.chapter_number, None);
	assert_eq!(extra.title.as_deref(), Some("Side Story 3 [END]"));
}

#[aidoku_test]
fn filters_match_the_sites_own_counts() {
	assert_eq!(
		count(&[multi("genre", &["Omegaverse"], &["Comedy"])]),
		total("genre=Omegaverse&excludeGenre=Comedy")
	);
	assert_eq!(
		count(&[
			multi("genre", &["Horror", "Crime"], &[]),
			select("genreMatch", "any")
		]),
		total("genre=Horror,Crime&genreMatch=any")
	);
	assert_eq!(
		count(&[multi("tag", &["Age Gap"], &[])]),
		total("tag=Age%20Gap")
	);
	assert_eq!(
		count(&[
			multi("tag", &[], &["Age Gap"]),
			multi("status", &["Hiatus"], &[])
		]),
		total("excludeTag=Age%20Gap&status=hiatus")
	);
	assert_eq!(
		count(&[multi("type", &["Manga"], &[])]),
		total("type=manga")
	);
	assert_eq!(
		count(&[multi("type", &["Novel"], &[])]),
		total("type=novel")
	);
	assert_eq!(
		count(&[select("collection", "trending"), select("period", "week")]),
		total("collection=trending&period=week")
	);
	let range = |id: &str, from, to| FilterValue::Range {
		id: id.into(),
		from,
		to,
	};
	assert_eq!(
		count(&[range("chapter", Some(50.0), Some(100.0))]),
		total("minChapter=50&maxChapter=100")
	);
	assert_eq!(
		count(&[
			range("startYear", Some(2026.0), None),
			range("endYear", None, Some(2026.0))
		]),
		total("startYearMin=2026&endYearMax=2026")
	);
	for (index, sort) in SORTS.iter().enumerate() {
		let filter = FilterValue::Sort {
			id: "sort".into(),
			index: index as i32,
			ascending: false,
		};
		let expected: ComicList = fetch(&format!("comics?limit=1&sort={sort}")).unwrap();
		let expected: Manga = expected.items.into_iter().next().unwrap().into();
		assert_eq!(search(vec![filter], 1).entries[0].key, expected.key);
	}
}

#[aidoku_test]
fn listings_and_home_load() {
	let source = SpringToons::new();
	for id in ["popular", "trending", "updated", "completed", "added"] {
		let listing = Listing {
			id: id.into(),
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
	assert_eq!(source.get_home().unwrap().components.len(), 6);
}

#[aidoku_test]
fn details_chapters_pages_and_links() {
	let source = SpringToons::new();
	let key = search(vec![select("collection", "premium")], 1).entries[0]
		.key
		.clone();
	let open = |hide| {
		defaults_set("hideLocked", DefaultValue::Bool(hide));
		let manga = Manga {
			key: key.clone(),
			..Default::default()
		};
		source.get_manga_update(manga, true, true).unwrap()
	};
	let manga = open(false);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_ne!(manga.status, MangaStatus::Unknown);
	let all = manga.chapters.unwrap();
	let free = open(true).chapters.unwrap();
	assert!(free.len() < all.len());
	assert!(free.iter().all(|chapter| !chapter.locked));

	let chapter = free.last().unwrap().clone();
	let pages = source
		.get_page_list(Manga::default(), chapter.clone())
		.unwrap();
	assert!(pages.len() > 1);
	let locked = all.into_iter().find(|chapter| chapter.locked).unwrap();
	let error = source.get_page_list(Manga::default(), locked).unwrap_err();
	assert!(format!("{error:?}").contains("locked"));

	assert_eq!(
		source.handle_deep_link(chapter.url.unwrap()).unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key.clone(),
			key: chapter.key
		})
	);
	assert_eq!(
		source.handle_deep_link(manga.url.unwrap()).unwrap(),
		Some(DeepLinkResult::Manga { key })
	);
	let missing = Manga {
		key: "no-such-series".into(),
		..Default::default()
	};
	let error = source.get_manga_update(missing, true, false).unwrap_err();
	assert!(format!("{error:?}").contains("no longer"));
}
