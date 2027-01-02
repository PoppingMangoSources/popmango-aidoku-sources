#![expect(clippy::unwrap_used)]

use super::{
	MangaHome,
	helpers::{
		BASE_URL, chapter_from_key, chapter_key, content_rating, get_html, manga_key, manga_url,
		parse_status, search_url,
	},
	home::layout,
	script_number,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ImageRequestProvider, LinkValue, Listing, ListingProvider, Manga, MangaStatus, PageContent,
	Source,
	alloc::{String, Vec, collections::BTreeSet, format, vec},
	imports::{html::Html, net::Request},
};
use aidoku_test::aidoku_test;

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn text(id: &str, value: &str) -> FilterValue {
	FilterValue::Text {
		id: id.into(),
		value: value.into(),
	}
}

fn genres(included: &[&str], excluded: &[&str]) -> FilterValue {
	let names = |list: &[&str]| list.iter().map(|name| String::from(*name)).collect();
	FilterValue::MultiSelect {
		id: "genres".into(),
		included: names(included),
		excluded: names(excluded),
	}
}

fn sort(index: i32, ascending: bool) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending,
	}
}

fn series(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

fn assert_cards(entries: &[Manga], context: &str) {
	assert!(!entries.is_empty(), "{context} is empty");
	let mut keys = BTreeSet::new();
	for entry in entries {
		assert!(
			!entry.title.is_empty() && !entry.title.ends_with("..."),
			"{context}: {} is cut short",
			entry.title
		);
		let cover = entry.cover.as_deref().unwrap();
		assert!(cover.starts_with("https://") && !cover.contains('?'));
		assert!(entry.tags.is_none() && entry.description.is_none());
		assert!(keys.insert(&entry.key), "{context}: {} twice", entry.key);
	}
}

#[aidoku_test]
fn review_keys() {
	assert_eq!(manga_key("/manga/gate_7"), Some("gate_7".into()));
	assert_eq!(
		manga_key("https://www.mangahome.com/manga/gate_7?x=1"),
		Some("gate_7".into())
	);
	assert_eq!(manga_key("https://www.mangahome.com/latest"), None);
	assert_eq!(manga_key("https://example.com/manga/gate_7"), None);
	for (url, key) in [
		("/manga/gate/v02/c005/2.html", Some("v02/c005")),
		("/manga/gate/c005.5/", Some("c005.5")),
		("/manga/gate/c005", Some("c005")),
		("/manga/gate/", None),
		("/manga/gate/comments/", None),
	] {
		assert_eq!(chapter_key(url).as_deref(), key, "{url}");
	}
	let chapter = chapter_from_key("v02/c005.5".into());
	assert_eq!(
		(chapter.volume_number, chapter.chapter_number),
		(Some(2.0), Some(5.5))
	);
	assert_eq!(chapter_from_key("c000".into()).chapter_number, Some(0.0));
}

#[aidoku_test]
fn review_labels() {
	assert_eq!(
		content_rating(&["Action".into(), "Mature".into()]),
		ContentRating::Suggestive
	);
	assert_eq!(content_rating(&["Shoujo".into()]), ContentRating::Safe);
	assert_eq!(parse_status("Status: Ongoing"), MangaStatus::Ongoing);
	assert_eq!(parse_status("Updated"), MangaStatus::Ongoing);
	assert_eq!(parse_status("Completed"), MangaStatus::Completed);
	let script = "var chapter_id=716242; var imagecount=49;";
	assert_eq!(script_number(script, "chapter_id"), Some(716242));
	assert_eq!(script_number(script, "imagecount"), Some(49));
	assert_eq!(script_number(script, "missing"), None);
}

#[aidoku_test]
fn review_search_urls() {
	for (query, filters, expected) in [
		(None, vec![], "/directory/2.html"),
		(None, vec![sort(2, false)], "/directory/2.html?rating.za"),
		(
			None,
			vec![sort(4, true), select("status", "ongoing")],
			"/ongoing/2.html?name.az",
		),
		(
			None,
			vec![sort(1, false), genres(&["Sci-fi"], &[])],
			"/sci-fi/2.html?views_w.za",
		),
		(None, vec![select("type", "manhwa")], "/manhwa/2.html"),
		(
			Some("a b"),
			vec![sort(1, false)],
			"/search?name=a%20b&page=2",
		),
		(
			None,
			vec![select("status", "completed"), genres(&["Shoujo"], &[])],
			"/search?is_completed=1&ingenres=Shoujo&exgenres=&page=2",
		),
		(
			None,
			vec![genres(&["Shoujo", "Drama"], &["Yaoi"])],
			"/search?ingenres=Shoujo,Drama&exgenres=Yaoi&page=2",
		),
		(
			None,
			vec![
				select("rating", "gt-4"),
				select("released_method", "lt"),
				text("released", "2000"),
			],
			"/search?rating_method=gt&rating=4&released_method=lt&released=2000&page=2",
		),
		(
			None,
			vec![select("released_method", "lt")],
			"/directory/2.html",
		),
		(
			None,
			vec![text("released", "2000")],
			"/search?released_method=eq&released=2000&page=2",
		),
	] {
		let url = search_url(query, 2, &filters);
		assert_eq!(url.strip_prefix(BASE_URL), Some(expected));
	}
}

#[aidoku_test]
fn review_home_order_and_page_sizes() {
	let rows: String = ["completed", "new", "hotyaoi", "featured"]
		.into_iter()
		.map(|id| {
			format!(
				"<div class=\"manga-recommend recommend-{id}\"><ul><li><a href=\"/manga/{id}\" rel=\"Full {id}\"><img src=\"http://img/a.jpg?token=1\"><p class=\"title\">Full...</p></a></li></ul></div>"
			)
		})
		.collect();
	let home = Html::parse(rows).unwrap();
	let latest = Html::parse("<ul class=\"manga-list\"><li><a class=\"post-cover\" title=\"A\" href=\"/manga/a\"><img src=\"http://img/a.jpg\"></a><p class=\"m-title\"><a href=\"/manga/a/c028/\" title=\"A Ch.028\">A Ch.028</a></p></li></ul>").unwrap();
	let layout = layout(Some(&home), Some(&latest));
	let found: Vec<(String, String)> = layout
		.components
		.into_iter()
		.map(|component| {
			let title = component.title.unwrap();
			match component.value {
				HomeComponentValue::Scroller { entries, listing } => {
					assert!(listing.is_some() && entries[0].subtitle.is_none());
					(title, entries[0].title.clone())
				}
				HomeComponentValue::MangaChapterList {
					page_size, entries, ..
				} => {
					assert_eq!(page_size, Some(4));
					assert_eq!(entries[0].chapter.chapter_number, Some(28.0));
					(title, "latest".into())
				}
				_ => panic!("unexpected component"),
			}
		})
		.collect();
	let expected = [
		("Featured Manga", "Full featured"),
		("Hot Yaoi Manga Releases", "Full hotyaoi"),
		("Latest Releases", "latest"),
		("New Shoujo Manga", "Full new"),
		("Completed Shoujo Manga", "Full completed"),
	]
	.map(|(title, entry)| (String::from(title), String::from(entry)));
	assert_eq!(found, expected);
}

#[aidoku_test]
fn live_home() {
	let home = MangaHome::new().get_home().unwrap();
	assert_eq!(home.components.len(), 5);
	for component in home.components {
		let title = component.title.unwrap();
		let count = match component.value {
			HomeComponentValue::Scroller { entries, .. } => entries.len(),
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert!(
					entries
						.iter()
						.all(|entry| entry.chapter.chapter_number.is_some())
				);
				entries.len()
			}
			_ => panic!("unexpected component"),
		};
		assert!(count >= 6, "{title} has {count}");
	}
}

