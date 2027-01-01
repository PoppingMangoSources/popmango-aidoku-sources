use super::*;
use crate::{
	helpers::{chapter_title, content_rating, title_case},
	models::SeriesPage,
};
use aidoku::{ContentRating, MangaStatus, Viewer};
use aidoku::{
	Home, HomeComponentValue, HomeLayout, LinkValue,
	alloc::vec,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;

const ALL_LEVELS: [&str; 4] = settings::CONTENT_LEVELS;

fn set(levels: &[&str], hide_locked: bool) {
	defaults_set(
		"contentLevels",
		DefaultValue::StringArray(levels.iter().map(|level| (*level).into()).collect()),
	);
	defaults_set("hideLocked", DefaultValue::Bool(hide_locked));
}

fn titles(layout: &HomeLayout) -> Vec<&str> {
	layout
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect()
}

fn series(slug: &str, price: i32) -> Series {
	serde_json::from_str(&format!(
		r#"{{"slug":"{slug}","title":"Title {slug}","cover_url":"/storage/{slug}.jpg","description":"Someone&039;s story","author":"A , B","artist":null,"type":"manga","status":"ongoing","genres":["YAOI","Yaoi","sci-fi"],"tropes":["Slow burn"],"age_rating":null,"rating":4.5,"free_chapters_count":3,"latest_chapter":{{"id":"id-{slug}","number":12.5,"title":"Chapter 12.5","price":{price},"created_at":"2026-12-27T04:16:56.000000Z"}}}}"#
	))
	.unwrap()
}

fn search(filters: Vec<FilterValue>, page: i32) -> MangaPageResult {
	ParadiseScans::new()
		.get_search_manga_list(None, page, filters)
		.unwrap()
}

fn levels(ids: &[&str]) -> FilterValue {
	FilterValue::MultiSelect {
		id: "age_ratings".into(),
		included: ids.iter().map(|id| (*id).into()).collect(),
		excluded: vec![],
	}
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

#[aidoku_test]
fn review_home_keeps_the_requested_order() {
	let layout = home::layout([
		vec![series("a", 0), series("b", 0)],
		vec![series("a", 0), series("c", 0)],
		vec![series("d", 100)],
		vec![series("e", 0)],
		vec![series("f", 0)],
	]);
	assert_eq!(
		titles(&layout),
		[
			"Featured Now",
			"Featured Stories",
			"New Series",
			"Latest Updates",
			"Free to Start",
			"Binge from Start to Finish"
		]
	);
	let HomeComponentValue::BigScroller { entries, .. } = &layout.components[0].value else {
		panic!("Featured Now is not a big scroller");
	};
	let keys: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
	assert_eq!(keys, ["a", "b", "c", "d"]);
	assert_eq!(
		entries[0].tags.as_deref().unwrap(),
		[
			"★ 4.5",
			"Chapter 12.5",
			"3 Free Chapters",
			"Slow Burn",
			"Yaoi",
			"Sci-Fi"
		]
	);
	assert_eq!(entries[0].description.as_deref(), Some("Someone's story"));
	assert_eq!(entries[0].authors.as_deref().unwrap(), ["A", "B"]);

	let HomeComponentValue::MangaList {
		ranking,
		page_size,
		entries,
		..
	} = &layout.components[1].value
	else {
		panic!("Featured Stories is not a list");
	};
	assert!(*ranking);
	assert_eq!(*page_size, Some(3));
	assert_eq!(entries[0].subtitle, None);
	let Some(LinkValue::Manga(manga)) = &entries[0].value else {
		panic!("not a series link");
	};
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://paradisescans.com/storage/a.jpg")
	);

	let HomeComponentValue::MangaChapterList { entries, .. } = &layout.components[3].value else {
		panic!("Latest Updates is not a chapter list");
	};
	assert_eq!(entries[0].chapter.chapter_number, Some(12.5));
	assert_eq!(entries[0].chapter.title, None);
	assert!(entries[0].chapter.locked);
}

#[aidoku_test]
fn review_chapter_titles_drop_the_number() {
	for (title, number, expected) in [
		("Chapter 5", 5.0, None),
		("Ep 98", 98.0, None),
		("(5)", 5.0, None),
		("5", 5.0, None),
		("5 - The Lake", 5.0, Some("The Lake")),
		("Chapter 5: The Lake", 5.0, Some("The Lake")),
		("Season 1 Finale", 40.0, Some("Season 1 Finale")),
		("3 Wishes", 3.0, Some("3 Wishes")),
		("Prologue (Official)", 0.0, Some("Prologue (Official)")),
	] {
		assert_eq!(chapter_title(title, number).as_deref(), expected);
	}
	assert_eq!(title_case("school LIFE"), "School Life");
	assert_eq!(content_rating(None, &["Smut".into()]), ContentRating::NSFW);
	assert_eq!(content_rating(Some("teen"), &[]), ContentRating::Safe);
}

#[aidoku_test]
fn cleared_content_levels_show_nothing_and_the_filter_overrides_them() {
	set(&[], true);
	assert!(search(vec![], 1).entries.is_empty());
	assert!(
		ParadiseScans::new()
			.get_home()
			.unwrap()
			.components
			.is_empty()
	);
	assert!(!search(vec![levels(&["unrated"])], 1).entries.is_empty());
	set(&["unrated"], true);
	let hidden = search(vec![], 1);
	let explicit = search(vec![levels(&["explicit"])], 1);
	assert!(!explicit.entries.is_empty());
	assert!(
		explicit
			.entries
			.iter()
			.all(|entry| !hidden.entries.iter().any(|shown| shown.key == entry.key))
	);
	set(&ALL_LEVELS, true);
}

#[aidoku_test]
fn every_sort_and_filter_reaches_the_site() {
	set(&ALL_LEVELS, true);
	let first = search(vec![], 1);
	assert!(first.has_next_page);
	let second = search(vec![], 2);
	assert_ne!(first.entries[0].key, second.entries[0].key);
	let mut firsts = vec![];
	for index in 0..SORTS.len() as i32 {
		let sort = FilterValue::Sort {
			id: "sort".into(),
			index,
			ascending: false,
		};
		firsts.push(search(vec![sort], 1).entries.remove(0).key);
	}
	firsts.sort_unstable();
	firsts.dedup();
	assert!(firsts.len() >= 4);
	// The site has a single novel
	assert_eq!(search(vec![select("type", "novel")], 1).entries.len(), 1);
	let query = |path: &str| fetch::<SeriesPage>(path).unwrap().data;
	let completed = search(vec![select("status", "completed")], 1).entries;
	let expected = query("series?status=completed&sort=latest_chapter&dir=desc&per_page=24");
	assert_eq!(completed[0].key, expected[0].slug);
	let genres = FilterValue::MultiSelect {
		id: "genres".into(),
		included: vec!["Yaoi".into(), "Omegaverse".into()],
		excluded: vec![],
	};
	let any = search(vec![genres.clone()], 1);
	let matching = FilterValue::Check {
		id: "genre_match".into(),
		value: 1,
	};
	let all = search(vec![genres, matching], 1);
	assert_ne!(
		any.entries
			.iter()
			.map(|entry| &entry.key)
			.collect::<Vec<_>>(),
		all.entries
			.iter()
			.map(|entry| &entry.key)
			.collect::<Vec<_>>()
	);
}

#[aidoku_test]
fn chapters_hide_locked_ones_until_switched_off() {
	let source = ParadiseScans::new();
	let key = fetch::<SeriesPage>("series?type=manga&access=free&sort=latest_chapter&per_page=1")
		.unwrap()
		.data
		.remove(0)
		.slug;
	let update = |details| {
		source
			.get_manga_update(
				Manga {
					key: key.clone(),
					..Default::default()
				},
				details,
				true,
			)
			.unwrap()
	};
	set(&ALL_LEVELS, false);
	let all = update(true);
	assert_eq!(all.viewer, Viewer::Webtoon);
	assert_ne!(all.status, MangaStatus::Unknown);
	let chapters = all.chapters.unwrap();
	assert!(chapters[0].chapter_number >= chapters.last().unwrap().chapter_number);
	set(&ALL_LEVELS, true);
	let update = update(false);
	assert!(update.title.is_empty());
	let free = update.chapters.unwrap();
	assert!(free.iter().all(|chapter| !chapter.locked));
	assert_eq!(
		free.len(),
		chapters.iter().filter(|chapter| !chapter.locked).count()
	);

	let pages = source
		.get_page_list(Manga::default(), free.last().unwrap().clone())
		.unwrap();
	assert!(pages.len() > 1);
	let PageContent::Url(url, _) = &pages[0].content else {
		panic!("not an image");
	};
	assert!(url.starts_with("https://"));
	if let Some(locked) = chapters.into_iter().find(|chapter| chapter.locked) {
		let error = source.get_page_list(Manga::default(), locked).unwrap_err();
		assert!(format!("{error:?}").contains("locked"));
	}

	let url = free.last().unwrap().url.clone().unwrap();
	assert_eq!(
		source.handle_deep_link(url).unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key.clone(),
			key: free.last().unwrap().key.clone()
		})
	);
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/series/{key}/"))
			.unwrap(),
		Some(DeepLinkResult::Manga { key })
	);
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/browse"))
			.unwrap(),
		None
	);
}

#[aidoku_test]
fn novels_open_as_text_and_missing_series_fail() {
	set(&ALL_LEVELS, true);
	let source = ParadiseScans::new();
	let novel = search(vec![select("type", "novel")], 1).entries.remove(0);
	let novel = source.get_manga_update(novel, true, true).unwrap();
	assert_eq!(novel.viewer, Viewer::Unknown);
	let chapter = novel.chapters.unwrap().pop().unwrap();
	let pages = source.get_page_list(Manga::default(), chapter).unwrap();
	let PageContent::Text(text) = &pages[0].content else {
		panic!("not text");
	};
	assert!(text.len() > 500);
	let missing = Manga {
		key: "no-such-series".into(),
		..Default::default()
	};
	let error = source.get_manga_update(missing, true, false).unwrap_err();
	assert!(format!("{error:?}").contains("no longer"));
}

#[aidoku_test]
fn live_home_has_every_section() {
	set(&ALL_LEVELS, true);
	assert_eq!(ParadiseScans::new().get_home().unwrap().components.len(), 6);
}
