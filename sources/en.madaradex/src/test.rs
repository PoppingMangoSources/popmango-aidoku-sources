use super::*;
use aidoku::{DeepLinkResult, HomeComponentValue, Manga, alloc::vec};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_links() {
	let site = MadaraDex::new();
	let params = site.params();
	let url = format!("{BASE_URL}/title/a-hard-scrub-until-you-quiver/");
	assert!(
		matches!(site.handle_deep_link(&params, url.clone()).unwrap(), Some(DeepLinkResult::Manga{key}) if key=="/title/a-hard-scrub-until-you-quiver/")
	);
	assert!(
		matches!(site.handle_deep_link(&params, format!("{url}chapter-1/")).unwrap(), Some(DeepLinkResult::Chapter{manga_key,key}) if manga_key=="/title/a-hard-scrub-until-you-quiver/" && key=="/title/a-hard-scrub-until-you-quiver/chapter-1/")
	);
}

#[aidoku_test]
fn live_home_and_search() {
	let site = MadaraDex::new();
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
	let ranged = site
		.get_search_manga_list(
			&params,
			None,
			1,
			vec![FilterValue::Range {
				id: "chapters".into(),
				from: Some(100.0),
				to: None,
			}],
		)
		.unwrap();
	assert!(!ranged.entries.is_empty());
	let popular = site
		.get_manga_list(
			&params,
			Listing {
				id: "popular".into(),
				name: "Popular This Week".into(),
				..Default::default()
			},
			1,
		)
		.unwrap();
	assert!(!popular.entries.is_empty());
}

#[aidoku_test]
fn live_details() {
	let site = MadaraDex::new();
	let params = site.params();
	let series = site
		.get_manga_update(
			&params,
			Manga {
				key: "/title/solo-max-level-newbie/".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert!(!series.title.is_empty() && series.cover.is_some());
	assert_ne!(series.status, aidoku::MangaStatus::Unknown);
	assert_eq!(series.viewer, Viewer::Webtoon);
	assert!(series.tags.as_ref().is_some_and(|t| !t.is_empty()));
	let chapters = series.chapters.unwrap();
	assert!(chapters.len() >= 290);
	assert!(chapters[0].date_uploaded.is_some());
	assert!(chapters.iter().any(|c| c.key.ends_with("/chapter-0/")));
}
