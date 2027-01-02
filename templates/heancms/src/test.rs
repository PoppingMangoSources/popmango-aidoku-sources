#![expect(clippy::unwrap_used)]

use crate::{
	Feed, HeanCms, Impl, Layout, Params,
	helpers::{adult_path, credits, description, text_page},
	home::{Answers, components, page_sections},
	models::{Series, SeriesChapter},
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, HomeComponent, HomeComponentValue,
	LinkValue, MangaStatus, PageContent, Source, Viewer,
	alloc::{String, Vec, string::ToString},
	imports::defaults::{DefaultValue, defaults_set},
	prelude::*,
	serde::de::DeserializeOwned,
};
use aidoku_test::aidoku_test;
use serde_json::{Value, json};

struct Site;

impl Impl for Site {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: "https://site.example",
			api_url: "https://api.site.example",
			sorts: &[("latest", "desc")],
			home_rows: &[
				(None, Layout::Banners, Feed::Page(None, &["banners"])),
				(
					Some("Featured"),
					Layout::BigScroller,
					Feed::Page(None, &["series"]),
				),
				(
					Some("Popular Today"),
					Layout::Scroller(None),
					Feed::Page(Some("Popular Today"), &["all"]),
				),
				(
					Some("Latest Updates"),
					Layout::Updates("latest"),
					Feed::Page(Some("Latest Updates"), &["comics", "novels"]),
				),
				(
					Some("Most Followers"),
					Layout::Scroller(Some("followers")),
					Feed::Page(Some("Most Followers"), &["series"]),
				),
				(
					Some("Top"),
					Layout::Ranking,
					Feed::Api("/rankings", Some("/weekly")),
				),
				(
					Some("Gone"),
					Layout::Scroller(None),
					Feed::Api("/gone", None),
				),
			],
			adult_tags: Some("341,352"),
			..Default::default()
		}
	}
}

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn from<T: DeserializeOwned>(value: Value) -> T {
	serde_json::from_value(value).unwrap()
}

fn series(title: &str, kind: &str) -> Value {
	json!({
		"title": title,
		"series_slug": title.to_lowercase(),
		"series_type": kind,
		"thumbnail": "https://media.example/cover one.png",
		"status": "Ongoing",
	})
}

// A page as the sites stream it: a text row that touches the next row, a description that points
// at it, titles with an emoji, and sections without one
fn flight() -> String {
	let mut novel = series("Novel", "Novel");
	novel["latest"] = "2027-01-02T10:00:00.000Z".into();
	novel["free_chapters"] = json!([{ "chapter_slug": "chapter-4", "chapter_name": "Chapter 4",
		"created_at": "2027-01-02T10:00:00.000Z" }]);
	let mut comic = series("Comic", "Comic");
	comic["latest"] = "2027-01-01T10:00:00.000Z".into();
	comic["free_chapters"] = json!([{ "chapter_slug": "chapter-8", "chapter_name": "Chapter 8",
		"index": "8.0", "created_at": "2027-01-01T10:00:00.000Z" }]);
	comic["paid_chapters"] = json!([{ "chapter_slug": "chapter-9", "chapter_name": "Chapter 9",
		"created_at": "2027-01-01T10:00:00.000Z" }]);
	let mut hero = series("Hero", "Comic");
	hero["description"] = "$4e".into();
	hero["tags"] = json!([{ "name": "Romance" }, { "name": "Action" }]);
	let banner = json!({ "banner": "https://media.example/banner.png",
		"series": { "title": "Hero", "series_slug": "hero", "series_type": "Comic" } });
	let mut hidden = banner.clone();
	hidden["is_hidden"] = true.into();
	let text = "A *first* line:\nand a second";
	let rows = [
		json!(["$", "main", null, { "banners": [hidden, banner] }]),
		json!(["$", "$L12", null, { "series": [hero, series("Adult", "Comic")] }]),
		json!(["$", "$L13", null, { "title": "Popular Today",
			"all": [series("Comic", "Comic"), series("Adult", "Comic")], "comics": [], "novels": [] }]),
		json!(["$", "$L14", null, { "title": "Latest Updates", "comics": [comic], "novels": [novel] }]),
		json!(["$", "$L15", null, { "section": { "title": "Most Followers ❤️" },
			"series": [series("Novel", "Novel")] }]),
	];
	let mut flight = format!("1:\"$Sreact.fragment\"\n4e:T{:x},{text}", text.len());
	for (index, row) in rows.iter().enumerate() {
		flight.push_str(&format!("{index:x}:{row}\n"));
	}
	flight
}

