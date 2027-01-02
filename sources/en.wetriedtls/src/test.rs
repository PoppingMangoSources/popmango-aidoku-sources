use crate::{
	API_URL, BASE_URL, WeTriedTls,
	home::{self, Feeds},
	markdown,
	models::{Collection, Paginated, Rankings, Series, SeriesChapter},
	reader::Tiles,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Listing, ListingProvider, Manga, MangaPageResult, MangaStatus, PageContent, Result, Source,
	Viewer,
	alloc::{String, Vec, string::ToString, vec},
	imports::{
		canvas::ImageRef,
		defaults::{DefaultValue, defaults_set},
		html::Html,
		net::Request,
	},
	prelude::*,
	serde::de::DeserializeOwned,
};
use aidoku_test::aidoku_test;
use serde_json::{Value, json};

const NOVEL: &str = "nano-machine";
const COMIC: &str = "a-knight-who-eternally-regresses-195";
// Sells its newest chapters early
const EARLY: &str = "the-medieval-heretic-king-is-too-good-at-developing";

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn from<T: DeserializeOwned>(value: Value) -> T {
	serde_json::from_value(value).expect("json")
}

fn series(title: &str, kind: &str) -> Value {
	json!({
		"title": title,
		"series_slug": title.to_lowercase(),
		"series_type": kind,
		"thumbnail": "https://media.example/cover one.png",
		"status": "Ongoing",
		"chapters": [
			{ "chapter_slug": "chapter-9", "chapter_name": "Chapter 9", "chapter_title": null,
				"index": 9, "price": 10, "available_at": "2027-01-02T11:35:00.043Z" },
			{ "chapter_slug": "chapter-4", "chapter_name": "Chapter 4", "chapter_title": "Found",
				"index": 4, "price": 0, "available_at": "2027-01-01T11:35:00.043Z" },
		],
	})
}

