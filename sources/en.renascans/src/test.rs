#![expect(clippy::unwrap_used)]

use super::{BASE_URL, Renascans};
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, DynamicFilters, Home, ImageRequestProvider, Manga,
	Source,
	alloc::{format, vec},
};
use aidoku_test::aidoku_test;
use iken::IkenV2;

#[aidoku_test]
fn review_v2_deep_links_and_image_requests() {
	let source = IkenV2::<Renascans>::new();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/example-series"))
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "example-series".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/series/example-series?ref=home"))
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "example-series".into()
		})
	);
	let req = source
		.get_image_request(
			format!("{BASE_URL}/uploads/page.webp?exp=4102444800&sig=ok#42"),
			None,
		)
		.unwrap();
	assert_eq!(
		req.url().unwrap().as_str(),
		format!("{BASE_URL}/uploads/page.webp?exp=4102444800&sig=ok")
	);
}

#[aidoku_test]
fn live_site_round_trip() {
	let source = IkenV2::<Renascans>::new();

	assert!(!source.get_dynamic_filters().unwrap().is_empty());
	assert!(!source.get_home().unwrap().components.is_empty());

	let first = source.get_search_manga_list(None, 1, vec![]).unwrap();
	assert!(!first.entries.is_empty());
	let manga = first.entries.into_iter().next().unwrap();
	let key = manga.key.clone();
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert!(!manga.title.is_empty());
	assert!(manga.cover.is_some());
	let chapter = manga.chapters.as_ref().unwrap().first().unwrap().clone();
	assert!(
		!source
			.get_page_list(
				Manga {
					key: key.clone(),
					..Default::default()
				},
				Chapter {
					key: chapter.key,
					..Default::default()
				},
			)
			.unwrap()
			.is_empty()
	);

	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/{key}"))
			.unwrap(),
		Some(DeepLinkResult::Manga { key })
	);
}