#[aidoku_test]
fn live_home_series_open() {
	let mut keys = BTreeSet::new();
	for component in MangaHome::new().get_home().unwrap().components {
		if let HomeComponentValue::Scroller { entries, .. } = component.value {
			for entry in entries {
				let Some(LinkValue::Manga(manga)) = entry.value else {
					panic!("{} is not a series", entry.title);
				};
				keys.insert(manga.key);
			}
		}
	}
	for key in keys {
		let html = get_html(&manga_url(&key)).unwrap();
		assert!(html.select_first("ul.detail-chlist a").is_some(), "{key}");
	}
}

#[aidoku_test]
fn live_listings() {
	let source = MangaHome::new();
	for id in [
		"featured",
		"hotyaoi",
		"latest",
		"new",
		"completed",
		"top-shoujo",
		"top-rated-shoujo",
		"top-yaoi",
	] {
		let page = |page: i32| {
			let listing = Listing {
				id: id.into(),
				..Default::default()
			};
			source.get_manga_list(listing, page).unwrap()
		};
		let first = page(1);
		assert_cards(&first.entries, id);
		assert!(first.has_next_page, "{id}");
		let second = page(2);
		assert_cards(&second.entries, id);
		assert_ne!(first.entries[0].key, second.entries[0].key, "{id}");
	}
}

