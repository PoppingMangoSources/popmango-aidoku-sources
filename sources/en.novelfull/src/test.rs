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
	NovelFull
		.get_search_manga_list(&NovelFull.params(), query.map(Into::into), page, filters)
		.unwrap()
}

fn novel(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

#[aidoku_test]
fn live_home() {
	let home = NovelFull.get_home(&NovelFull.params()).unwrap();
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
	let HomeComponentValue::Scroller { entries, .. } = &home.components[0].value else {
		panic!("the top row is not a scroller")
	};
	assert!(entries.len() > 4);
	let HomeComponentValue::MangaChapterList {
		entries, listing, ..
	} = &home.components[1].value
	else {
		panic!("latest release is not a chapter list")
	};
	assert!(!entries.is_empty());
	assert_eq!(listing.as_ref().unwrap().id, "latest-release-novel");
	for (component, id) in home.components[2..]
		.iter()
		.zip(["latest-release-novel", "completed-novel"])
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
fn live_search() {
	assert!(keys(&search(Some("invincible"), 1, vec![])).contains(&"invincible".into()));
	assert!(search(Some("zzzzqqqxxnovel"), 1, vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_genre() {
	let genre = |value: &str| {
		keys(&search(
			None,
			1,
			vec![FilterValue::Select {
				id: "genre".into(),
				value: value.into(),
			}],
		))
	};
	let horror = genre("Horror");
	assert!(!horror.is_empty());
	assert_ne!(horror, keys(&search(None, 1, vec![])));
	assert!(!genre("Martial+Arts").is_empty());
}

#[aidoku_test]
fn live_listing() {
	let page = NovelFull
		.get_manga_list(
			&NovelFull.params(),
			Listing {
				id: "completed-novel".into(),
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
	let manga = NovelFull
		.get_manga_update(&NovelFull.params(), novel("invincible"), true, false)
		.unwrap();
	assert_eq!(manga.title, "Invincible");
	assert_eq!(manga.authors.unwrap(), ["Shen Jian", "神见"]);
	assert!(manga.tags.unwrap().contains(&"Xianxia".into()));
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert!(
		manga
			.description
			.unwrap()
			.starts_with("The strong are lonesome")
	);
	assert!(
		manga
			.cover
			.unwrap()
			.starts_with("https://novelfull.net/uploads/")
	);
	assert!(manga.chapters.is_none());
}

#[aidoku_test]
fn live_chapters_only() {
	let chapters = NovelFull
		.get_manga_update(&NovelFull.params(), novel("invincible"), false, true)
		.unwrap()
		.chapters
		.unwrap();
	assert!(chapters.len() >= 3753);
	let first = chapters.last().unwrap();
	assert_eq!(first.key, "chapter-01-snow-wind-continent");
	assert_eq!(first.title.as_deref(), Some("Snow Wind Continent"));
	assert!(chapters[0].chapter_number > chapters[1].chapter_number);
}

#[aidoku_test]
fn live_pages() {
	let pages = NovelFull
		.get_page_list(
			&NovelFull.params(),
			novel("invincible"),
			aidoku::Chapter {
				key: "chapter-01-snow-wind-continent".into(),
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
		NovelFull
			.handle_deep_link(&NovelFull.params(), url.into())
			.unwrap()
	};
	assert_eq!(
		link("https://novelfull.net/invincible.html"),
		Some(DeepLinkResult::Manga {
			key: "invincible".into()
		})
	);
	assert_eq!(
		link("https://novelfull.net/invincible/chapter-01-snow-wind-continent.html"),
		Some(DeepLinkResult::Chapter {
			manga_key: "invincible".into(),
			key: "chapter-01-snow-wind-continent".into()
		})
	);
	assert_eq!(link("https://novelfull.net/hot-novel"), None);
}

#[aidoku_test]
fn live_unknown_novel() {
	assert!(
		NovelFull
			.get_manga_update(
				&NovelFull.params(),
				novel("zzzz-no-such-novel"),
				true,
				false
			)
			.is_err()
	);
}
