use super::*;
use aidoku::{DeepLinkResult, HomeComponentValue, Manga, alloc::vec};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_links() {
	let site = ManhuaRMTL::new();
	let params = site.params();
	let url = format!("{BASE_URL}/manga/love-revolution/");
	assert!(
		matches!(site.handle_deep_link(&params, url.clone()).unwrap(), Some(DeepLinkResult::Manga{key}) if key=="/manga/love-revolution/")
	);
	assert!(
		matches!(site.handle_deep_link(&params, format!("{url}chapter-1/")).unwrap(), Some(DeepLinkResult::Chapter{manga_key,key}) if manga_key=="/manga/love-revolution/" && key=="/manga/love-revolution/chapter-1/")
	);
}

#[aidoku_test]
fn live_home_and_search() {
	let site = ManhuaRMTL::new();
	let params = site.params();
	let home = site.get_home(&params).unwrap();
	let rows = home.components;
	assert_eq!(rows.len(), 2);
	assert_eq!(rows[0].title.as_deref(), Some("Trending"));
	assert!(
		matches!(&rows[0].value, HomeComponentValue::Scroller{entries,..} if !entries.is_empty())
	);
	assert_eq!(rows[1].title.as_deref(), Some("Latest Manga Updates"));
	assert!(
		matches!(&rows[1].value,HomeComponentValue::MangaChapterList{entries,page_size:Some(5),..} if entries.iter().any(|e|e.chapter.chapter_number.is_some()&&e.chapter.date_uploaded.is_some()))
	);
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
}

#[aidoku_test]
fn live_details() {
	let site = ManhuaRMTL::new();
	let params = site.params();
	let series = site
		.get_manga_update(
			&params,
			Manga {
				key: "/manga/love-revolution/".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert!(!series.title.is_empty() && series.cover.is_some());
	let chapters = series.chapters.unwrap();
	assert!(!chapters.is_empty());
}

#[aidoku_test]
fn review_home_layout() {
	let site = ManhuaRMTL::new();
	let html=aidoku::imports::html::Html::parse(r#"<li class="mrm-item"><a class="mrm-item__link" href="https://manhuarmtl.com/manga/sample/"><span>1</span><span class="mrm-item__title">Sample</span></a></li>
 <div class="manga-card"><div class="manga-title"><a href="https://manhuarmtl.com/manga/next/">Next</a></div>
 <div class="chapter-item"><span class="chapter"><a href="https://manhuarmtl.com/manga/next/chapter-1/">Chapter 1.5</a></span><span class="post-on">3 minutes ago</span></div></div>"#).unwrap();
	let rows = site.parse_home(&site.params(), &html).unwrap().components;
	assert_eq!(rows.len(), 2);
	assert_eq!(rows[0].title.as_deref(), Some("Trending"));
	assert!(matches!(&rows[0].value,HomeComponentValue::Scroller{entries,..} if entries.len()==1));
	assert_eq!(rows[1].title.as_deref(), Some("Latest Manga Updates"));
	assert!(
		matches!(&rows[1].value,HomeComponentValue::MangaChapterList{entries,page_size:Some(5),..} if entries[0].chapter.chapter_number==Some(1.5)&&entries[0].chapter.date_uploaded.is_some())
	);
}

#[aidoku_test]
fn review_search_filters() {
	let site = ManhuaRMTL::new();
	let params = site.params();
	let req = ManhuaRMTL::search_request(
		&params,
		Some("solo".into()),
		2,
		vec![
			FilterValue::Sort {
				id: "sort".into(),
				index: 1,
				ascending: false,
			},
			FilterValue::MultiSelect {
				id: "genre[]".into(),
				included: vec!["action".into()],
				excluded: vec!["horror".into()],
			},
			FilterValue::Range {
				id: "chapters".into(),
				from: Some(10.0),
				to: Some(100.0),
			},
			FilterValue::Range {
				id: "year".into(),
				from: Some(2020.0),
				to: None,
			},
		],
	)
	.unwrap();
	let url = req.url().unwrap();
	assert!(url.contains("?pg=2&"), "{url}");
	assert!(url.contains("s=solo"), "{url}");
	assert!(url.contains("sort=latest"), "{url}");
	assert!(url.contains("genre%5B%5D=action"), "{url}");
	assert!(url.contains("exclude_genre%5B%5D=horror"), "{url}");
	assert!(url.contains("min_chapters=10"), "{url}");
	assert!(url.contains("max_chapters=100"), "{url}");
	assert!(url.contains("year_from=2020"), "{url}");
	assert!(!url.contains("year_to="), "{url}");
}
