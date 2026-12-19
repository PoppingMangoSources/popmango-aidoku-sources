use super::*;
use aidoku::{
	Chapter, DeepLinkResult, FilterKind, FilterValue, HomeComponentValue, Manga, PageContent,
	Viewer,
	alloc::{String, Vec, vec},
};
use aidoku_test::aidoku_test;

fn check_home(home: HomeLayout) {
	let rows = home.components;
	assert_eq!(
		rows.iter()
			.map(|row| row.title.as_deref().unwrap_or_default())
			.collect::<Vec<_>>(),
		[
			"Featured",
			"Popular Today",
			"Latest Comic Updates",
			"New Comics",
			"Editor's Pick",
			"Top 10 Comics",
		]
	);
	for index in [0, 4] {
		let HomeComponentValue::BigScroller { entries, .. } = &rows[index].value else {
			panic!()
		};
		assert!(entries.iter().any(|manga| manga.description.is_some()
			&& manga.cover.is_some()
			&& manga.tags.as_ref().is_some_and(|t| !t.is_empty())));
	}
	for index in [1, 3] {
		assert!(
			matches!(&rows[index].value, HomeComponentValue::Scroller { entries, .. } if !entries.is_empty())
		);
	}
	let HomeComponentValue::MangaChapterList {
		entries, page_size, ..
	} = &rows[2].value
	else {
		panic!()
	};
	assert_eq!(*page_size, Some(5));
	assert!(!entries.is_empty());
	for entry in entries {
		assert!(entry.chapter.date_uploaded.is_some() && entry.chapter.chapter_number.is_some());
		assert!(!entry.chapter.locked);
	}
	assert!(
		matches!(&rows[5].value, HomeComponentValue::MangaList { ranking: true, page_size: Some(4), entries, .. } if entries.len() == 10)
	);
}

#[aidoku_test]
fn review_home() {
	let mut body = String::from(
		r#"<script>self.__next_f.push([1,"1:{\"initialSlides\":[{\"slug\":\"hero\",\"title\":\"Hero\",\"coverImage\":\"/a.webp\",\"description\":\"First\",\"genres\":[\"Action\"]}]}\n2:{\"series\":[{\"slug\":\"pick\",\"title\":\"Pick\",\"coverImage\":\"/b.webp\",\"description\":\"Second\",\"viewCount\":10,\"genres\":[\"Drama\"]}]}\n"])</script>
 <section><h2>New Comics</h2><a href="/series/comic/new?ref=homepage_new"><h3>New</h3></a></section>
 <section><h2>Editor's Pick</h2><div data-stack-frame><a href="/series/comic/pick?ref=homepage_featured"></a></div></section>
 <section><h2>Popular Today</h2><a href="/series/comic/pop?ref=homepage_popular"><h3>Popular</h3></a></section>
 <section><h2>Latest Comic Updates</h2><a href="/series/comic/book?ref=homepage_latest"><h3>Book</h3></a>
 <a href="/series/comic/book/chapter/4"><span data-chapter-row-time>3h</span></a></section>
 <section><h2>Top 10 Comics</h2>"#,
	);
	for i in 1..=10 {
		body.push_str(&format!(
			r#"<a href="/series/comic/book-{i}?ref=homepage_most_popular"><h3>Book {i}</h3></a>"#
		));
	}
	body.push_str("</section>");
	check_home(
		DesireScans
			.parse_home(&DesireScans.params(), &body)
			.unwrap(),
	);
}

#[aidoku_test]
fn live_home() {
	check_home(DesireScans.get_home(&DesireScans.params()).unwrap());
}

#[aidoku_test]
fn review_links() {
	let params = DesireScans.params();
	let link = DesireScans
		.handle_deep_link(
			&params,
			format!("{BASE_URL}/series/comic/sample/chapter/3.5?ref=homepage_latest"),
		)
		.unwrap();
	assert!(
		matches!(link, Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == "sample" && key == "3.5")
	);
	assert!(
		DesireScans
			.handle_deep_link(&params, format!("{BASE_URL}/series/comic/"))
			.unwrap()
			.is_none()
	);
}

#[aidoku_test]
fn live_reader_and_updates() {
	let params = DesireScans.params();
	let manga = || Manga {
		key: "dear-zero".into(),
		..Default::default()
	};
	for (details, chapters) in [(true, false), (false, true), (true, true)] {
		let result = DesireScans
			.get_manga_update(&params, manga(), details, chapters)
			.unwrap();
		if details {
			assert!(result.title.contains("Dear Zero") && result.cover.is_some());
			assert_eq!(result.viewer, Viewer::Webtoon);
		}
		assert_eq!(result.chapters.is_some(), chapters);
		if let Some(list) = result.chapters {
			assert!(!list.is_empty() && list.iter().all(|c| !c.locked));
		}
	}
	let pages = DesireScans
		.get_page_list(
			&params,
			manga(),
			Chapter {
				key: "1".into(),
				..Default::default()
			},
		)
		.unwrap();
	assert!(
		pages.len() > 1
			&& pages.iter().all(
				|page| matches!(&page.content, PageContent::Url(url, _) if url.starts_with("https://"))
			)
	);
}

#[aidoku_test]
fn live_search() {
	let params = DesireScans.params();
	let filters = DesireScans.get_dynamic_filters(&params).unwrap();
	assert_eq!(filters.len(), 2);
	assert!(filters.iter().all(|f| matches!(
		f.kind,
		FilterKind::MultiSelect {
			can_exclude: true,
			..
		}
	)));
	let mut first = String::new();
	for page in 1..=2 {
		let result = DesireScans
			.get_search_manga_list(
				&params,
				None,
				page,
				vec![FilterValue::Sort {
					id: "sort".into(),
					index: 2,
					ascending: false,
				}],
			)
			.unwrap();
		assert!(result.has_next_page && !result.entries.is_empty());
		assert_ne!(first, result.entries[0].key);
		first = result.entries[0].key.clone();
	}
	let result = DesireScans
		.get_search_manga_list(&params, Some("dear zero".into()), 1, vec![])
		.unwrap();
	assert!(result.entries.iter().any(|m| m.key == "dear-zero"));
	assert!(
		DesireScans
			.get_search_manga_list(&params, Some("zzzxxyyzzxyz".into()), 1, vec![])
			.unwrap()
			.entries
			.is_empty()
	);
}
