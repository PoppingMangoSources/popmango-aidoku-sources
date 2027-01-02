use crate::{BASE_URL, ReadNovel, helpers::chapter_name};
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Listing,
	ListingProvider, Manga, MangaPageResult, MangaStatus, PageContent, Source,
	alloc::{String, Vec, format, vec},
};
use aidoku_test::aidoku_test;

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	ReadNovel
		.get_search_manga_list(query.map(Into::into), page, filters)
		.unwrap()
}

fn keys(result: &MangaPageResult) -> Vec<&str> {
	result
		.entries
		.iter()
		.map(|novel| novel.key.as_str())
		.collect()
}

fn pick(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let ids = |values: &[&str]| values.iter().map(|value| (*value).into()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: ids(included),
		excluded: ids(excluded),
	}
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn novel(key: &str, chapters: bool) -> Manga {
	ReadNovel
		.get_manga_update(
			Manga {
				key: key.into(),
				..Default::default()
			},
			true,
			chapters,
		)
		.unwrap()
}

#[aidoku_test]
fn live_home() {
	let components = ReadNovel.get_home().unwrap().components;
	let rows: Vec<(&str, usize)> = components
		.iter()
		.map(|component| {
			let count = match &component.value {
				HomeComponentValue::BigScroller { entries, .. } => {
					assert!(entries.iter().all(|novel| novel.description.is_some()
						&& novel.tags.is_some()
						&& novel.cover.is_some()));
					entries.len()
				}
				HomeComponentValue::MangaChapterList { entries, .. } => entries.len(),
				HomeComponentValue::MangaList { entries, .. }
				| HomeComponentValue::Scroller { entries, .. } => entries.len(),
				_ => 0,
			};
			(component.title.as_deref().unwrap(), count)
		})
		.collect();
	assert_eq!(
		rows,
		[
			("Featured", 5),
			("Latest Updates", 18),
			("Popular", 10),
			("New Novels", 12)
		]
	);
}

#[aidoku_test]
fn live_novel_and_every_chapter() {
	let shadow = novel("shadow-slave", true);
	assert_eq!(shadow.title, "Shadow Slave");
	assert_eq!(shadow.status, MangaStatus::Ongoing);
	assert!(
		shadow
			.tags
			.as_deref()
			.unwrap()
			.iter()
			.any(|tag| tag == "Fantasy")
	);
	let chapters = shadow.chapters.clone().unwrap();
	assert!(chapters.len() > 3280);
	assert!(
		chapters.windows(2).all(|pair| {
			pair[0].key.parse::<f32>().unwrap() > pair[1].key.parse::<f32>().unwrap()
		})
	);
	let first = chapters[chapters.len() - 1].clone();
	assert_eq!(first.title.as_deref(), Some("Nightmare Begins"));
	let pages = ReadNovel.get_page_list(shadow, first).unwrap();
	assert!(matches!(
		&pages[..],
		[page] if matches!(&page.content, PageContent::Text(text) if text.contains("looking young man"))
	));
}

#[aidoku_test]
fn live_short_novel() {
	let gulls = novel("flying-gulls-never-land", true);
	assert_eq!(gulls.authors, Some(vec!["Hui Nan Que".into()]));
	assert_eq!(gulls.status, MangaStatus::Completed);
	assert!(
		gulls
			.cover
			.unwrap()
			.starts_with("https://cdn.wuxiaworld.eu/covers/")
	);
	assert_eq!(gulls.chapters.unwrap().len(), 78);
}

#[aidoku_test]
fn live_search_and_paging() {
	let found = search(Some("shadow slave"), 1, Vec::new());
	assert_eq!(found.entries[0].key, "shadow-slave");
	assert!(found.has_next_page);
	assert_ne!(
		keys(&found),
		keys(&search(Some("shadow slave"), 2, Vec::new()))
	);
	let none = search(Some("zzqqxx"), 1, Vec::new());
	assert!(none.entries.is_empty() && !none.has_next_page);
}

#[aidoku_test]
fn live_filters() {
	let any = search(None, 1, Vec::new());
	assert!(any.has_next_page);
	let action = search(None, 1, vec![pick("genre", &["action"], &[])]);
	let without = search(None, 1, vec![pick("genre", &[], &["action"])]);
	assert!(!keys(&without).iter().any(|key| keys(&action).contains(key)));
	let both = vec![
		pick("genre", &["action"], &[]),
		pick("tag", &["level-system"], &["modern-day"]),
	];
	assert!(!search(None, 1, both).entries.is_empty());
	// The site has a few hundred Korean novels among its thousands
	assert_ne!(
		keys(&search(None, 1, vec![select("lang", "KR")])),
		keys(&any)
	);
	let completed = search(None, 1, vec![select("status", "COMPLETED")]);
	assert!(
		completed
			.entries
			.iter()
			.all(|novel| novel.status == MangaStatus::Completed)
	);
	let match_any = FilterValue::Check {
		id: "match".into(),
		value: 1,
	};
	let two = || pick("genre", &["yuri", "wuxia"], &[]);
	assert_ne!(
		keys(&search(None, 1, vec![two()])),
		keys(&search(None, 1, vec![two(), match_any]))
	);
}

#[aidoku_test]
fn live_sorts_and_listings() {
	let sort = |index| {
		vec![FilterValue::Sort {
			id: "sort".into(),
			index,
			ascending: false,
		}]
	};
	let first: Vec<String> = (0..9)
		.map(|index| keys(&search(None, 1, sort(index))).join(","))
		.collect();
	for (index, list) in first.iter().enumerate() {
		assert!(!first[..index].contains(list), "sort {index} repeats");
	}
	for id in ["latest", "popular", "new"] {
		let listing = Listing {
			id: id.into(),
			..Default::default()
		};
		assert!(ReadNovel.get_manga_list(listing, 2).unwrap().entries.len() == 24);
	}
}

#[aidoku_test]
fn live_unknown_novel() {
	let missing = Manga {
		key: "nope-nope".into(),
		..Default::default()
	};
	let error = ReadNovel
		.get_manga_update(missing, true, true)
		.err()
		.unwrap();
	assert!(format!("{error:?}").contains("no page at"));
}

#[aidoku_test]
fn review_chapter_names() {
	for (text, volume, number, title) in [
		(
			"Chapter 3290 Star of Ruin",
			None,
			Some(3290.0),
			Some("Star of Ruin"),
		),
		("CH 78", None, Some(78.0), None),
		("chapter 99", None, Some(99.0), None),
		("CH 1.2", None, Some(1.2), None),
		(
			"Volume 1 Chapter 2: Studying Youth",
			Some(1.0),
			Some(2.0),
			Some("Studying Youth"),
		),
		(
			"I Only Like You Chapter 4",
			None,
			Some(4.0),
			Some("I Only Like You"),
		),
		("OneShot (END)", None, None, Some("OneShot (END)")),
	] {
		let mut chapter = Chapter::default();
		chapter_name(&mut chapter, text.into());
		assert_eq!(
			(
				chapter.volume_number,
				chapter.chapter_number,
				chapter.title.as_deref()
			),
			(volume, number, title)
		);
	}
}

#[aidoku_test]
fn review_links() {
	let link = |path: &str| {
		ReadNovel
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert!(
		matches!(link("/novel/shadow-slave?page=2"), Some(DeepLinkResult::Manga { key }) if key == "shadow-slave")
	);
	assert!(matches!(
		link("/chapter/shadow-slave-12/"),
		Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == "shadow-slave" && key == "12"
	));
	assert!(link("/browse?genre=action").is_none());
}