fn home(hidden: &[String]) -> Vec<HomeComponent> {
	let params = Site.params();
	let mut answers = Answers::new();
	answers.insert("/".into(), page_sections(&params, &flight()));
	answers.insert(
		"/rankings".into(),
		json!({ "weekly": [series("Comic", "Comic")] }),
	);
	let mut failure = None;
	let components = components(&params, &answers, hidden, &mut failure);
	// The row whose request failed
	assert!(failure.is_some());
	components
}

#[aidoku_test]
fn review_home_rows() {
	switch("labelNovels", true);
	switch("showLocked", false);
	let rows = home(&["adult".into()]);
	let titles: Vec<Option<&str>> = rows.iter().map(|row| row.title.as_deref()).collect();
	assert_eq!(
		titles,
		[
			None,
			Some("Featured"),
			Some("Popular Today"),
			Some("Latest Updates"),
			Some("Most Followers"),
			Some("Top"),
		]
	);
	let HomeComponentValue::ImageScroller { links, .. } = &rows[0].value else {
		panic!("no banners");
	};
	assert_eq!(links.len(), 1);
	assert_eq!(
		links[0].image_url.as_deref(),
		Some("https://media.example/banner.png")
	);
	assert!(matches!(&links[0].value, Some(LinkValue::Manga(manga)) if manga.key == "hero"));
	let HomeComponentValue::BigScroller { entries, .. } = &rows[1].value else {
		panic!("no big scroller");
	};
	assert_eq!(entries.len(), 1);
	assert_eq!(
		entries[0].description.as_deref(),
		Some("A *first* line:\nand a second")
	);
	assert_eq!(entries[0].tags.as_deref().unwrap(), ["Action", "Romance"]);
	let untagged = from::<Series>(series("Tale", "Comic")).featured(&Site.params(), true);
	assert_eq!(untagged.tags.unwrap(), ["Comic"]);
	let HomeComponentValue::Scroller { entries, listing } = &rows[4].value else {
		panic!("no scroller");
	};
	assert_eq!(entries[0].title, "Novel (Novel)");
	assert!(entries[0].subtitle.is_none());
	assert_eq!(listing.as_ref().unwrap().id, "followers");
	assert!(matches!(
		&rows[5].value,
		HomeComponentValue::MangaList {
			ranking: true,
			page_size: Some(4),
			..
		}
	));
	assert_eq!(cards(&rows[2]), ["comic"]);
	assert_eq!(cards(&home(&[])[2]), ["comic", "adult"]);
}

fn cards(row: &HomeComponent) -> Vec<String> {
	let HomeComponentValue::Scroller { entries, .. } = &row.value else {
		panic!("no scroller");
	};
	entries
		.iter()
		.map(|link| link.title.to_lowercase())
		.collect()
}

#[aidoku_test]
fn review_updates_are_newest_first_and_follow_the_locked_setting() {
	let updates = || -> Vec<(String, String, Option<f32>, bool)> {
		home(&[])
			.into_iter()
			.find_map(|row| match row.value {
				HomeComponentValue::MangaChapterList { entries, .. } => Some(entries),
				_ => None,
			})
			.unwrap()
			.into_iter()
			.map(|entry| {
				let chapter = entry.chapter;
				(
					entry.manga.key,
					chapter.key,
					chapter.chapter_number,
					chapter.locked,
				)
			})
			.collect()
	};
	let novel = ("novel".into(), "chapter-4".into(), Some(4.0), false);
	switch("showLocked", false);
	assert_eq!(
		updates(),
		[
			novel.clone(),
			("comic".into(), "chapter-8".into(), Some(8.0), false)
		]
	);
	switch("showLocked", true);
	assert_eq!(
		updates(),
		[novel, ("comic".into(), "chapter-9".into(), Some(9.0), true)]
	);
	switch("showLocked", false);
}

