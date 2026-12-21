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
	NovelPing
		.get_search_manga_list(&NovelPing.params(), query.map(Into::into), page, filters)
		.unwrap()
}

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
	}
}

#[aidoku_test]
fn live_home() {
	let home = NovelPing.get_home(&NovelPing.params()).unwrap();
	let rows: Vec<_> = home
		.components
		.iter()
		.map(|c| c.title.as_deref().unwrap_or_default())
		.collect();
	assert_eq!(rows, ["Hot Novel", "Latest Release", "Novel Completed"]);
	for (component, id) in home
		.components
		.iter()
		.zip(["sort/hot", "sort/updates", "sort/complete"])
	{
		let HomeComponentValue::Scroller { entries, listing } = &component.value else {
			panic!("{:?} is not a scroller", component.title)
		};
		assert!(entries.len() > 4);
		assert_eq!(listing.as_ref().unwrap().id, id);
	}
}

#[aidoku_test]
fn live_browse_pages() {
	let first = search(None, 1, vec![]);
	let second = search(None, 2, vec![]);
	assert_eq!(first.entries.len(), 20);
	assert!(first.has_next_page);
	assert!(first.entries.iter().all(|m| m.cover.is_some()));
	assert!(keys(&first).iter().all(|key| !keys(&second).contains(key)));
}

#[aidoku_test]
fn live_sorts() {
	let pages: Vec<_> = (0..6)
		.map(|index| keys(&search(None, 1, vec![sort(index)])))
		.collect();
	for page in &pages {
		assert!(!page.is_empty());
	}
	// Each sort orders the list its own way.
	for i in 0..pages.len() {
		for j in i + 1..pages.len() {
			assert_ne!(pages[i], pages[j], "sorts {i} and {j}");
		}
	}
}

#[aidoku_test]
fn live_search() {
	let page = search(Some("reverend insanity"), 1, vec![]);
	assert_eq!(page.entries[0].key, "reverend-insanity");
	assert!(search(Some("zzzzqqqxxnovel"), 1, vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_filters() {
	let all = keys(&search(None, 1, vec![]));
	// The site caches an include and an exclusion of one genre under the same key, so the
	// exclusion also sets another minimum.
	let range = |id: &str, from: Option<f32>, to: Option<f32>| FilterValue::Range {
		id: id.into(),
		from,
		to,
	};
	let genre = |included: Vec<String>, excluded: Vec<String>, min: f32| {
		keys(&search(
			None,
			1,
			vec![
				FilterValue::MultiSelect {
					id: "genres".into(),
					included,
					excluded,
				},
				range("min_chapters,max_chapters", Some(min), None),
			],
		))
	};
	let romance = genre(vec!["ROMANCE".into()], vec![], 1.0);
	let without = genre(vec![], vec!["ROMANCE".into()], 2.0);
	assert!(!romance.is_empty() && !without.is_empty());
	assert!(romance.iter().all(|key| !without.contains(key)));
	let completed = keys(&search(
		None,
		1,
		vec![FilterValue::Select {
			id: "status".into(),
			value: "completed".into(),
		}],
	));
	assert_ne!(completed, all);
	// A minimum overrides the default the search always sends.
	let long = keys(&search(
		None,
		1,
		vec![range("min_chapters,max_chapters", Some(3000.0), None)],
	));
	assert_ne!(long, all);
	let short = keys(&search(
		None,
		1,
		vec![range("min_chapters,max_chapters", None, Some(20.0))],
	));
	assert!(!short.is_empty() && short.iter().all(|key| !long.contains(key)));
	let old = keys(&search(
		None,
		1,
		vec![range("start_year,end_year", Some(2000.0), Some(2010.0))],
	));
	assert!(!old.is_empty() && old != all);
	assert!(
		search(
			None,
			1,
			vec![FilterValue::Text {
				id: "author".into(),
				value: "zzzzqqqxx".into(),
			}],
		)
		.entries
		.is_empty()
	);
}

#[aidoku_test]
fn live_listing() {
	let page = NovelPing
		.get_manga_list(
			&NovelPing.params(),
			Listing {
				id: "sort/updates".into(),
				name: "Latest Release".into(),
				..Default::default()
			},
			2,
		)
		.unwrap();
	assert_eq!(page.entries.len(), 20);
	assert!(page.has_next_page);
}

fn novel(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

#[aidoku_test]
fn live_details() {
	let manga = NovelPing
		.get_manga_update(&NovelPing.params(), novel("reverend-insanity"), true, false)
		.unwrap();
	assert_eq!(manga.title, "Reverend Insanity");
	assert_eq!(manga.authors.unwrap(), ["Gu Zhen Ren"]);
	assert!(manga.tags.unwrap().contains(&"Action".into()));
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert!(manga.description.unwrap().starts_with("Humans are clever"));
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://images.novelping.com/novel/reverend-insanity.jpg")
	);
	assert!(manga.chapters.is_none());
}

#[aidoku_test]
fn live_chapters_only() {
	let chapters = NovelPing
		.get_manga_update(&NovelPing.params(), novel("reverend-insanity"), false, true)
		.unwrap()
		.chapters
		.unwrap();
	assert!(chapters.len() >= 2334);
	let first = chapters.last().unwrap();
	assert_eq!(first.key, "chapter-1");
	assert_eq!(first.chapter_number, Some(1.0));
	assert!(chapters[0].chapter_number > chapters[1].chapter_number);
}

#[aidoku_test]
fn live_pages() {
	let pages = NovelPing
		.get_page_list(
			&NovelPing.params(),
			novel("reverend-insanity"),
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
		NovelPing
			.handle_deep_link(&NovelPing.params(), url.into())
			.unwrap()
	};
	assert_eq!(
		link("https://novelping.com/book/reverend-insanity"),
		Some(DeepLinkResult::Manga {
			key: "reverend-insanity".into()
		})
	);
	assert_eq!(
		link("https://novelping.com/book/reverend-insanity/chapter-12?x=1"),
		Some(DeepLinkResult::Chapter {
			manga_key: "reverend-insanity".into(),
			key: "chapter-12".into()
		})
	);
	assert_eq!(link("https://novelping.com/sort/hot"), None);
}

#[aidoku_test]
fn live_unknown_novel() {
	assert!(
		NovelPing
			.get_manga_update(
				&NovelPing.params(),
				novel("zzzz-no-such-novel"),
				true,
				false
			)
			.is_err()
	);
}
