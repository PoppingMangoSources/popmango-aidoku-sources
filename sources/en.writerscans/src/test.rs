#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, Manga, MangaPageResult,
	MangaStatus, PageContent,
	alloc::{String, Vec, format, vec},
};
use aidoku_test::aidoku_test;

fn source() -> Keyoapp<WritersScans> {
	Keyoapp::new()
}

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> MangaPageResult {
	source()
		.get_search_manga_list(query.map(String::from), 1, filters)
		.unwrap()
}

fn multi(id: &str, value: &str) -> FilterValue {
	FilterValue::MultiSelect {
		id: id.into(),
		included: vec![value.into()],
		excluded: Vec::new(),
	}
}

fn series(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

fn details(key: &str) -> Manga {
	source().get_manga_update(series(key), true, false).unwrap()
}

fn chapters(key: &str) -> Vec<Chapter> {
	source()
		.get_manga_update(series(key), false, true)
		.unwrap()
		.chapters
		.unwrap()
}

fn keys(result: &MangaPageResult) -> Vec<&str> {
	result
		.entries
		.iter()
		.map(|manga| manga.key.as_str())
		.collect()
}

#[aidoku_test]
fn review_filters_are_include_only() {
	let filters = include_str!("../res/filters.json");
	assert_eq!(filters.matches("\"canExclude\": false").count(), 3);
	assert!(!filters.contains("\"canExclude\": true"));
	assert!(filters.contains("\"isGenre\": true"));
}

#[aidoku_test]
fn search_lists_and_finds_series() {
	let all = search(None, vec![]);
	assert!(all.entries.len() > 10);
	assert!(all.entries.iter().all(|manga| {
		manga.key.starts_with("/series/") && !manga.title.is_empty() && manga.cover.is_some()
	}));
	let first = &all.entries[0];
	let word = first
		.title
		.split(|c: char| !c.is_alphanumeric())
		.max_by_key(|word| word.len())
		.unwrap()
		.to_lowercase();
	assert!(keys(&search(Some(&word), vec![])).contains(&first.key.as_str()));
	assert!(search(Some("zzqxwv"), vec![]).entries.is_empty());
	let pasted = search(Some(&format!("{BASE_URL}{}", first.key)), vec![]);
	assert_eq!(keys(&pasted), [first.key.as_str()]);
}

#[aidoku_test]
fn filters_narrow_results() {
	let all = search(None, vec![]);
	for filter in [multi("genre", "action"), multi("type", "manhwa")] {
		let narrowed = search(None, vec![filter]);
		assert!(!narrowed.entries.is_empty());
		assert!(narrowed.entries.len() < all.entries.len());
	}
	// Every series the site lists is ongoing
	let ongoing = search(None, vec![multi("status", "ongoing")]);
	assert_eq!(keys(&ongoing), keys(&all));
	assert_eq!(
		details(&ongoing.entries[0].key).status,
		MangaStatus::Ongoing
	);
	assert!(
		search(None, vec![multi("status", "dropped")])
			.entries
			.is_empty()
	);
}

#[aidoku_test]
fn details_chapters_and_pages_load() {
	let key = search(None, vec![]).entries.remove(0).key;
	let manga = details(&key);
	assert!(!manga.title.is_empty() && manga.cover.is_some());
	assert!(manga.tags.is_some_and(|tags| !tags.is_empty()));
	let list = chapters(&key);
	assert!(!list.is_empty());
	let chapter = list.into_iter().find(|chapter| !chapter.locked).unwrap();
	let pages = source().get_page_list(series(&key), chapter).unwrap();
	assert!(!pages.is_empty());
	assert!(pages.iter().all(|page| match &page.content {
		PageContent::Url(url, _) => url.starts_with("https://"),
		PageContent::Text(text) => !text.is_empty(),
		_ => false,
	}));
}

#[aidoku_test]
fn home_loads() {
	let home = source().get_home().unwrap();
	assert!(!home.components.is_empty());
}

#[aidoku_test]
fn deep_links_open_series_and_chapters() {
	let key = search(None, vec![]).entries.remove(0).key;
	let chapter = chapters(&key).remove(0);
	assert_eq!(
		source()
			.handle_deep_link(format!("{BASE_URL}{key}"))
			.unwrap(),
		Some(DeepLinkResult::Manga { key: key.clone() })
	);
	assert_eq!(
		source()
			.handle_deep_link(format!("{BASE_URL}{}", chapter.key))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key,
			key: chapter.key
		})
	);
	assert_eq!(
		source().handle_deep_link(format!("{BASE_URL}/")).unwrap(),
		None
	);
}

#[aidoku_test]
fn an_unknown_series_fails() {
	assert!(
		source()
			.get_manga_update(series("/series/zzqxwv/"), true, true)
			.is_err()
	);
}