#[aidoku_test]
fn review_adult_setting() {
	let mut params = Site.params();
	switch("showAdult", false);
	assert_eq!(
		adult_path(&params).as_deref(),
		Some("/query?tags_ids=%5B341%2C352%5D&match=or&perPage=60")
	);
	switch("showAdult", true);
	assert!(adult_path(&params).is_none());
	switch("showAdult", false);
	params.adult_tags = None;
	assert!(adult_path(&params).is_none());
}

#[aidoku_test]
fn review_cards() {
	let mut params = Site.params();
	let card = |params: &Params, title, kind, label| {
		from::<Series>(series(title, kind)).card(params, label)
	};
	let novel = card(&params, "Tale", "Novel", true);
	assert_eq!(novel.title, "Tale (Novel)");
	assert_eq!(novel.status, MangaStatus::Ongoing);
	assert_eq!(novel.content_rating, ContentRating::Unknown);
	assert_eq!(
		novel.cover.as_deref(),
		Some("https://media.example/cover one.png")
	);
	assert!(novel.tags.is_none() && novel.url.is_none() && novel.description.is_none());
	assert_eq!(
		card(&params, "Tale (Novel)", "Novel", true).title,
		"Tale (Novel)"
	);
	assert_eq!(card(&params, "Tale", "Novel", false).title, "Tale");
	assert_eq!(card(&params, "Tale", "Comic", true).title, "Tale");
	params.resize_covers = true;
	params.content_rating = Some(ContentRating::NSFW);
	let comic = card(&params, "Tale", "Comic", true);
	assert_eq!(
		comic.cover.as_deref(),
		Some(
			"https://site.example/_next/image?url=https%3A%2F%2Fmedia.example%2Fcover%20one.png&w=384&q=75"
		)
	);
	assert_eq!(comic.content_rating, ContentRating::NSFW);
}

#[aidoku_test]
fn review_details() {
	let params = Site.params();
	let mut value = series("Tale", "Comic");
	value["status"] = "Dropped".into();
	value["description"] = "<p>One</p><p>Two<br>Three</p>".into();
	value["authors"] = json!([{ "name": "Ana" }, { "name": "Bo" }]);
	value["tags"] = json!([{ "name": "Mature" }, { "name": "Action" }, { "name": "Action" }]);
	let manga = from::<Series>(value.clone()).into_details(&params);
	assert_eq!(manga.tags.unwrap(), ["Action", "Mature"]);
	assert_eq!(manga.authors.unwrap(), ["Ana", "Bo"]);
	assert_eq!(manga.description.as_deref(), Some("One\n\nTwo\n\nThree"));
	assert_eq!(manga.status, MangaStatus::Cancelled);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_eq!(
		manga.url.as_deref(),
		Some("https://site.example/series/tale")
	);

	value["authors"] = Value::Null;
	value["author"] = "Ana / Bo, Cy & Ana".into();
	for (tag, rating) in [
		("R-18", ContentRating::NSFW),
		("Smut", ContentRating::NSFW),
		("Action", ContentRating::Safe),
	] {
		value["tags"] = json!([{ "name": "Mystery" }, { "name": tag }]);
		let manga = from::<Series>(value.clone()).into_details(&params);
		assert_eq!(manga.content_rating, rating);
		assert_eq!(manga.authors.unwrap(), ["Ana", "Bo", "Cy"]);
	}
	assert!(credits(" - ").is_empty());
}

#[aidoku_test]
fn review_descriptions() {
	assert_eq!(
		description("It was *after* this.\n\n---\n\nOne\nTwo").as_deref(),
		Some("It was *after* this.  \n  \n---  \n  \nOne  \nTwo")
	);
	for empty in ["", " ", "-", "<p></p>"] {
		assert!(description(empty).is_none());
	}
}

