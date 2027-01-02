use crate::OmegaScans;
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	LinkValue, Listing, ListingProvider, Manga, MangaPageResult, MangaStatus, PageContent, Result,
	Source, Viewer,
	alloc::{String, Vec, string::ToString, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		net::Request,
	},
	prelude::*,
};
use aidoku_test::aidoku_test;
use heancms::{HeanCms, Impl};
use serde_json::Value;

const COMIC: &str = "dirty-talk";
const NOVEL: &str = "the-scion-of-the-labyrinth-city";

fn source() -> HeanCms<OmegaScans> {
	HeanCms::new()
}

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn api(path: &str) -> Value {
	Request::get(format!("{}{path}", OmegaScans.params().api_url))
		.unwrap()
		.json_owned()
		.unwrap()
}

fn total(query: &str) -> usize {
	api(&format!("/query?perPage=1{query}"))["meta"]["total"]
		.as_u64()
		.unwrap() as usize
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	source()
		.get_search_manga_list(query.map(Into::into), page, filters)
		.unwrap()
}

fn sort(index: i32, ascending: bool) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending,
	}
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

// The owner's order and layouts
#[aidoku_test]
fn live_home_order() {
	switch("labelNovels", true);
	switch("showLocked", false);
	let rows: Vec<(Option<String>, &str)> = source()
		.get_home()
		.unwrap()
		.components
		.into_iter()
		.map(|component| {
			let kind = match component.value {
				HomeComponentValue::ImageScroller { links, .. } => {
					for link in links {
						assert!(link.image_url.is_some());
						let Some(LinkValue::Manga(manga)) = link.value else {
							panic!("a banner opens no series");
						};
						update(&manga.key, true, false).unwrap();
					}
					"banners"
				}
				HomeComponentValue::Scroller { entries, .. } => {
					assert!(entries.len() > 5);
					assert!(
						entries
							.iter()
							.all(|link| link.subtitle.is_none() && link.image_url.is_some())
					);
					"scroller"
				}
				HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries,
					listing,
				} => {
					println!("{:?} {}", component.title, entries.len());
					let novels = listing.unwrap().id == "Novel";
					assert!(entries.iter().all(|entry| !entry.chapter.locked
						&& entry.chapter.chapter_number.is_some()
						&& entry.manga.title.ends_with("(Novel)") == novels));
					"chapters, 5 a page"
				}
				_ => "other",
			};
			(component.title, kind)
		})
		.collect();
	let named = |title: &str| Some(title.to_string());
	assert_eq!(
		rows,
		[
			(None, "banners"),
			(named("New Series"), "scroller"),
			(named("Latest Comic Updates"), "chapters, 5 a page"),
			(named("Trending This Week"), "scroller"),
			(named("Latest Novel Updates"), "chapters, 5 a page"),
		]
	);
}

#[aidoku_test]
fn review_settings() {
	let settings = include_str!("../res/settings.json");
	assert!(settings.contains("\"labelNovels\"") && settings.contains("\"showLocked\""));
}

#[aidoku_test]
fn review_deep_links() {
	let link = |path: &str| {
		source()
			.handle_deep_link(format!("https://omegascans.org{path}"))
			.unwrap()
	};
	assert_eq!(
		link("/series/dirty-talk"),
		Some(DeepLinkResult::Manga { key: COMIC.into() })
	);
	assert_eq!(
		link("/series/dirty-talk/chapter-1"),
		Some(DeepLinkResult::Chapter {
			manga_key: COMIC.into(),
			key: "chapter-1".into(),
		})
	);
	assert_eq!(link("/comics"), None);
}

#[aidoku_test]
fn live_browse_and_listings() {
	let first = search(None, 1, Vec::new());
	let second = search(None, 2, Vec::new());
	assert_eq!(first.entries.len(), 20);
	assert!(first.has_next_page);
	assert!(first.entries.iter().all(|manga| {
		manga.content_rating == ContentRating::NSFW
			&& second.entries.iter().all(|other| other.key != manga.key)
	}));
	let listing = |id: &str| {
		source()
			.get_manga_list(
				Listing {
					id: id.into(),
					..Default::default()
				},
				1,
			)
			.unwrap()
	};
	assert_eq!(listing("Comic").entries.len(), 24);
	assert_eq!(
		listing("Novel").entries.len(),
		total("&series_type=Novel").min(24)
	);
}

#[aidoku_test]
fn live_sorts() {
	let first = |index, ascending| {
		search(None, 1, vec![sort(index, ascending)]).entries[0]
			.key
			.clone()
	};
	for (index, order_by) in ["latest", "created_at", "total_views", "rating", "title"]
		.into_iter()
		.enumerate()
	{
		let (down, up) = (first(index as i32, false), first(index as i32, true));
		assert_ne!(down, up, "{order_by}");
		let site = api(&format!("/query?perPage=20&orderBy={order_by}&order=desc"));
		assert_eq!(site["data"][0]["series_slug"], down.as_str(), "{order_by}");
	}
}

