use super::*;
use aidoku::{DeepLinkResult, HomeComponentValue, Manga, alloc::vec};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_links() {
	let site = Marmota::new();
	let params = site.params();
	let url = format!("{BASE_URL}/comic/justice-league-unlimited-2024/");
	assert!(
		matches!(site.handle_deep_link(&params, url.clone()).unwrap(), Some(DeepLinkResult::Manga{key}) if key=="/comic/justice-league-unlimited-2024/")
	);
	assert!(
		matches!(site.handle_deep_link(&params, format!("{url}chapter-1/")).unwrap(), Some(DeepLinkResult::Chapter{manga_key,key}) if manga_key=="/comic/justice-league-unlimited-2024/" && key=="/comic/justice-league-unlimited-2024/chapter-1/")
	);
}

#[aidoku_test]
fn live_home_and_search() {
	let site = Marmota::new();
	let params = site.params();
	let home = site.get_home(&params).unwrap();
	let rows = home.components;
	assert!(rows.iter().any(
		|row| matches!(&row.value,HomeComponentValue::MangaChapterList{entries,..} if !entries.is_empty())
	));
	let first = site
		.get_search_manga_list(&params, None, 1, vec![])
		.unwrap();
	assert!(first.has_next_page);
	let second = site
		.get_search_manga_list(&params, None, 2, vec![])
		.unwrap();
	assert_ne!(first.entries[0].key, second.entries[0].key);
	assert!(
		site.get_search_manga_list(&params, Some("zzzz997711nonexistent".into()), 1, vec![])
			.unwrap()
			.entries
			.is_empty()
	);
	let alphabet = site
		.get_search_manga_list(
			&params,
			None,
			1,
			vec![aidoku::FilterValue::Sort {
				id: "m_orderby".into(),
				index: 2,
				ascending: false,
			}],
		)
		.unwrap();
	assert!(!alphabet.entries.is_empty());
	assert_ne!(alphabet.entries[0].key, first.entries[0].key);
	let latest = site
		.get_manga_list(
			&params,
			aidoku::Listing {
				id: "latest".into(),
				name: "Latest".into(),
				..Default::default()
			},
			1,
		)
		.unwrap();
	assert!(!latest.entries.is_empty());
}

#[aidoku_test]
fn live_details() {
	let site = Marmota::new();
	let params = site.params();
	let series = site
		.get_manga_update(
			&params,
			Manga {
				key: "/comic/justice-league-unlimited-2024/".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert!(!series.title.is_empty() && series.cover.is_some());
	assert!(series.authors.as_ref().is_some_and(|a| !a.is_empty()));
	assert!(series.tags.as_ref().is_some_and(|t| !t.is_empty()));
	assert_eq!(series.viewer, Viewer::LeftToRight);
	let chapters = series.chapters.unwrap();
	assert!(!chapters.is_empty());
	assert!(chapters[0].date_uploaded.is_some());
	let pages = site
		.get_page_list(
			&params,
			Manga {
				key: "/comic/justice-league-unlimited-2024/".into(),
				..Default::default()
			},
			chapters.into_iter().next().unwrap(),
		)
		.unwrap();
	assert!(pages.len() > 1);
}
