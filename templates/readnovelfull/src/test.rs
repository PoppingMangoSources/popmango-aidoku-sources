use super::*;
use aidoku::alloc::string::ToString;
use aidoku_test::aidoku_test;

extern crate alloc;
use helpers::{chapter_name, link_keys, list_url};

fn params(novel_path: &'static str, html_pages: bool, page_paths: bool) -> Params {
	Params {
		base_url: "https://example.com".into(),
		novel_path,
		html_pages,
		page_paths,
		theme: Theme::FreeWebNovel,
		chapters: Chapters::Paged,
		search: Search::Separate("list"),
		covers: None,
	}
}

fn keys(slug: &str, chapter: Option<&str>) -> Option<(String, Option<String>)> {
	Some((slug.into(), chapter.map(Into::into)))
}

#[aidoku_test]
fn review_link_keys() {
	let novel = params("/novel/", false, true);
	assert_eq!(
		link_keys(&novel, "https://example.com/novel/a-slug/"),
		keys("a-slug", None)
	);
	assert_eq!(
		link_keys(&novel, "https://example.com/novel/a-slug/chapter-3?x=1#top"),
		keys("a-slug", Some("chapter-3"))
	);
	assert_eq!(
		link_keys(&novel, "https://example.com/sort/most-popular"),
		None
	);
	assert_eq!(link_keys(&novel, "https://example.com/novel/a/b/c"), None);

	let html = params("/", true, false);
	assert_eq!(
		link_keys(&html, "https://example.com/a-slug.html"),
		keys("a-slug", None)
	);
	assert_eq!(
		link_keys(&html, "https://example.com/a-slug/chapter-01-start.html"),
		keys("a-slug", Some("chapter-01-start"))
	);
	assert_eq!(link_keys(&html, "https://example.com/hot-novel"), None);
	assert_eq!(link_keys(&html, "https://other.com/a-slug.html"), None);
}

#[aidoku_test]
fn review_list_url() {
	let paths = params("/novel/", false, true);
	let queries = params("/", true, false);
	assert_eq!(
		list_url(&paths, "sort/hot", 1),
		"https://example.com/sort/hot"
	);
	assert_eq!(
		list_url(&paths, "sort/hot", 3),
		"https://example.com/sort/hot/3"
	);
	assert_eq!(
		list_url(&queries, "hot", 3),
		"https://example.com/hot?page=3"
	);
}

#[aidoku_test]
fn review_chapter_name() {
	let split = |name| chapter_name(name);
	assert_eq!(
		split("Chapter 01 - Snow Wind Continent"),
		(Some(1.0), Some("Snow Wind Continent".to_string()))
	);
	assert_eq!(
		split("Chapter 12: A Title"),
		(Some(12.0), Some("A Title".into()))
	);
	assert_eq!(split("Chapter 7.5"), (Some(7.5), None));
	assert_eq!(split("Prologue"), (None, Some("Prologue".into())));
	assert_eq!(
		split("Chapters of Fate"),
		(None, Some("Chapters of Fate".into()))
	);
	assert_eq!(split(""), (None, None));
}

fn describe(params: &Params, html: &str) -> Vec<(Option<String>, &'static str, Option<String>)> {
	let html = aidoku::imports::html::Html::parse(html).unwrap();
	home::parse(params, &html)
		.into_iter()
		.map(|component| {
			let (kind, listing) = match component.value {
				aidoku::HomeComponentValue::Scroller { listing, .. } => ("scroller", listing),
				aidoku::HomeComponentValue::MangaChapterList { listing, .. } => {
					("chapters", listing)
				}
				_ => ("other", None),
			};
			(component.title, kind, listing.map(|listing| listing.id))
		})
		.collect()
}

fn shelf(title: &str, list: &str, novel: &str) -> String {
	alloc::format!(
		r#"<div class="m-newest"><div class="g-tit"><h3 class="tit"><span class="glyphicon"></span> {title}</h3><a class="more" href="https://example.com/{list}">See more</a></div><div class="home-shelf-grid"><div class="li"><div class="pic"><img src="https://example.com/1ss.jpg"></div><h3 class="tit"><a href="https://example.com/novel/{novel}">{novel}</a></h3></div></div></div>"#
	)
}

// The hot picks, Latest Release Novels as chapters, then the shelves, in the site's order.
#[aidoku_test]
fn review_styled_home_layout() {
	let html = alloc::format!(
		r#"<div class="home-recommendations"><div class="li"><div class="pic"><img src="https://example.com/2ss.jpg"></div><h3 class="tit"><a href="https://example.com/novel/hot">Hot</a></h3></div></div>
		<div class="m-newest"><div class="g-tit"><h3 class="tit">Latest Release Novels</h3><a class="more" href="https://example.com/sort/latest-release">See more</a></div><ul class="home-release-list"><li><div class="home-release-pic"><img src="https://example.com/3ss.jpg"></div><a class="home-release-title" href="https://example.com/novel/new">New</a><div class="home-release-chapter"><a href="https://example.com/novel/new/chapter-3"><span class="chapter-full">Chapter 3: Three</span></a></div></li></ul></div>
		{}{}"#,
		shelf("Latest Novels", "sort/latest-novel", "fresh"),
		shelf("Completed Novels", "sort/completed-novel", "done"),
	);
	let named = |title: &str, kind, list: &str| (Some(title.into()), kind, Some(list.into()));
	assert_eq!(
		describe(&params("/novel/", false, true), &html),
		[
			(None, "scroller", None),
			named("Latest Release Novels", "chapters", "sort/latest-release"),
			named("Latest Novels", "scroller", "sort/latest-novel"),
			named("Completed Novels", "scroller", "sort/completed-novel"),
		]
	);
}

#[aidoku_test]
fn review_original_home_layout() {
	let section = |title: &str, list: &str| {
		alloc::format!(
			r#"<div><div class="header-list"><h2><a href="https://example.com/{list}">{title}</a></h2></div><a href="https://example.com/book/a-novel" title="A Novel"><img src="https://example.com/a.jpg"></a></div>"#
		)
	};
	let html = [
		section("Hot Novel", "sort/hot"),
		section("Latest Release", "sort/updates"),
		section("Novel Completed", "sort/complete"),
	]
	.concat();
	let params = Params {
		theme: Theme::ReadNovelFull,
		..params("/book/", false, true)
	};
	let named = |title: &str, list: &str| (Some(title.into()), "scroller", Some(list.into()));
	assert_eq!(
		describe(&params, &html),
		[
			named("Hot Novel", "sort/hot"),
			named("Latest Release", "sort/updates"),
			named("Novel Completed", "sort/complete"),
		]
	);
}

// Underline, strikethrough and dash scene breaks the site writes into chapters.
#[aidoku_test]
fn review_chapter_markdown() {
	let html = aidoku::imports::html::Html::parse(
		r#"<div id="article"><p>One <u>under</u> <s>gone</s> <del>cut</del> 1-2</p><p>-----</p><center>Fin</center></div>"#,
	)
	.unwrap();
	let content = html.select_first("#article").unwrap();
	assert_eq!(
		markdown::parse(&content),
		"One __under__ ~~gone~~ ~~cut~~ 1-2\n\n---\n\nFin"
	);
}
