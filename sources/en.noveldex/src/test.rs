use super::*;
use aidoku::{Chapter, HomeComponentValue, Manga, PageContent, alloc::Vec};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_novel_text() {
	let body = r#"1:{"xorEncryption":{"encryptedBase64":"$a","partialKeyHint":"abc","timestamp":123,"clientNonce":"xyz"}}
a:T30,DNulUf6TFPLUZJMOqBP5Y4VoRN7oU/9Rymq0gkVzP74MhOsu"#;
	assert_eq!(
		NovelDex.decode_chapter(body).unwrap(),
		"<p>AB</p><p>Second paragraph.</p>"
	);
	assert!(NovelDex.decode_chapter(&body.replace("$a", "$b")).is_err());
	assert!(
		NovelDex
			.decode_chapter(&body.replace("DNul", "@@@@"))
			.is_err()
	);
}

#[aidoku_test]
fn live_home() {
	let home = NovelDex.get_home(&NovelDex.params()).unwrap();
	check_home(home);
}

fn check_home(home: HomeLayout) {
	let rows = home.components;
	assert_eq!(
		rows.iter()
			.map(|c| c.title.as_deref().unwrap_or_default())
			.collect::<Vec<_>>(),
		[
			"Featured",
			"Popular Today",
			"Latest Novel Updates",
			"New Series",
			"Latest Comic Updates",
			"Top 10 in All"
		]
	);
	let HomeComponentValue::BigScroller { entries, .. } = &rows[0].value else {
		panic!()
	};
	assert!(
		entries
			.iter()
			.any(|m| m.description.is_some() && m.cover.is_some())
	);
	for i in [1, 3] {
		assert!(
			matches!(&rows[i].value, HomeComponentValue::Scroller { entries, .. } if !entries.is_empty())
		);
	}
	for i in [2, 4] {
		let HomeComponentValue::MangaChapterList {
			entries, page_size, ..
		} = &rows[i].value
		else {
			panic!()
		};
		assert_eq!(*page_size, Some(5));
		assert!(!entries.is_empty());
		for entry in entries {
			assert!(
				entry.chapter.chapter_number.is_some() && entry.chapter.date_uploaded.is_some()
			);
			assert_eq!(entry.manga.key.starts_with("novel/"), i == 2);
		}
	}
	assert!(
		matches!(&rows[5].value, HomeComponentValue::MangaList { ranking: true, page_size: Some(5), entries, .. } if entries.len() == 10)
	);
}

#[aidoku_test]
fn live_reader() {
	for (key, novel) in [
		(
			"novel/got-dropped-into-a-ghost-story-still-gotta-work",
			true,
		),
		("i-married-my-husbands-younger-brother", false),
	] {
		let pages = NovelDex
			.get_page_list(
				&NovelDex.params(),
				Manga {
					key: key.into(),
					..Default::default()
				},
				Chapter {
					key: "1".into(),
					..Default::default()
				},
			)
			.unwrap();
		assert!(!pages.is_empty());
		if novel {
			assert!(
				matches!(&pages[0].content, PageContent::Text(text) if text.len() > 1000 && text.contains("\n\n"))
			);
		} else {
			assert!(pages.iter().all(
				|p| matches!(&p.content, PageContent::Url(url, _) if url.starts_with("https://"))
			));
		}
	}
}

