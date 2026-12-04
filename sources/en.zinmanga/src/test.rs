#![expect(clippy::unwrap_used)]

use super::{BASE_URL, ZinManga};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Source,
	alloc::{String, Vec, format, vec},
};
use aidoku_test::aidoku_test;
use madara::Madara;

#[aidoku_test]
fn long_series_loads_every_chapter_page() {
	// The chapter API pages at most 100 at a time; this series had 125 chapters on 2026-12-04.
	let manga = Madara::<ZinManga>::new()
		.get_manga_update(
			aidoku::Manga {
				key: "/manga/books-bought-with-tax/".into(),
				..Default::default()
			},
			false,
			true,
		)
		.unwrap();
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() >= 125, "{} chapters", chapters.len());
	assert_eq!(chapters.last().unwrap().chapter_number, Some(1.0));
	let mut keys: Vec<&str> = chapters.iter().map(|c| c.key.as_str()).collect();
	keys.sort_unstable();
	keys.dedup();
	assert_eq!(keys.len(), chapters.len());
}

#[aidoku_test]
fn slashed_key_still_loads_chapters() {
	let source = Madara::<ZinManga>::new();
	let manga = source
		.get_search_manga_list(None, 1, vec![])
		.unwrap()
		.entries
		.into_iter()
		.next()
		.unwrap();
	// A pasted link can end in a slash; the chapter API still takes the bare slug.
	let slashed = aidoku::Manga {
		key: format!("{}/", manga.key.trim_end_matches('/')),
		..Default::default()
	};
	let chapters = source
		.get_manga_update(slashed, false, true)
		.unwrap()
		.chapters;
	let chapters = chapters.unwrap();
	assert!(!chapters.is_empty());
	assert!(chapters.iter().all(|c| !c.key.contains("//")));
}

#[aidoku_test]
fn live_site_round_trip() {
	let source = Madara::<ZinManga>::new();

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
			("POPULAR MANGA", "scroller"),
			("LATEST MANGA UPDATES", "chapters"),
			("TOP DAY", "scroller")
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
					id: "orderby".into(),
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