#[aidoku_test]
fn live_filters() {
	let select = |id: &str, value: &str| FilterValue::Select {
		id: id.into(),
		value: value.into(),
	};
	for (id, value) in [
		("series_type", "Novel"),
		("status", "Completed"),
		("status", "Hiatus"),
	] {
		let result = search(None, 1, vec![select(id, value)]);
		let total = total(&format!("&{id}={value}"));
		assert_eq!(result.entries.len(), total.min(20), "{value}");
		assert_eq!(result.has_next_page, total > 20, "{value}");
	}
	let genres = |ids: &[&str]| FilterValue::MultiSelect {
		id: "genres".into(),
		included: ids.iter().map(|id| id.to_string()).collect(),
		excluded: Vec::new(),
	};
	// Fantasy, and Fantasy with MILF
	let fantasy = count(|| {
		vec![FilterValue::MultiSelect {
			id: "genres".into(),
			included: vec!["3".into()],
			excluded: Vec::new(),
		}]
	});
	let both = search(None, 1, vec![genres(&["3", "16"])]).entries.len();
	println!("{fantasy} {both}");
	assert!(both > 0 && both < fantasy);
}

#[aidoku_test]
fn live_search() {
	assert!(
		search(Some("dirty talk"), 1, Vec::new())
			.entries
			.iter()
			.any(|manga| manga.key == COMIC)
	);
	assert!(search(Some("zzqqxxyy"), 1, Vec::new()).entries.is_empty());
	let author = FilterValue::Text {
		id: "author".into(),
		value: "CandyFlower".into(),
	};
	let result = search(None, 1, vec![author]);
	assert!(!result.entries.is_empty() && result.entries.len() < 10);
}

#[aidoku_test]
fn live_details_and_chapters() {
	switch("labelNovels", true);
	switch("showLocked", false);
	let comic = update(COMIC, true, true).unwrap();
	assert_eq!(comic.title, "Dirty Talk");
	assert_eq!(comic.viewer, Viewer::Webtoon);
	assert_eq!(comic.content_rating, ContentRating::NSFW);
	assert_ne!(comic.status, MangaStatus::Unknown);
	assert!(comic.description.unwrap().len() > 50);
	assert!(comic.tags.unwrap().is_sorted());
	println!("{:?}", comic.authors);
	let chapters = comic.chapters.unwrap();
	assert!(chapters.iter().all(|chapter| !chapter.locked));
	let first = chapters.last().unwrap();
	assert_eq!(first.chapter_number, Some(1.0));
	assert_eq!(
		first.url.as_deref(),
		Some("https://omegascans.org/series/dirty-talk/chapter-1")
	);
	let novel = update(NOVEL, true, false).unwrap();
	assert!(novel.title.ends_with("(Novel)") && novel.chapters.is_none());
	assert!(update("no-such-series-here", true, false).is_err());
}

#[aidoku_test]
fn live_locked_chapters() {
	let data = api("/query?perPage=100&orderBy=latest&order=desc");
	let slug = data["data"]
		.as_array()
		.unwrap()
		.iter()
		.find(|series| !series["paid_chapters"].as_array().unwrap().is_empty())
		.unwrap()["series_slug"]
		.as_str()
		.unwrap()
		.to_string();
	let chapters = || update(&slug, false, true).unwrap().chapters.unwrap();
	switch("showLocked", false);
	let free = chapters();
	switch("showLocked", true);
	let all = chapters();
	switch("showLocked", false);
	println!("{slug} {} {}", free.len(), all.len());
	assert!(all.len() > free.len() && free.iter().all(|chapter| !chapter.locked));
	let locked = all.iter().find(|chapter| chapter.locked).unwrap();
	assert!(pages(&slug, &locked.key).is_err());
}

#[aidoku_test]
fn live_pages() {
	let comic = pages(COMIC, "chapter-1").unwrap();
	assert!(comic.len() > 3);
	assert!(
		comic
			.iter()
			.all(|page| matches!(page, PageContent::Url(url, None) if url.starts_with("https://")))
	);
	assert!(pages(COMIC, "chapter-99999").is_err());
	let novel = pages(NOVEL, "chapter-1").unwrap();
	let [PageContent::Text(text)] = &novel[..] else {
		panic!("not one text page");
	};
	assert!(text.len() > 3000 && !text.contains("<p"));
}

#[aidoku_test]
fn live_filter_options_match_the_site() {
	let options = include_str!("../res/filters.json");
	for series in api("/query?perPage=5&orderBy=total_views&order=desc")["data"]
		.as_array()
		.unwrap()
	{
		let slug = series["series_slug"].as_str().unwrap();
		for tag in api(&format!("/series/{slug}"))["tags"].as_array().unwrap() {
			assert!(options.contains(&format!("\"{}\"", tag["id"])), "{tag}");
		}
	}
}