#[aidoku_test]
fn review_home() {
	let mut body = String::from(
		r#"<script>self.__next_f.push([1,"1:{\"title\":\"Title\",\"slug\":\"sample\",\"type\":\"WEB_NOVEL\",\"description\":\"A description\",\"coverImage\":\"/image.webp\"}\n"])</script>
 <section><h2>New Series</h2><a href="/series/novel/sample?ref=homepage_new"><h3>Title</h3></a></section>
 <section><h2>Featured</h2><a href="/series/novel/sample?ref=homepage_featured"></a></section>
 <section><h2>Popular Today</h2><a href="/series/novel/sample?ref=homepage_popular"></a></section>
 <section><h2>Latest Comic Updates</h2><a href="/series/comic/book?ref=homepage_latest"><h3>Book</h3></a><a href="/series/comic/book/chapter/2"><span data-chapter-row-time>2h</span></a></section>
 <section><h2>Latest Novel Updates</h2><a href="/series/novel/sample?ref=homepage_latest"></a><a href="/series/novel/sample/chapter/3"><span data-chapter-row-time>1d</span></a></section>
 <section><h2>Top 10 in All</h2>"#,
	);
	for i in 1..=10 {
		body.push_str(&format!(
			r#"<a href="/series/comic/book-{i}?ref=homepage_most_popular"><h3>Book {i}</h3></a>"#
		));
	}
	body.push_str("</section>");
	let home = NovelDex.parse_home(&NovelDex.params(), &body).unwrap();
	check_home(home);
}

#[aidoku_test]
fn review_links_and_labels() {
	use aidoku::{
		DeepLinkResult,
		imports::defaults::{DefaultValue, defaults_set},
	};
	let params = NovelDex.params();
	let url = format!("{BASE_URL}/series/novel/test/chapter/2?ref=homepage_latest");
	assert!(matches!(
	NovelDex.handle_deep_link(&params, url).unwrap(),
	Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == "novel/test" && key == "2"
	));
	let body = r#"<script>self.__next_f.push([1,"1:{}\n"])</script><section><h2>Featured</h2><a href="/series/novel/test?ref=homepage_featured"><h3>Book</h3></a></section>"#;
	for (label, title) in [(true, "Book (Novel)"), (false, "Book")] {
		defaults_set("labelNovels", DefaultValue::Bool(label));
		let home = NovelDex.parse_home(&params, body).unwrap();
		let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
			panic!()
		};
		assert_eq!(entries[0].title, title);
		assert_eq!(entries[0].key, "novel/test");
	}
	defaults_set("labelNovels", DefaultValue::Bool(true));
	let home = NovelDex
		.parse_home(&params, &body.replace("Book", "Book (Novel)"))
		.unwrap();
	let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
		panic!()
	};
	assert_eq!(entries[0].title, "Book (Novel)");
}

#[aidoku_test]
fn live_details_and_chapters() {
	let params = NovelDex.params();
	for (details, chapters) in [(true, false), (false, true), (true, true)] {
		let manga = NovelDex
			.get_manga_update(
				&params,
				Manga {
					key: "novel/got-dropped-into-a-ghost-story-still-gotta-work".into(),
					..Default::default()
				},
				details,
				chapters,
			)
			.unwrap();
		if details {
			assert!(manga.title.ends_with(" (Novel)") && manga.cover.is_some());
		}
		assert_eq!(manga.chapters.is_some(), chapters);
		if let Some(list) = manga.chapters {
			assert!(list.len() >= 300 && list.iter().all(|c| !c.locked));
		}
	}
}

#[aidoku_test]
fn live_search() {
	use aidoku::{FilterKind, FilterValue, alloc::vec};
	let params = NovelDex.params();
	let filters = NovelDex.get_dynamic_filters(&params).unwrap();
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
		let result = NovelDex
			.get_search_manga_list(
				&params,
				None,
				page,
				vec![
					FilterValue::Sort {
						id: "sort".into(),
						index: 2,
						ascending: false,
					},
					FilterValue::MultiSelect {
						id: "type".into(),
						included: vec!["Web Novel".into()],
						excluded: vec![],
					},
				],
			)
			.unwrap();
		assert!(result.has_next_page && !result.entries.is_empty());
		assert!(result.entries.iter().all(|m| m.key.starts_with("novel/")));
		assert_ne!(first, result.entries[0].key);
		first = result.entries[0].key.clone();
	}
	assert!(
		NovelDex
			.get_search_manga_list(&params, Some("zzzxxyyzzxyz".into()), 1, vec![])
			.unwrap()
			.entries
			.is_empty()
	);
}
