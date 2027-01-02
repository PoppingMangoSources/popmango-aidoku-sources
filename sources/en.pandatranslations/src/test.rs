use crate::PandaTranslations;
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Listing,
	ListingProvider, Manga, PageContent, Source,
	alloc::{String, Vec, vec},
};
use aidoku_test::aidoku_test;
use lightnovel::LightNovel;

const NOVEL: &str = "a-little-monster-with-a-wife-is-amazing";
const CHAPTER: &str = "a-little-monster-with-a-wife-is-amazing-ch84";

fn source() -> LightNovel<PandaTranslations> {
	LightNovel::new()
}

fn keys(
	source: &LightNovel<PandaTranslations>,
	page: i32,
	filters: Vec<FilterValue>,
) -> Vec<String> {
	source
		.get_search_manga_list(None, page, filters)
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
	assert_eq!(
		titles,
		[
			"Editor's Choice",
			"Trending This Week",
			"Popular Today",
			"Latest Release",
			"Recommendation",
			"Trending",
			"New Series"
		]
	);
	for component in &components {
		match &component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert!(
					entries
						.iter()
						.all(|e| e.description.is_some() && e.cover.is_some())
				);
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert!(entries.len() > 2);
				assert!(entries.iter().any(|e| e.chapter.chapter_number.is_some()));
			}
			_ => {}
		}
	}
}

#[aidoku_test]
fn live_search_and_filters() {
	let source = source();
	let found = source
		.get_search_manga_list(Some("love".into()), 1, Vec::new())
		.unwrap();
	assert!(!found.entries.is_empty());
	assert!(found.entries.iter().all(|novel| novel.cover.is_some()));
	let sort = |index| FilterValue::Sort {
		id: "order".into(),
		index,
		ascending: false,
	};
	let (az, za) = (
		keys(&source, 1, vec![sort(1)]),
		keys(&source, 1, vec![sort(2)]),
	);
	assert_ne!(az, za);
	let genre = keys(
		&source,
		1,
		vec![FilterValue::MultiSelect {
			id: "genre[]".into(),
			included: vec!["interstellar".into()],
			excluded: Vec::new(),
		}],
	);
	assert!(!genre.is_empty());
	assert_ne!(genre, keys(&source, 1, Vec::new()));
}

#[aidoku_test]
fn live_latest_listing() {
	let listing = || Listing {
		id: "update".into(),
		..Default::default()
	};
	let first = source().get_manga_list(listing(), 1).unwrap();
	assert!(!first.entries.is_empty());
	if first.has_next_page {
		let second = source().get_manga_list(listing(), 2).unwrap();
		assert_ne!(first.entries[0].key, second.entries[0].key);
	}
}

#[aidoku_test]
fn live_novel_and_chapter() {
	let source = source();
	let manga = source
		.get_manga_update(
			Manga {
				key: NOVEL.into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert!(manga.description.is_some() && manga.tags.is_some() && manga.authors.is_some());
	let chapters = manga.chapters.as_ref().unwrap();
	assert!(chapters[0].chapter_number > chapters[chapters.len() - 1].chapter_number);
	assert!(chapters.iter().any(|chapter| chapter.key == CHAPTER));
	let pages = source
		.get_page_list(
			manga.clone(),
			Chapter {
				key: CHAPTER.into(),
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
	let source = source();
	let link = |url: String| source.handle_deep_link(url).unwrap();
	let Some(DeepLinkResult::Manga { key }) = link(aidoku::alloc::format!(
		"https://panda-translations.com/series/{NOVEL}/"
	)) else {
		panic!("not a novel");
	};
	assert_eq!(key, NOVEL);
	let Some(DeepLinkResult::Chapter { manga_key, key }) = link(aidoku::alloc::format!(
		"https://panda-translations.com/{CHAPTER}/"
	)) else {
		panic!("not a chapter");
	};
	assert_eq!((manga_key.as_str(), key.as_str()), (NOVEL, CHAPTER));
}

#[aidoku_test]
fn live_unknown_novel() {
	assert!(
		source()
			.get_manga_update(
				Manga {
					key: "no-such-novel-here".into(),
					..Default::default()
				},
				true,
				false
			)
			.is_err()
	);
}