#[aidoku_test]
fn live_filters() {
	let source = MangaHome::new();
	let run = |query: Option<&str>, page: i32, filters: Vec<FilterValue>| {
		source
			.get_search_manga_list(query.map(Into::into), page, filters)
			.unwrap()
	};
	let mut firsts = BTreeSet::new();
	for (index, ascending) in [(0, false), (1, false), (2, false), (3, false), (4, true)] {
		let result = run(None, 1, vec![sort(index, ascending)]);
		assert_cards(&result.entries, "sort");
		firsts.insert(result.entries[0].key.clone());
	}
	assert_eq!(firsts.len(), 5, "sorts do not differ");

	let unfiltered = run(None, 1, vec![select("rating", "lt-5")]).entries;
	for filters in [
		vec![select("status", "completed"), genres(&["Yuri"], &[])],
		vec![genres(&["Shoujo"], &["Romance", "Comedy"])],
		vec![select("type", "manhua"), select("rating", "gt-4")],
		vec![select("rating", "eq-5")],
		vec![text("released", "2015")],
		vec![select("released_method", "lt"), text("released", "1990")],
		vec![text("author", "clamp")],
		vec![text("artist", "clamp")],
	] {
		let context = search_url(None, 1, &filters);
		let entries = run(None, 1, filters).entries;
		assert_cards(&entries, &context);
		assert_ne!(entries[0].key, unfiltered[0].key, "{context}");
	}
	let completed = run(None, 1, vec![select("status", "completed")]).entries;
	assert!(
		completed
			.iter()
			.all(|entry| entry.status == MangaStatus::Completed)
	);

	let first = run(Some("love"), 1, vec![]);
	let second = run(Some("love"), 2, vec![]);
	assert!(first.has_next_page);
	assert_ne!(first.entries[0].key, second.entries[0].key);
	let nothing = run(Some("zzzzqqqqxxxx"), 1, vec![]);
	assert!(nothing.entries.is_empty() && !nothing.has_next_page);
	assert!(
		!run(Some("gate 7"), 1, vec![]).has_next_page,
		"one page of results"
	);
}

#[aidoku_test]
fn live_details_and_chapters() {
	let source = MangaHome::new();
	let manga = source
		.get_manga_update(series("gekkan_shoujo_nozaki_kun"), true, true)
		.unwrap();
	assert_eq!(manga.title, "Gekkan Shoujo Nozaki-Kun");
	assert_eq!(manga.authors, Some(vec!["TSUBAKI Izumi".into()]));
	assert_eq!(manga.artists, manga.authors);
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert!(manga.tags.unwrap().contains(&"Comedy".into()));
	assert!(manga.description.unwrap().starts_with("Sakura Chiyo"));
	let response = Request::get(manga.cover.unwrap()).unwrap().send().unwrap();
	assert_eq!(response.status_code(), 200);
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 100);
	let keys: BTreeSet<_> = chapters.iter().map(|chapter| &chapter.key).collect();
	assert_eq!(keys.len(), chapters.len());
	assert!(
		chapters
			.iter()
			.all(|chapter| chapter.chapter_number.is_some() && chapter.title.as_deref() != Some(""))
	);

	let long = source
		.get_manga_update(series("damn_necromancer"), true, false)
		.unwrap();
	assert!(
		long.description
			.unwrap()
			.ends_with("The moment the messa...")
	);
	let bare = source
		.get_manga_update(series("hinekure_chaser"), true, false)
		.unwrap();
	assert_eq!(bare.description, None);
	assert!(
		source
			.get_manga_update(series("no_such_series_here"), true, true)
			.is_err()
	);
}

#[aidoku_test]
fn live_pages() {
	let source = MangaHome::new();
	let pages = |manga: &str, chapter: &str| {
		source.get_page_list(
			series(manga),
			Chapter {
				key: chapter.into(),
				..Default::default()
			},
		)
	};
	for (manga, chapter, count) in [
		("19_days", "c497", 8),
		("damn_necromancer", "c001", 17),
		("hinekure_chaser", "v02/c023", 49),
		("hitorijime_boyfriend", "c006", 13),
	] {
		let pages = pages(manga, chapter).unwrap_or_else(|err| panic!("{manga}: {err:?}"));
		assert_eq!(pages.len(), count, "{manga}");
		let mut images = BTreeSet::new();
		for index in [0, 1, count - 1] {
			let PageContent::Url(url, None) = &pages[index].content else {
				panic!("page is not an image");
			};
			let response = source
				.get_image_request(url.clone(), None)
				.unwrap()
				.send()
				.unwrap();
			assert_eq!(response.status_code(), 200, "{manga} {index}");
			assert!(
				response
					.get_header("Content-Type")
					.unwrap()
					.starts_with("image/")
			);
			images.insert(response.get_data().unwrap());
		}
		assert_eq!(images.len(), 3, "{manga} repeats a page");
	}
	assert!(pages("damn_necromancer", "c999").is_err());
}

#[aidoku_test]
fn live_links() {
	let source = MangaHome::new();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/gate/v02/c005/3.html"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "gate".into(),
			key: "v02/c005".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/gate_7"))
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "gate_7".into()
		})
	);
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}/rank")).unwrap(),
		None
	);
}
