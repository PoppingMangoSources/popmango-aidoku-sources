use super::*;
use aidoku::{
	ContentRating, DeepLinkResult, FilterValue, HomeComponentValue, Listing, Manga, MangaStatus,
	PageContent,
	alloc::{String, Vec, vec},
};
use aidoku_test::aidoku_test;

fn keys(page: &aidoku::MangaPageResult) -> Vec<String> {
	page.entries.iter().map(|m| m.key.clone()).collect()
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> aidoku::MangaPageResult {
	FreeWebNovel
		.get_search_manga_list(&FreeWebNovel.params(), query.map(Into::into), page, filters)
		.unwrap()
}

fn novel(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

const NOVEL: &str = "swordmasters-youngest-son-novel";

#[aidoku_test]
fn live_home() {
	let home = FreeWebNovel.get_home(&FreeWebNovel.params()).unwrap();
	let rows: Vec<_> = home.components.iter().map(|c| c.title.as_deref()).collect();
	assert_eq!(
		rows,
		[
			None,
			Some("Latest Release Novels"),
			Some("Latest Novels"),
			Some("Completed Novels")
		]
	);
	let HomeComponentValue::MangaChapterList {
		entries, listing, ..
	} = &home.components[1].value
	else {
		panic!("latest release is not a chapter list")
	};
	assert!(!entries.is_empty());
	assert_eq!(listing.as_ref().unwrap().id, "sort/latest-release");
	for (component, id) in home.components[2..]
		.iter()
		.zip(["sort/latest-novel", "sort/completed-novel"])
	{
		let HomeComponentValue::Scroller { entries, listing } = &component.value else {
			panic!("{:?} is not a scroller", component.title)
		};
		assert!(!entries.is_empty());
		assert_eq!(listing.as_ref().unwrap().id, id);
	}
}

#[aidoku_test]
fn live_browse_pages() {
	let first = search(None, 1, vec![]);
	let second = search(None, 2, vec![]);
	assert!(first.has_next_page);
	assert!(first.entries.iter().all(|m| m.cover.is_some()));
	assert!(keys(&first).iter().all(|key| !keys(&second).contains(key)));
}

#[aidoku_test]
fn live_sorts() {
	let pages: Vec<_> = (0..6)
		.map(|index| {
			keys(&search(
				None,
				1,
				vec![FilterValue::Sort {
					id: "sort".into(),
					index,
					ascending: false,
				}],
			))
		})
		.collect();
	for i in 0..pages.len() {
		assert!(!pages[i].is_empty());
		for j in i + 1..pages.len() {
			assert_ne!(pages[i], pages[j], "sorts {i} and {j}");
		}
	}
}

#[aidoku_test]
fn live_search() {
	assert_eq!(
		search(Some("shadow slave"), 1, vec![]).entries[0].key,
		"shadow-slave"
	);
	assert!(search(Some("zzzzqqqxxnovel"), 1, vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_filters() {
	let all = keys(&search(None, 1, vec![]));
	let select = |id: &str, value: &str| {
		keys(&search(
			None,
			1,
			vec![FilterValue::Select {
				id: id.into(),
				value: value.into(),
			}],
		))
	};
	let genre = keys(&search(
		None,
		1,
		vec![FilterValue::MultiSelect {
			id: "genre[]".into(),
			included: vec!["Horror".into()],
			excluded: vec![],
		}],
	));
	assert!(!genre.is_empty());
	assert_ne!(genre, all);
	assert_ne!(select("status", "completed"), all);
	assert_ne!(select("chapters", "under-50"), all);
	let korean = keys(&search(
		None,
		1,
		vec![FilterValue::MultiSelect {
			id: "language[]".into(),
			included: vec!["2".into()],
			excluded: vec![],
		}],
	));
	assert_ne!(korean, all);
}

#[aidoku_test]
fn live_listing() {
	let page = FreeWebNovel
		.get_manga_list(
			&FreeWebNovel.params(),
			Listing {
				id: "sort/completed-novel".into(),
				name: "Completed Novels".into(),
				..Default::default()
			},
			2,
		)
		.unwrap();
	assert!(!page.entries.is_empty());
	assert!(page.has_next_page);
}

#[aidoku_test]
fn live_details() {
	let manga = FreeWebNovel
		.get_manga_update(&FreeWebNovel.params(), novel(NOVEL), true, false)
		.unwrap();
	assert_eq!(manga.title, "Swordmaster's Youngest Son");
	assert_eq!(manga.authors.unwrap(), ["Emperor Penguin", "황제펭귄"]);
	assert!(manga.tags.unwrap().contains(&"Action".into()));
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.content_rating, ContentRating::Safe);
	assert!(manga.description.unwrap().starts_with("Jin Runcandel"));
	assert!(
		manga
			.cover
			.unwrap()
			.starts_with("https://freewebnovel.com/")
	);
	assert!(manga.chapters.is_none());
}

#[aidoku_test]
fn live_chapters_only() {
	let chapters = FreeWebNovel
		.get_manga_update(&FreeWebNovel.params(), novel(NOVEL), false, true)
		.unwrap()
		.chapters
		.unwrap();
	// Every page of 200 is walked.
	assert!(chapters.len() >= 809);
	assert_eq!(chapters.last().unwrap().key, "chapter-1");
	assert!(chapters[0].chapter_number > chapters[1].chapter_number);
}

#[aidoku_test]
fn live_pages() {
	let pages = FreeWebNovel
		.get_page_list(
			&FreeWebNovel.params(),
			novel(NOVEL),
			aidoku::Chapter {
				key: "chapter-1".into(),
				..Default::default()
			},
		)
		.unwrap();
	let PageContent::Text(text) = &pages[0].content else {
		panic!()
	};
	assert!(text.len() > 1000);
}

#[aidoku_test]
fn review_deep_links() {
	let link = |url: &str| {
		FreeWebNovel
			.handle_deep_link(&FreeWebNovel.params(), url.into())
			.unwrap()
	};
	assert_eq!(
		link("https://freewebnovel.com/novel/swordmasters-youngest-son-novel"),
		Some(DeepLinkResult::Manga { key: NOVEL.into() })
	);
	assert_eq!(
		link("https://freewebnovel.com/novel/swordmasters-youngest-son-novel/chapter-12"),
		Some(DeepLinkResult::Chapter {
			manga_key: NOVEL.into(),
			key: "chapter-12".into()
		})
	);
	assert_eq!(link("https://freewebnovel.com/sort/latest-novel"), None);
}

#[aidoku_test]
fn live_unknown_novel() {
	assert!(
		FreeWebNovel
			.get_manga_update(
				&FreeWebNovel.params(),
				novel("zzzz-no-such-novel"),
				true,
				false
			)
			.is_err()
	);
}