#[aidoku_test]
fn review_chapter_names() {
	let chapter = |name: &str, title: Value, index: Value| -> (Option<String>, Option<f32>) {
		let chapter = Chapter::from(from::<SeriesChapter>(json!({
			"chapter_slug": "slug", "chapter_name": name, "chapter_title": title, "index": index,
			"price": 0, "created_at": "2027-01-01T21:18:00.055Z",
		})));
		(chapter.title, chapter.chapter_number)
	};
	let named = |title: &str| Some(title.to_string());
	assert_eq!(
		chapter("Chapter 10", json!(null), json!("10.0")),
		(None, Some(10.0))
	);
	assert_eq!(
		chapter("Chapter  4", json!("Priest (3)"), json!("4.0")),
		(named("Priest (3)"), Some(4.0))
	);
	assert_eq!(
		chapter("Chapter 186 - END", json!("Return"), json!("186.0")),
		(named("END - Return"), Some(186.0))
	);
	assert_eq!(
		chapter("First Arc Epilogue", json!(""), json!(37.5)),
		(named("First Arc Epilogue"), Some(37.5))
	);
	// Lists without an index
	assert_eq!(
		chapter("\tChapter 87.5 ", json!("Review"), json!(null)),
		(named("Review"), Some(87.5))
	);
	assert_eq!(
		chapter("Chapter 20 [Hiatus]", json!(null), json!(null)),
		(named("[Hiatus]"), Some(20.0))
	);
	assert_eq!(
		chapter("Chapter 20 - END", json!("END"), json!(null)),
		(named("END"), Some(20.0))
	);
	assert_eq!(
		chapter("Season 2", json!(null), json!(null)),
		(named("Season 2"), None)
	);
}

#[aidoku_test]
fn review_text() {
	let text = |html: &str| match text_page(html).unwrap().pop().unwrap().content {
		PageContent::Text(text) => text,
		_ => panic!("no text"),
	};
	assert_eq!(
		text(
			r##"<p><strong>Discord: </strong><a href="https://dsc.gg/x">here</a></p><p></p><p>* * *</p><p>A dog.<sup class="fn-ref"><a href="#fn-1">1</a></sup></p><blockquote><p>One</p><p><em>Two</em></p></blockquote><hr><section class="footnotes"><ol><li id="fn-1">The <b>note</b>.</li><li>Next</li></ol></section>"##
		),
		"**Discord:** here\n\n\\* \\* \\*\n\nA dog.\\[1\\]\n\n> One\n>\n> *Two*\n\n---\n\n1\\. The **note**.\n\n2\\. Next"
	);
	assert_eq!(
		text("<p>Before</p><img src=\"https://media.example/a.png\" alt=\"x\"><p>After</p>"),
		"Before\n\n![](https://media.example/a.png)\n\nAfter"
	);
	assert_eq!(
		text(
			r#"<p data-reader-note="true">Support us.</p><p data-reader-line="true">"Ow!"</p><div role="separator">***</div><p>Before.</p>"#
		),
		"Support us.\n\n\"Ow!\"\n\n\\*\\*\\*\n\nBefore."
	);
	assert!(text_page("").is_err() && text_page("<p> </p>").is_err());
}

#[aidoku_test]
fn review_deep_links() {
	let link = |path: &str| {
		HeanCms::<Site>::new()
			.handle_deep_link(format!("https://site.example{path}"))
			.unwrap()
	};
	let manga = Some(DeepLinkResult::Manga { key: "tale".into() });
	let chapter = Some(DeepLinkResult::Chapter {
		manga_key: "tale".into(),
		key: "chapter-1".into(),
	});
	for path in [
		"/series/tale",
		"/series/tale/?ref=home#top",
		"/series/novels/tale",
	] {
		assert_eq!(link(path), manga);
	}
	for path in ["/series/tale/chapter-1", "/series/novels/tale/chapter-1/"] {
		assert_eq!(link(path), chapter);
	}
	for path in ["/series/", "/series/novels/", "/collections/tale"] {
		assert_eq!(link(path), None);
	}
}
