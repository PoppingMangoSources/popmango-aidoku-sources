use crate::{
	BASE_URL, DanmeiNovel,
	names::{chapter_name, title_case},
};
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ListingProvider, Manga, PageContent, Source,
	alloc::{String, Vec, format, vec},
};
use aidoku_test::aidoku_test;
use madara::Madara;

fn source() -> Madara<DanmeiNovel> {
	Madara::new()
}

fn keys(filters: Vec<FilterValue>) -> Vec<String> {
	source()
		.get_search_manga_list(None, 1, filters)
		.unwrap()
		.entries
		.into_iter()
		.map(|novel| novel.key)
		.collect()
}

#[aidoku_test]
fn live_home() {
	let components = source().get_home().unwrap().components;
	let titles: Vec<&str> = components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect();
	assert_eq!(titles, ["Must Read", "Latest Manga Updates", "Top Daily"]);
	let latest = components
		.iter()
		.find_map(|component| match &component.value {
			HomeComponentValue::MangaChapterList {
				entries, listing, ..
			} => Some((entries, listing)),
			_ => None,
		});
	let (entries, listing) = latest.unwrap();
	assert!(entries.len() > 5);
	assert!(entries.iter().all(|e| {
		e.manga.cover.is_some() && !e.chapter.title.as_deref().unwrap_or("").contains("Chap")
	}));
	let listed = source()
		.get_manga_list(listing.clone().unwrap(), 1)
		.unwrap();
	assert!(!listed.entries.is_empty());
}

#[aidoku_test]
fn live_search_and_filters() {
	let found = source()
		.get_search_manga_list(Some("love".into()), 1, Vec::new())
		.unwrap();
	assert!(!found.entries.is_empty());
	let all = keys(Vec::new());
	let second = source().get_search_manga_list(None, 2, Vec::new()).unwrap();
	assert_ne!(all[0], second.entries[0].key);
	let genre = keys(vec![FilterValue::MultiSelect {
		id: "genre[]".into(),
		included: vec!["comedy".into()],
		excluded: Vec::new(),
	}]);
	assert!(!genre.is_empty());
	assert_ne!(genre, all);
	let title_order = keys(vec![FilterValue::Sort {
		id: "m_orderby".into(),
		index: 2,
		ascending: false,
	}]);
	assert_ne!(title_order, all);
}

#[aidoku_test]
fn live_novel_and_chapter() {
	let manga = source()
		.get_manga_update(
			Manga {
				key: "/manga/quickly-wear-the-face-of-the-devil/".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert!(!manga.title.contains("(Novel)"));
	assert!(manga.description.is_some() && manga.tags.is_some());
	let chapters = manga.chapters.clone().unwrap();
	assert!(chapters.len() > 100);
	assert_eq!(chapters[0].title, None);
	let pages = source()
		.get_page_list(
			manga,
			Chapter {
				key: chapters[0].key.clone(),
				..Default::default()
			},
		)
		.unwrap();
	assert!(
		matches!(&pages[..], [page] if matches!(&page.content, PageContent::Text(text) if text.len() > 1000))
	);
}

#[aidoku_test]
fn live_links() {
	let link = |path: &str| {
		source()
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert!(matches!(
		link("/manga/quickly-wear-the-face-of-the-devil/"),
		Some(DeepLinkResult::Manga { key }) if key == "/manga/quickly-wear-the-face-of-the-devil/"
	));
	assert!(matches!(
		link("/manga/quickly-wear-the-face-of-the-devil/chap-187/"),
		Some(DeepLinkResult::Chapter { manga_key, .. }) if manga_key == "/manga/quickly-wear-the-face-of-the-devil/"
	));
}

#[aidoku_test]
fn review_home_and_chapter_titles() {
	assert_eq!(title_case("LATEST MANGA UPDATES"), "Latest Manga Updates");
	for (text, volume, number, title) in [
		("Chap 187", None, Some(187.0), None),
		("Chap 73 END", None, Some(73.0), Some("END")),
		("Vol.3 Chapter 9", Some(3.0), Some(9.0), None),
		(
			"Vol.3 Chapter 8 Part 3",
			Some(3.0),
			Some(8.0),
			Some("Part 3"),
		),
		(
			"Vol.3 Extra 2 Part 1",
			Some(3.0),
			None,
			Some("Extra 2 Part 1"),
		),
		("Chap Extra", None, None, Some("Chap Extra")),
	] {
		let mut chapter = Chapter::default();
		chapter_name(&mut chapter, text);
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