fn feeds() -> Feeds {
	let list = |title: &str| json!([series(title, "Novel")]);
	let page = |title: &str| json!({ "data": list(title), "meta": { "lastPage": 1 } });
	let board = |title: &str| json!({ "weekly": list(title), "all": list(title) });
	Feeds {
		featured: Some(from(list("Featured"))),
		comics: Some(from(page("Comic"))),
		rankings: Some(from(json!({
			"new": list("New"), "ongoing": board("Ongoing"), "completed": board("Completed"),
		}))),
		latest: Some(from(page("Latest"))),
		sty_approved: Some(from(json!({ "series": list("Sty") }))),
		award_winning: Some(from(json!({ "series": list("Award") }))),
	}
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	WeTriedTls
		.get_search_manga_list(query.map(Into::into), page, filters)
		.unwrap()
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn genres(included: &[&str], excluded: &[&str]) -> FilterValue {
	let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect();
	FilterValue::MultiSelect {
		id: "genres".into(),
		included: owned(included),
		excluded: owned(excluded),
	}
}

fn total(query: &str) -> usize {
	let value: Value = Request::get(format!("{API_URL}/query?perPage=1{query}"))
		.unwrap()
		.json_owned()
		.unwrap();
	value["meta"]["total"].as_u64().unwrap() as usize
}

// Every result of a search, across its pages
fn count(filters: fn() -> Vec<FilterValue>) -> usize {
	let mut entries = 0;
	for page in 1.. {
		let result = search(None, page, filters());
		entries += result.entries.len();
		if !result.has_next_page {
			break;
		}
	}
	entries
}

fn update(key: &str, details: bool, chapters: bool) -> Result<Manga> {
	WeTriedTls.get_manga_update(
		Manga {
			key: key.into(),
			..Default::default()
		},
		details,
		chapters,
	)
}

fn pages(series: &str, chapter: &str) -> Result<Vec<PageContent>> {
	let pages = WeTriedTls.get_page_list(
		Manga {
			key: series.into(),
			..Default::default()
		},
		Chapter {
			key: chapter.into(),
			..Default::default()
		},
	)?;
	Ok(pages.into_iter().map(|page| page.content).collect())
}

fn text(html: &str) -> String {
	markdown::parse(&Html::parse(html).unwrap().select_first("body").unwrap())
}

// The owner's order and layouts: the site's top scroller, comics, top new, the week's ranking three
// at a time, top completed, latest updates, then the two collections
#[aidoku_test]
fn review_home_order() {
	switch("labelNovels", false);
	switch("showLocked", false);
	let layout = home::layout(feeds());
	let rows: Vec<(&str, &str)> = layout
		.components
		.iter()
		.map(|component| {
			let kind = match &component.value {
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(4),
					..
				} => "ranking of 4",
				HomeComponentValue::MangaChapterList {
					page_size: Some(5), ..
				} => "chapters, 5 a page",
				_ => "other",
			};
			(component.title.as_deref().unwrap(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		[
			("Featured", "scroller"),
			("Comics", "scroller"),
			("Top Ongoing (Week)", "ranking of 4"),
			("Top New", "scroller"),
			("Top Completed (All Time)", "scroller"),
			("Latest Updates", "chapters, 5 a page"),
			("Sty Approved", "scroller"),
			("Award-Winning Novels", "scroller"),
		]
	);
	assert!(home::layout(Feeds::default()).components.is_empty());
}

#[aidoku_test]
fn review_latest_updates_follow_the_locked_setting() {
	let newest = || {
		home::layout(feeds())
			.components
			.into_iter()
			.find_map(|component| match component.value {
				HomeComponentValue::MangaChapterList { mut entries, .. } => entries.pop(),
				_ => None,
			})
			.unwrap()
			.chapter
	};
	switch("showLocked", false);
	let chapter = newest();
	assert_eq!(chapter.key, "chapter-4");
	assert_eq!(chapter.chapter_number, Some(4.0));
	assert!(!chapter.locked && chapter.url.is_none());
	switch("showLocked", true);
	let chapter = newest();
	assert!(chapter.locked && chapter.key == "chapter-9");
	switch("showLocked", false);
}

#[aidoku_test]
fn review_cards_and_labels() {
	let card = |title, kind, label| from::<Series>(series(title, kind)).manga(label);
	let novel = card("Tale", "Novel", true);
	assert_eq!(novel.title, "Tale (Novel)");
	assert_eq!(novel.status, MangaStatus::Ongoing);
	assert_eq!(
		novel.cover.as_deref(),
		Some(
			"https://wetriedtls.com/_next/image?url=https%3A%2F%2Fmedia.example%2Fcover%20one.png&w=384&q=75"
		)
	);
	assert!(novel.tags.is_none() && novel.url.is_none() && novel.description.is_none());
	assert_eq!(card("Tale (Novel)", "Novel", true).title, "Tale (Novel)");
	assert_eq!(card("Tale", "Novel", false).title, "Tale");
	assert_eq!(card("Tale", "Comic", true).title, "Tale");
}

#[aidoku_test]
fn review_details() {
	let mut value = series("Tale", "Comic");
	value["status"] = "Dropped".into();
	value["description"] = "<p>One</p><p>Two<br>Three</p>".into();
	value["authors"] = json!([{ "name": "Ana" }, { "name": "Bo" }]);
	value["tags"] = json!([{ "name": "Mature" }, { "name": "Action" }, { "name": "Action" }]);
	let manga = from::<Series>(value.clone()).into_details(true);
	assert_eq!(manga.tags.unwrap(), ["Action", "Mature"]);
	assert_eq!(manga.authors.unwrap(), ["Ana", "Bo"]);
	assert_eq!(manga.description.as_deref(), Some("One\n\nTwo\n\nThree"));
	assert_eq!(manga.status, MangaStatus::Cancelled);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(manga.viewer, Viewer::Webtoon);

	value["description"] = "<p></p>".into();
	value["tags"] = json!([{ "name": "Mature" }, { "name": "Adult" }]);
	let manga = from::<Series>(value.clone()).into_details(true);
	assert!(manga.description.is_none());
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	value["tags"] = json!([{ "name": "Action" }]);
	let manga = from::<Series>(value).into_details(true);
	assert_eq!(manga.content_rating, ContentRating::Safe);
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
		chapter("Chapter 87.5", json!("Completion Review"), json!("87.5")),
		(named("Completion Review"), Some(87.5))
	);
	assert_eq!(
		chapter("Chapter 186 - END", json!("Return"), json!("186.0")),
		(named("END - Return"), Some(186.0))
	);
	assert_eq!(
		chapter("First Arc Epilogue", json!(""), json!(37.5)),
		(named("First Arc Epilogue"), Some(37.5))
	);
}

#[aidoku_test]
fn review_text() {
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
}

// Pages whose pictures were put back together and looked at
#[aidoku_test]
fn review_tiles() {
	let tiles = |token, index| Tiles::from_token(token, "TO1gMmMr4JdC", index);
	assert_eq!(
		tiles("0DRZBRRZ9w", 0),
		Some(Tiles {
			columns: 5,
			rows: 2,
			seed: 101365344
		})
	);
	let page = tiles("VTwerixiEQ", 1).unwrap();
	assert_eq!(
		page.order()[..12],
		[1, 17, 11, 5, 22, 35, 24, 30, 12, 10, 18, 14]
	);
	let context = page.into_context();
	assert_eq!(Tiles::from_context(&context), tiles("VTwerixiEQ", 1));
	// Another page's token, a broken one, and a page without tiles
	assert!(tiles("VTwerixiEQ", 2).is_none() && tiles("nope!", 0).is_none());
	assert!(Tiles::from_context(&Default::default()).is_none());
}

#[aidoku_test]
fn review_deep_links() {
	let link = |path: &str| {
		WeTriedTls
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	let manga = Some(DeepLinkResult::Manga { key: NOVEL.into() });
	assert_eq!(link("/series/nano-machine"), manga);
	assert_eq!(link("/series/nano-machine/?ref=home#top"), manga);
	assert_eq!(
		link("/series/nano-machine/chapter-1"),
		Some(DeepLinkResult::Chapter {
			manga_key: NOVEL.into(),
			key: "chapter-1".into(),
		})
	);
	assert_eq!(link("/series/"), None);
	assert_eq!(link("/collections/sty-approved"), None);
}

#[aidoku_test]
fn live_home() {
	switch("labelNovels", true);
	let layout = WeTriedTls.get_home().unwrap();
	assert_eq!(layout.components.len(), 8);
	for component in layout.components {
		let title = component.title.unwrap();
		match component.value {
			HomeComponentValue::Scroller { entries, .. }
			| HomeComponentValue::MangaList { entries, .. } => {
				println!("{title}: {}", entries.len());
				assert!(entries.len() > 5, "{title}");
				assert!(
					entries
						.iter()
						.all(|link| link.subtitle.is_none() && link.image_url.is_some())
				);
				let novels = entries
					.iter()
					.filter(|link| link.title.ends_with("(Novel)"));
				match title.as_str() {
					"Comics" => assert_eq!(novels.count(), 0),
					"Award-Winning Novels" => assert_eq!(novels.count(), entries.len()),
					_ => {}
				}
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				println!("{title}: {}", entries.len());
				assert!(entries.len() > 15);
				assert!(
					entries.iter().all(
						|entry| !entry.chapter.locked && entry.chapter.chapter_number.is_some()
					)
				);
			}
			_ => panic!("{title}"),
		}
	}
}

#[aidoku_test]
fn live_browse_and_listings() {
	let first = search(None, 1, Vec::new());
	let second = search(None, 2, Vec::new());
	assert_eq!(first.entries.len(), 20);
	assert!(first.has_next_page);
	assert!(
		first
			.entries
			.iter()
			.all(|a| second.entries.iter().all(|b| a.key != b.key))
	);
	let listing = |id: &str, page| {
		WeTriedTls
			.get_manga_list(
				Listing {
					id: id.into(),
					..Default::default()
				},
				page,
			)
			.unwrap()
	};
	let comics = listing("Comic", 1);
	assert_eq!(comics.entries.len(), total("&series_type=Comic").min(24));
	assert_eq!(listing("Novel", 1).entries.len(), 24);
	let latest = listing("latest", 1);
	assert!(latest.has_next_page);
	assert_ne!(latest.entries[0].key, listing("latest", 2).entries[0].key);
}

#[aidoku_test]
fn live_sorts() {
	let firsts: Vec<String> = (0..6)
		.map(|index| {
			let sort = FilterValue::Sort {
				id: "sort".into(),
				index,
				ascending: false,
			};
			let entries = search(None, 1, vec![sort]).entries;
			assert_eq!(entries.len(), 20);
			entries[0].key.clone()
		})
		.collect();
	println!("{firsts:#?}");
	let distinct = firsts
		.iter()
		.enumerate()
		.filter(|(index, key)| !firsts[..*index].contains(key))
		.count();
	assert!(distinct >= 5);
	assert!(firsts[3].starts_with(|c: char| c.is_ascii_digit()));
}

#[aidoku_test]
fn live_filters() {
	assert_eq!(
		count(|| vec![select("series_type", "Comic")]),
		total("&series_type=Comic")
	);
	assert_eq!(
		count(|| vec![select("status", "Completed")]),
		total("&status=Completed")
	);
	let original = || {
		vec![FilterValue::Check {
			id: "original".into(),
			value: 1,
		}]
	};
	assert_eq!(count(original), total("&original=true"));
	assert_ne!(total("&original=true"), total(""));
	// Horror, alone, with Comedy, with either, and without Comedy
	let horror = count(|| vec![genres(&["6"], &[])]);
	let both = count(|| vec![genres(&["6", "15"], &[])]);
	let either = count(|| vec![genres(&["6", "15"], &[]), select("tag_match", "any")]);
	let without = count(|| vec![genres(&["6"], &["15"])]);
	println!("{horror} {both} {either} {without}");
	assert!(both < horror && horror < either);
	assert_eq!(horror, both + without);
	assert_eq!(count(|| vec![genres(&["6"], &["6"])]), 0);
}

#[aidoku_test]
fn live_search() {
	let result = search(Some("nano machine"), 1, Vec::new());
	assert!(result.entries.iter().any(|manga| manga.key == NOVEL));
	assert!(search(Some("zzqqxxyy"), 1, Vec::new()).entries.is_empty());
	let author = FilterValue::Text {
		id: "author".into(),
		value: "Midwinter Moonlight".into(),
	};
	let result = search(None, 1, vec![author]);
	assert!(result.entries.iter().any(|manga| manga.key == NOVEL));
	assert!(result.entries.len() < 10);
}

#[aidoku_test]
fn live_filter_options_match_the_site() {
	let options = include_str!("../res/filters.json");
	let tags: Vec<Value> = Request::get(format!("{API_URL}/tags"))
		.unwrap()
		.json_owned()
		.unwrap();
	for tag in tags {
		let name = tag["name"].as_str().unwrap();
		assert!(options.contains(&format!("\"{name}\"")), "{name}");
		if tag["meta"]["series_count"] != "0" {
			assert!(options.contains(&format!("\"{}\"", tag["id"])), "{name}");
		}
	}
}

#[aidoku_test]
fn live_details_and_chapters() {
	switch("labelNovels", true);
	switch("showLocked", false);
	let manga = update(NOVEL, true, true).unwrap();
	assert_eq!(manga.title, "Nano Machine (Novel)");
	assert_eq!(manga.authors.unwrap(), ["Midwinter Moonlight"]);
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.viewer, Viewer::Unknown);
	assert!(manga.description.unwrap().starts_with("Cheon Yeo-woon"));
	assert!(manga.tags.unwrap().is_sorted());
	assert_eq!(
		manga.url.as_deref(),
		Some("https://wetriedtls.com/series/nano-machine")
	);
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 370);
	assert!(
		chapters
			.iter()
			.rev()
			.is_sorted_by_key(|chapter| chapter.chapter_number)
	);
	let first = chapters.last().unwrap();
	assert_eq!(first.chapter_number, Some(1.0));
	assert_eq!(
		first.url.as_deref(),
		Some("https://wetriedtls.com/series/nano-machine/chapter-1")
	);
	let comic = update(COMIC, true, false).unwrap();
	assert!(comic.chapters.is_none());
	assert_eq!(comic.viewer, Viewer::Webtoon);
	assert!(comic.authors.unwrap().len() > 1);
	assert!(update("no-such-series-here", true, false).is_err());
	// Its slug starts with a number, which the chapter lists refuse
	let numbered = update("30-years-have-passed-since-the-prologue", false, true).unwrap();
	assert!(numbered.chapters.unwrap().len() > 200);
}

#[aidoku_test]
fn live_locked_chapters() {
	let chapters = || update(EARLY, false, true).unwrap().chapters.unwrap();
	switch("showLocked", false);
	let free = chapters();
	assert!(free.iter().all(|chapter| !chapter.locked));
	switch("showLocked", true);
	let all = chapters();
	switch("showLocked", false);
	assert!(all.len() > free.len() && all[0].locked);
	assert!(pages(EARLY, &all[0].key).is_err());
	assert!(
		all.iter()
			.rev()
			.is_sorted_by_key(|chapter| chapter.chapter_number)
	);
}

#[aidoku_test]
fn live_novel_text() {
	let pages = pages(NOVEL, "chapter-1").unwrap();
	let [PageContent::Text(text)] = &pages[..] else {
		panic!("not one text page");
	};
	println!("{}", &text[..600]);
	assert!(text.len() > 5000 && !text.contains("<p"));
	assert!(text.starts_with("**WeTried Translations**\n\n"));
}

#[aidoku_test]
fn live_comic_pages() {
	assert!(pages(COMIC, "chapter-99999").is_err());
	let pages = pages(COMIC, "chapter-1").unwrap();
	assert!(pages.len() > 100);
	for page in &pages {
		let PageContent::Url(url, Some(context)) = page else {
			panic!("a page without tiles");
		};
		assert!(url.starts_with("https://"));
		assert!(Tiles::from_context(context).is_some());
	}
	let PageContent::Url(url, Some(context)) = &pages[3] else {
		panic!("no picture");
	};
	let image: ImageRef = Request::get(url).unwrap().image().unwrap();
	let restored = Tiles::from_context(context).unwrap().unscramble(&image);
	assert_eq!(
		(restored.width(), restored.height()),
		(image.width(), image.height())
	);
}

#[aidoku_test]
fn live_feeds_decode() {
	let feed = |path: &str| Request::get(format!("{API_URL}{path}")).unwrap();
	let rankings: Rankings = feed("/rankings").json_owned().unwrap();
	assert_eq!(rankings.ongoing.weekly.len(), 10);
	let latest: Paginated<Series> = feed("/latest").json_owned().unwrap();
	assert!(latest.meta.last_page > 1);
	let collection: Collection = feed("/collections/sty-approved").json_owned().unwrap();
	assert!(!collection.series.is_empty());
}
