use super::*;
use aidoku_test::aidoku_test;

// A series and a chapter of it that the site is unlikely to remove.
const MANGA: &str = "example-series";
const CHAPTER: &str = "1";

fn manga() -> Manga {
	Manga {
		key: MANGA.into(),
		..Default::default()
	}
}

#[aidoku_test]
fn browse_pages_and_sorts() {
	let source = StarterSource::new();
	let first = source.get_search_manga_list(None, 1, Vec::new()).unwrap();
	assert!(first.has_next_page);
	assert!(first.entries.iter().all(|manga| !manga.title.is_empty()));
	let second = source.get_search_manga_list(None, 2, Vec::new()).unwrap();
	assert_ne!(first.entries[0].key, second.entries[0].key);
	for sort in SORTS {
		let page = search_page(search_request(None, sort, 1).unwrap().send().unwrap()).unwrap();
		assert!(!page.entries.is_empty(), "{sort}");
	}
}

#[aidoku_test]
fn details_chapters_and_pages() {
	let source = StarterSource::new();
	let details = source.get_manga_update(manga(), true, false).unwrap();
	assert!(!details.title.is_empty() && details.chapters.is_none());
	let chapters = source.get_manga_update(manga(), false, true).unwrap();
	assert!(
		chapters
			.chapters
			.unwrap()
			.iter()
			.any(|chapter| chapter.key == CHAPTER)
	);
	let chapter = Chapter {
		key: CHAPTER.into(),
		..Default::default()
	};
	assert!(!source.get_page_list(manga(), chapter).unwrap().is_empty());
}

#[aidoku_test]
fn review_links() {
	let link = |path: &str| {
		StarterSource
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert_eq!(
		link("/series/example-series?ref=home"),
		Some(DeepLinkResult::Manga { key: MANGA.into() })
	);
	assert_eq!(
		link("/series/example-series/1/"),
		Some(DeepLinkResult::Chapter {
			manga_key: MANGA.into(),
			key: CHAPTER.into()
		})
	);
	assert_eq!(link("/about"), None);
}
