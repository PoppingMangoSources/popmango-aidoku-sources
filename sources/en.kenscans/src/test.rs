#![expect(clippy::unwrap_used)]

use super::{BASE_URL, KenScans};
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, DynamicFilters, Home, Manga, Source,
	alloc::{Vec, format, vec},
};
use aidoku_test::aidoku_test;
use obsidian::{Impl, Obsidian, Row};

#[aidoku_test]
fn review_home_rows_in_site_order() {
	let rows: Vec<_> = KenScans::new()
		.params()
		.home_rows
		.iter()
		.map(|row| match row {
			Row::Carousel | Row::HeroSlides => ("", "big scroller"),
			Row::Picks(name) => (*name, "big scroller"),
			Row::Trending(name) | Row::MostPopular(name) | Row::Tiles(name, _) => {
				(*name, "scroller")
			}
			Row::Latest(name) => (*name, "latest"),
		})
		.collect();
	assert_eq!(rows, EXPECTED_ROWS);
}

#[aidoku_test]
fn review_series_deep_links() {
	let source = Obsidian::<KenScans>::new();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/example-series?ref=home"))
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "example-series".into()
		})
	);
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}/shop")).unwrap(),
		None
	);
}

#[aidoku_test]
fn live_site_round_trip() {
	let source = Obsidian::<KenScans>::new();

	assert!(!source.get_dynamic_filters().unwrap().is_empty());
	assert!(!source.get_home().unwrap().components.is_empty());

	let first = source.get_search_manga_list(None, 1, vec![]).unwrap();
	assert!(!first.entries.is_empty());
	assert!(first.has_next_page);
	let manga = first.entries.into_iter().next().unwrap();
	let key = manga.key.clone();
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert!(!manga.title.is_empty());
	assert!(manga.cover.is_some());
	let chapter = manga.chapters.unwrap().remove(0);
	assert!(!chapter.locked);
	assert!(
		!source
			.get_page_list(
				Manga {
					key,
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
	assert!(
		source
			.get_manga_update(
				Manga {
					key: "no-such-series-anywhere".into(),
					..Default::default()
				},
				true,
				false,
			)
			.is_err()
	);
}

const EXPECTED_ROWS: [(&str, &str); 7] = [
	("", "big scroller"),
	("Popular Today", "scroller"),
	("Latest Releases", "latest"),
	("Top Rated", "scroller"),
	("Recently Added", "scroller"),
	("Editor's Choice", "big scroller"),
	("Completed Series", "scroller"),
];
