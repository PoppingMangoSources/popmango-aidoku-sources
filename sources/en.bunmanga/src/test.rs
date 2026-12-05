#![expect(clippy::unwrap_used)]

use super::{BASE_URL, BunManga};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Manga, Source,
	alloc::{String, Vec, format, vec},
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use madara::Madara;

#[aidoku_test]
fn live_site_round_trip() {
	let source = Madara::<BunManga>::new();

	// The site's own headings and order, with the row kinds the owner chose for each.
	let home = source.get_home().unwrap();
	let layout: Vec<_> = home
		.components
		.iter()
		.map(|c| {
			let kind = match c.value {
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaChapterList { .. } => "chapters",
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(3),
					..
				} => "ranked",
				_ => "other",
			};
			(c.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		layout,
		[
			("POPULAR", "scroller"),
			("LATEST MANGA UPDATES", "chapters"),
			("TOP DAILY", "ranked")
		]
	);

	let first = source.get_search_manga_list(None, 1, vec![]).unwrap();
	assert!(!first.entries.is_empty());
	assert!(first.has_next_page);
	let second = source.get_search_manga_list(None, 2, vec![]).unwrap();
	assert!(!second.entries.is_empty());
	assert!(
		second
			.entries
			.iter()
			.all(|m| first.entries.iter().all(|f| f.key != m.key))
	);
	// Genres are static in filters.json; one of them still narrows the site's search.
	let genre = source
		.get_search_manga_list(
			None,
			1,
			vec![FilterValue::MultiSelect {
				id: "genre[]".into(),
				included: vec!["action".into()],
				excluded: vec![],
			}],
		)
		.unwrap();
	assert!(!genre.entries.is_empty());
	for index in [0, 1, 2, 3, 4, 5, 6] {
		let sorted = source
			.get_search_manga_list(
				None,
				1,
				vec![FilterValue::Sort {
					id: "m_orderby".into(),
					index,
					ascending: false,
				}],
			)
			.unwrap();
		assert!(!sorted.entries.is_empty(), "sort {index} is empty");
	}

	let manga = first.entries.into_iter().next().unwrap();
	let query = String::from(manga.title.trim_end_matches(" (Novel)"));
	let found = source
		.get_search_manga_list(Some(query), 1, vec![])
		.unwrap();
	assert!(found.entries.iter().any(|m| m.key == manga.key));

	let key = manga.key.clone();
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}{key}")).unwrap(),
		Some(DeepLinkResult::Manga { key: key.clone() })
	);
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert!(!manga.title.is_empty());
	assert!(manga.cover.is_some());
	let chapter = manga.chapters.as_ref().unwrap().last().unwrap().clone();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}{}", chapter.key))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key,
			key: chapter.key.clone(),
		})
	);
	assert!(!source.get_page_list(manga, chapter).unwrap().is_empty());
}

#[aidoku_test]
fn paging_stops_at_the_last_page() {
	let source = Madara::<BunManga>::new();
	// The site keeps its ajax navigation on the last page and answers 404 after it
	let mut page = 1;
	loop {
		let result = source.get_search_manga_list(None, page, vec![]).unwrap();
		assert!(!result.entries.is_empty(), "page {page}");
		if !result.has_next_page {
			break;
		}
		page += 1;
		assert!(page < 100);
	}
	assert!(
		source
			.get_search_manga_list(None, page + 1, vec![])
			.is_err()
	);
}

#[aidoku_test]
fn plugin_locked_chapters_are_marked() {
	let source = Madara::<BunManga>::new();
	// The list marks nothing; the site's lock plugin names the locked chapters on request.
	let manga = Manga {
		key: "/manga/the-arch-enemys-breeding-guide/".into(),
		..Default::default()
	};
	defaults_set("showLocked", DefaultValue::Bool(true));
	let all = source.get_manga_update(manga.clone(), false, true).unwrap();
	defaults_set("showLocked", DefaultValue::Bool(false));
	let shown = source.get_manga_update(manga.clone(), false, true).unwrap();
	let (all, shown) = (all.chapters.unwrap(), shown.chapters.unwrap());
	assert!(!shown.is_empty());
	assert!(shown.iter().all(|c| !c.locked));
	assert_eq!(shown.len(), all.iter().filter(|c| !c.locked).count());
	for chapter in all {
		let opened = source.get_page_list(manga.clone(), chapter.clone()).is_ok();
		assert_eq!(opened, !chapter.locked, "{}", chapter.key);
	}
}
