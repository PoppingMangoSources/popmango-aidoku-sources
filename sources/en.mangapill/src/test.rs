#![expect(clippy::unwrap_used)]

use super::{BASE_URL, MangaPill, build_search_url, chapter_manga_key, home};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, FilterValue, HomeComponentValue,
	alloc::{Vec, format, vec},
	imports::html::Html,
};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_home_matches_requested_order_and_layout() {
	let homepage = Html::parse_with_url(
		r#"
		<div class="featured-grid"><div><a href="/manga/1/first"><img data-src="/first.jpg"></a><div class="line-clamp-2">First</div></div></div>
		<h4>New Chapters</h4><div><div><a href="/chapters/1-100/first-chapter-1"><div>#1</div><img data-src="/first.jpg"></a><a href="/manga/1/first"><div class="line-clamp-2">First</div></a><time-ago datetime="2026-12-01T00:00:00Z"></time-ago></div></div>
		<div><h4>Trending Mangas</h4><div class="grid"><div><a href="/manga/2/second"><img data-src="/second.jpg"></a><div class="line-clamp-2">Second</div></div></div></div>
		"#,
		BASE_URL,
	)
	.unwrap();
	let new_page = Html::parse_with_url(
		r#"<div class="grid"><div><a href="/manga/3/third"><img data-src="/third.jpg"></a><div class="line-clamp-2">Third</div></div></div>"#,
		BASE_URL,
	)
	.unwrap();
	let layout = home::parse(Some(&homepage), Some(&new_page)).unwrap();
	let rows: Vec<_> = layout
		.components
		.iter()
		.map(|component| {
			let kind = match component.value {
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaChapterList {
					page_size: Some(5), ..
				} => "latest-5",
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(5),
					..
				} => "ranked-5",
				_ => "other",
			};
			(component.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		vec![
			("Featured Chapters", "scroller"),
			("New Chapters", "latest-5"),
			("Recently Added Mangas", "scroller"),
			("Trending Mangas", "ranked-5")
		]
	);
}

#[aidoku_test]
fn review_search_url_uses_current_site_filters() {
	let url = build_search_url(
		None,
		2,
		vec![
			FilterValue::Select {
				id: "type".into(),
				value: "manhua".into(),
			},
			FilterValue::Select {
				id: "status".into(),
				value: "finished".into(),
			},
			FilterValue::MultiSelect {
				id: "genre".into(),
				included: vec!["Action".into(), "Tragedy".into()],
				excluded: vec![],
			},
		],
	);
	assert_eq!(
		url,
		format!("{BASE_URL}/search?page=2&type=manhua&status=finished&genre=Action&genre=Tragedy")
	);
	assert_eq!(
		build_search_url(Some("one piece"), 1, vec![]),
		format!("{BASE_URL}/search?page=1&q=one%20piece")
	);
}

#[aidoku_test]
fn review_chapter_deep_link_preserves_stable_keys() {
	let key = "/chapters/7529-10138000/kagurabachi-chapter-138";
	assert_eq!(
		chapter_manga_key(key).as_deref(),
		Some("/manga/7529/kagurabachi")
	);
	assert_eq!(
		MangaPill
			.handle_deep_link(format!("{BASE_URL}{key}"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/7529/kagurabachi".into(),
			key: key.into()
		})
	);
}
