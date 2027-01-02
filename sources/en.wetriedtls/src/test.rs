use crate::{WeTriedTls, reader::Tiles};
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Listing,
	ListingProvider, Manga, MangaPageResult, MangaStatus, PageContent, Result, Source, Viewer,
	alloc::{String, Vec, string::ToString, vec},
	imports::{
		canvas::ImageRef,
		defaults::{DefaultValue, defaults_set},
		net::Request,
	},
	prelude::*,
};
use aidoku_test::aidoku_test;
use heancms::{HeanCms, Impl, Layout};
use serde_json::Value;

const NOVEL: &str = "nano-machine";
const COMIC: &str = "a-knight-who-eternally-regresses-195";
// Sells its newest chapters early
const EARLY: &str = "the-medieval-heretic-king-is-too-good-at-developing";

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn source() -> HeanCms<WeTriedTls> {
	HeanCms::new()
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	source()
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
	let value: Value = Request::get(format!("https://api.wetriedtls.com/query?perPage=1{query}"))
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
	source().get_manga_update(
		Manga {
			key: key.into(),
			..Default::default()
		},
		details,
		chapters,
	)
}

fn pages(series: &str, chapter: &str) -> Result<Vec<PageContent>> {
	let pages = source().get_page_list(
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

// The owner's order and layouts: the site's top scroller, comics, the week's ranking, top new, top
// completed, latest updates, then the two collections
#[aidoku_test]
fn review_home_order() {
	let rows: Vec<(Option<&str>, &str)> = WeTriedTls
		.params()
		.home_rows
		.iter()
		.map(|row| {
			let kind = match (row.layout, row.listing) {
				(Layout::Scroller, None) => "scroller",
				(Layout::Scroller, Some("Comic")) => "scroller to comics",
				(Layout::Ranking, None) => "ranking",
				(Layout::Updates, Some("latest")) => "chapters to latest",
				_ => "other",
			};
			(row.title, kind)
		})
		.collect();
	assert_eq!(
		rows,
		[
			(Some("Featured"), "scroller"),
			(Some("Comics"), "scroller to comics"),
			(Some("Top Ongoing (Week)"), "ranking"),
			(Some("Top New"), "scroller"),
			(Some("Top Completed (All Time)"), "scroller"),
			(Some("Latest Updates"), "chapters to latest"),
			(Some("Sty Approved"), "scroller"),
			(Some("Award-Winning Novels"), "scroller"),
		]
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
		source()
			.handle_deep_link(format!("https://wetriedtls.com{path}"))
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
	let layout = source().get_home().unwrap();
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
		source()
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
	let tags: Vec<Value> = Request::get("https://api.wetriedtls.com/tags")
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
