#![expect(clippy::unwrap_used)]

use super::{BASE_URL, KenScans};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, Home, Source,
	alloc::{format, vec},
};
use aidoku_test::aidoku_test;
use iken::Iken;

#[aidoku_test]
fn live_site_round_trip() {
	let source = Iken::<KenScans>::new();

	assert!(!source.get_home().unwrap().components.is_empty());

	let first = source.get_search_manga_list(None, 1, vec![]).unwrap();
	assert!(!first.entries.is_empty());
	let manga = first.entries.into_iter().next().unwrap();
	let key = manga.key.clone();
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert!(!manga.title.is_empty());
	assert!(manga.cover.is_some());
	let chapter = manga.chapters.as_ref().unwrap().first().unwrap().clone();
	assert!(!source.get_page_list(manga, chapter).unwrap().is_empty());

	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/series/{key}"))
			.unwrap()
			.map(|result| matches!(result, DeepLinkResult::Manga { .. })),
		Some(true)
	);
}
