use super::*;
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Listing,
	ListingProvider, Manga, MangaPageResult, MangaStatus, PageContent, Viewer,
	alloc::{String, Vec, format, vec},
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;

const URL: &str = "https://opheliascans.com";

fn source() -> Dante<OpheliaScans> {
	Dante::<OpheliaScans>::new()
}

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> MangaPageResult {
	source()
		.get_search_manga_list(query.map(Into::into), 1, filters)
		.unwrap()
}

fn multi(id: &str, included: &[&str]) -> FilterValue {
	FilterValue::MultiSelect {
		id: id.into(),
		included: included.iter().map(|value| (*value).into()).collect(),
		excluded: Vec::new(),
	}
}

fn sorted(index: i32) -> Vec<String> {
	search(
		None,
		vec![FilterValue::Sort {
			id: "sort".into(),
			index,
			ascending: false,
		}],
	)
	.entries
	.into_iter()
	.map(|manga| manga.key)
	.collect()
}

fn list(id: &str) -> Vec<Manga> {
	source()
		.get_manga_list(
			Listing {
				id: id.into(),
				..Default::default()
			},
			1,
		)
		.unwrap()
		.entries
}

fn update(key: &str) -> Manga {
	source()
		.get_manga_update(
			Manga {
				key: key.into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap()
}

fn pages(key: &str) -> Vec<aidoku::Page> {
	source()
		.get_page_list(
			Manga::default(),
			Chapter {
				key: key.into(),
				..Default::default()
			},
		)
		.unwrap()
}

#[aidoku_test]
fn review_home_rows_keep_the_requested_order() {
	let titles: Vec<_> = OpheliaScans::new()
		.params()
		.home_rows
		.iter()
		.map(|(title, _)| *title)
		.collect();
	assert_eq!(
		titles,
		[
			"Pinned Collection",
			"Top Rated",
			"Most Popular",
			"Latest Updates",
			"Complete Collection",
			"Newest",
			"On Sale Now",
			"Latest Novels",
		]
	);
}

#[aidoku_test]
fn home_fills_every_row() {
	let layout = source().get_home().unwrap();
	// The site empties its pinned list and its sale at times.
	for (title, _) in OpheliaScans::new().params().home_rows {
		assert!(
			["Pinned Collection", "On Sale Now"].contains(title)
				|| layout
					.components
					.iter()
					.any(|component| component.title.as_deref() == Some(*title)),
			"{title}"
		);
	}
	for component in &layout.components {
		let title = component.title.as_deref().unwrap();
		match &component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert!(entries.iter().all(|manga| manga.cover.is_some()), "{title}");
				assert!(
					entries.iter().any(|manga| manga.description.is_some()),
					"{title}"
				);
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert!(entries.iter().all(|entry| !entry.chapter.locked), "{title}")
			}
			_ => {}
		}
	}
}

#[aidoku_test]
fn filters_and_sorts_answer() {
	let all = search(None, Vec::new());
	assert!(!all.has_next_page);
	assert!(all.entries.len() > 100);
	// Newest is left out: the runner can't read the ISO dates it sorts by
	let sorts: Vec<_> = (0..6).map(sorted).collect();
	for (index, keys) in sorts.iter().enumerate() {
		assert_eq!(keys.len(), all.entries.len(), "sort {index}");
		assert!(
			!sorts[..index].contains(keys),
			"sort {index} repeats another"
		);
	}
	for filter in [
		multi("genre", &["Romance"]),
		multi("type", &["Manhwa"]),
		FilterValue::Select {
			id: "status".into(),
			value: "completed".into(),
		},
	] {
		let count = search(None, vec![filter]).entries.len();
		assert!(count > 0 && count < all.entries.len());
	}
	assert!(search(Some("zzqqxx"), Vec::new()).entries.is_empty());
}

#[aidoku_test]
fn a_searched_genre_overrides_its_exclusion() {
	let all = search(None, Vec::new()).entries.len();
	let smut = search(None, vec![multi("genre", &["Smut"])]).entries.len();
	defaults_set(
		"excludedGenres",
		DefaultValue::StringArray(vec!["Smut".into()]),
	);
	assert_eq!(search(None, Vec::new()).entries.len(), all - smut);
	assert_eq!(
		search(None, vec![multi("genre", &["Smut"])]).entries.len(),
		smut
	);
}

#[aidoku_test]
fn listings_hold_what_they_name() {
	let mut comics = search(None, Vec::new()).entries;
	comics.retain(|manga| manga.key.starts_with("/manga/"));
	assert!(!comics.is_empty());
	assert_eq!(list("latest"), comics);
	let completed = list("completed");
	assert!(!completed.is_empty());
	assert!(
		completed
			.iter()
			.all(|manga| manga.status == MangaStatus::Completed)
	);
	let novels = list("novels");
	assert!(!novels.is_empty());
	assert!(novels.iter().all(|manga| manga.key.starts_with("/novel/")));
	assert!(list("sale").len() < list("latest").len() + novels.len());
}

#[aidoku_test]
fn a_comic_opens_from_details_to_pages() {
	let manga = update("/manga/mind-the-gap-comic");
	assert!(manga.description.is_some() && manga.cover.is_some());
	assert_eq!(manga.viewer, Viewer::Webtoon);
	let chapters = manga.chapters.unwrap();
	assert!(chapters.iter().all(|chapter| !chapter.locked));
	assert!(chapters.is_sorted_by_key(|chapter| core::cmp::Reverse(
		chapter.chapter_number.map(|number| (number * 10.0) as i32)
	)));
	let pages = pages(&chapters.last().unwrap().key);
	assert!(pages.len() > 2);
	let PageContent::Url(url, _) = &pages[0].content else {
		panic!("A comic page is not an image");
	};
	assert!(url.starts_with(URL));
	assert_eq!(
		aidoku::imports::net::Request::get(url)
			.unwrap()
			.send()
			.unwrap()
			.status_code(),
		200
	);
	defaults_set("hideLocked", DefaultValue::Bool(false));
	assert!(update("/manga/mind-the-gap-comic").chapters.unwrap().len() >= chapters.len());
}

#[aidoku_test]
fn a_novel_opens_from_details_to_text() {
	let manga = update("/novel/i-have-a-baby-wife");
	assert!(manga.title.ends_with("ovel)") || manga.title.ends_with("[Novel]"));
	let chapters = manga.chapters.unwrap();
	let pages = pages(&chapters.last().unwrap().key);
	assert_eq!(pages.len(), 1);
	assert!(matches!(&pages[0].content, PageContent::Text(text) if text.len() > 500));
}

#[aidoku_test]
fn links_open_the_series() {
	assert_eq!(
		source()
			.handle_deep_link(format!("{URL}/read/mind-the-gap-comic-ch1"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/mind-the-gap-comic".into(),
			key: "/read/mind-the-gap-comic-ch1".into(),
		})
	);
	let result = search(Some(&format!("{URL}/novel/i-have-a-baby-wife")), Vec::new());
	assert_eq!(result.entries.len(), 1);
	assert_eq!(result.entries[0].key, "/novel/i-have-a-baby-wife");
}

#[aidoku_test]
fn an_unknown_series_errors() {
	let manga = Manga {
		key: "/manga/not-a-series".into(),
		..Default::default()
	};
	assert!(source().get_manga_update(manga, true, true).is_err());
}
