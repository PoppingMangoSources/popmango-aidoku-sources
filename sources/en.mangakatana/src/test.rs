#![expect(clippy::unwrap_used)]

use super::{BASE_URL, build_search_url, helpers::page_urls, home};
use aidoku::{
	FilterValue, HomeComponentValue,
	alloc::{String, Vec, format, vec},
	imports::html::Html,
};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_home_matches_requested_order_and_layout() {
	let homepage = Html::parse_with_url(
		r#"
		<div id="hot_update"><div class="item"><h3 class="title"><a href="/manga/first.1">First</a></h3><img src="/first.jpg"></div><div class="item"><h3 class="title"><a href="/manga/first.1">First</a></h3><img src="/first.jpg"></div></div>
		<div id="book_list"><div class="item"><div class="text"><h3><a href="/manga/second.2">Second</a></h3></div><img src="/second.jpg"><div class="chapter"><a href="/manga/second.2/c2">Chapter 2</a></div><div class="update_time">Dec-01-2026</div></div></div>
		"#,
		BASE_URL,
	)
	.unwrap();
	let new_page = Html::parse_with_url(
		r#"<div id="book_list"><div class="item"><div class="text"><h3><a href="/manga/third.3">Third</a></h3></div><img src="/third.jpg"></div></div>"#,
		BASE_URL,
	)
	.unwrap();
	let layout = home::parse(Some(&homepage), Some(&new_page)).unwrap();
	let rows: Vec<_> = layout
		.components
		.iter()
		.map(|component| {
			let kind = match component.value {
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(3),
					ref entries,
					..
				} if entries.len() == 1 => "ranked-3-deduped",
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaChapterList {
					page_size: Some(5), ..
				} => "latest-5",
				_ => "other",
			};
			(component.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		vec![
			("Hot Updates", "ranked-3-deduped"),
			("New Manga", "scroller"),
			("Latest Updates", "latest-5")
		]
	);
}

#[aidoku_test]
fn review_search_url_uses_current_site_contract() {
	assert_eq!(
		build_search_url(
			Some("one piece"),
			2,
			vec![FilterValue::Select {
				id: "search_by".into(),
				value: "author".into(),
			}],
		),
		format!("{BASE_URL}/page/2?search=one%20piece&search_by=author")
	);
	let url = build_search_url(
		None,
		3,
		vec![
			FilterValue::Sort {
				id: "order".into(),
				index: 3,
				ascending: false,
			},
			FilterValue::MultiSelect {
				id: "genre".into(),
				included: vec!["action".into(), "comedy".into()],
				excluded: vec!["adult".into()],
			},
			FilterValue::Select {
				id: "include_mode".into(),
				value: "or".into(),
			},
			FilterValue::MultiSelect {
				id: "status".into(),
				included: vec!["1".into(), "2".into()],
				excluded: vec![],
			},
			FilterValue::Select {
				id: "chapters".into(),
				value: "10".into(),
			},
		],
	);
	assert_eq!(
		url,
		format!(
			"{BASE_URL}/manga/page/3?filter=1&include=action_comedy&exclude=adult&include_mode=or&order=numc&status=1&status=2&chapters=10"
		)
	);
}

#[aidoku_test]
fn review_page_script_extracts_named_image_array() {
	let script = r#"initReader('data-src',thzq);var thzq=['https://i1.example/0.jpg','https://i1.example/1.jpg',];"#;
	assert_eq!(
		page_urls(script),
		vec![
			String::from("https://i1.example/0.jpg"),
			String::from("https://i1.example/1.jpg")
		]
	);
}
