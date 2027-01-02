#![expect(clippy::unwrap_used)]
use super::MangaMikan;
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Listing,
	ListingProvider, Manga, MangaStatus, PageContent, Source,
	alloc::{Vec, collections::BTreeSet, vec},
	imports::net::Request,
};
use aidoku_test::aidoku_test;
use mangafruit::MangaFruit;

fn source() -> MangaFruit<MangaMikan> {
	MangaFruit::new()
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

#[aidoku_test]
fn review_home_rows_in_order() {
	let source = source();
	let home = source.get_home().unwrap();
	let titles: Vec<_> = home
		.components
		.iter()
		.map(|row| row.title.as_deref().unwrap())
		.collect();
	assert_eq!(
		titles,
		[
			"Readers' Favourite",
			"Most Read",
			"New on the Shelf",
			"Latest Updates",
			"Ongoing Series",
			"Complete Stories"
		]
	);
	for row in home.components {
		let listing = match row.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert!(entries.iter().all(|manga| {
					manga.description.is_some()
						&& manga.cover.is_some()
						&& manga.tags.as_ref().is_some_and(|tags| !tags.is_empty())
						&& manga.status != MangaStatus::Unknown
				}));
				continue;
			}
			HomeComponentValue::Scroller { entries, listing } => {
				assert!(entries.iter().all(|link| link.subtitle.is_none()));
				listing
			}
			HomeComponentValue::MangaChapterList {
				entries, listing, ..
			} => {
				assert!(
					entries
						.iter()
						.all(|row| row.chapter.chapter_number.is_some())
				);
				listing
			}
			_ => panic!("unexpected row"),
		};
		let list = source.get_manga_list(listing.unwrap(), 1).unwrap();
		assert!(!list.entries.is_empty() && list.has_next_page);
	}
}

#[aidoku_test]
fn sorts_and_pages() {
	let source = source();
	let page = |index, page| {
		let sort = FilterValue::Sort {
			id: "sort".into(),
			index,
			ascending: false,
		};
		let list = source
			.get_search_manga_list(None, page, vec![sort])
			.unwrap();
		assert!(list.has_next_page);
		list.entries
			.into_iter()
			.map(|manga| manga.key)
			.collect::<Vec<_>>()
	};
	let firsts: BTreeSet<_> = (0..6).map(|index| page(index, 1)).collect();
	assert_eq!(firsts.len(), 6);
	assert_ne!(page(0, 1), page(0, 2));
	let listing = Listing {
		id: "browse?sort=popular".into(),
		..Default::default()
	};
	let second = source.get_manga_list(listing, 2).unwrap();
	assert_eq!(
		second
			.entries
			.into_iter()
			.map(|manga| manga.key)
			.collect::<Vec<_>>(),
		page(2, 2)
	);
}

#[aidoku_test]
fn search_and_filters() {
	let source = source();
	let search = |query: Option<&str>, filters| {
		source
			.get_search_manga_list(query.map(Into::into), 1, filters)
			.unwrap()
	};
	let nothing = search(Some("zzqqxx"), vec![]);
	assert!(nothing.entries.is_empty() && !nothing.has_next_page);

	let list = search(
		None,
		vec![select("genre", "comedy"), select("status", "completed")],
	);
	assert!(!list.entries.is_empty());
	let manga = source
		.get_manga_update(list.entries.into_iter().next().unwrap(), true, false)
		.unwrap();
	assert_eq!(manga.status, MangaStatus::Completed);
	assert!(
		manga
			.tags
			.unwrap()
			.iter()
			.any(|tag| tag.eq_ignore_ascii_case("comedy"))
	);
}

#[aidoku_test]
fn details_chapters_and_pages() {
	let source = source();
	let manga = Manga {
		key: "the-ramparts-of-ice".into(),
		..Default::default()
	};
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert_eq!(manga.status, MangaStatus::Completed);
	assert!(manga.description.is_some() && manga.cover.is_some());
	assert!(
		manga
			.authors
			.unwrap()
			.iter()
			.any(|name| name == "Agasawa Koucha")
	);
	let chapters = manga.chapters.unwrap();
	let keys: BTreeSet<_> = chapters.iter().map(|chapter| &chapter.key).collect();
	assert_eq!(keys.len(), chapters.len());
	assert!(
		chapters
			.iter()
			.all(|chapter| chapter.chapter_number.is_some() && chapter.url.is_some())
	);

	let pages = source
		.get_page_list(
			Manga {
				key: "the-ramparts-of-ice".into(),
				..Default::default()
			},
			Chapter {
				key: "37905".into(),
				..Default::default()
			},
		)
		.unwrap();
	assert!(pages.len() > 5);
	let PageContent::Url(url, _) = &pages[0].content else {
		panic!("not a url");
	};
	assert_eq!(
		Request::get(url).unwrap().send().unwrap().status_code(),
		200
	);

	let missing = Manga {
		key: "zz-nope".into(),
		..Default::default()
	};
	assert!(source.get_manga_update(missing, true, false).is_err());
}

#[aidoku_test]
fn deep_links() {
	let source = source();
	assert_eq!(
		source
			.handle_deep_link("https://mangamikan.com/title/the-ramparts-of-ice".into())
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "the-ramparts-of-ice".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://mangamikan.com/read/37905".into())
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "the-ramparts-of-ice".into(),
			key: "37905".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://mangamikan.com/browse".into())
			.unwrap(),
		None
	);
}
