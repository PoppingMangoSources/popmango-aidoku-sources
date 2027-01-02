#![expect(clippy::unwrap_used)]

use super::{
	MangaTown,
	helpers::{
		BASE_URL, chapter_from_key, chapter_key, content_rating, manga_key, parse_date, search_url,
		viewer,
	},
	home::layout,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ImageRequestProvider, Listing, ListingProvider, Manga, PageContent, Source, Viewer,
	alloc::{String, Vec, collections::BTreeSet, format, string::ToString, vec},
	imports::{html::Html, std::current_date},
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

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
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
		assert!(!entry.title.is_empty(), "{context}: {} untitled", entry.key);
		assert!(entry.cover.as_ref().unwrap().starts_with("https://"));
		assert!(
			entry.tags.is_none() && entry.description.is_none(),
			"{context}"
		);
		assert!(
			keys.insert(&entry.key),
			"{context}: {} twice in {} cards",
			entry.key,
			entries.len()
		);
	}
}

#[aidoku_test]
fn review_keys() {
	assert_eq!(
		manga_key("/manga/goblin_slayer/"),
		Some("goblin_slayer".into())
	);
	assert_eq!(
		manga_key("https://m.mangatown.com/manga/goblin_slayer?x=1"),
		Some("goblin_slayer".into())
	);
	assert_eq!(manga_key("https://www.mangatown.com/hot/"), None);
	assert_eq!(manga_key("https://example.com/manga/goblin_slayer/"), None);
	for (url, key) in [
		("/manga/goblin_slayer/c115/", Some("c115")),
		("/manga/goblin_slayer/c115/2.html", Some("c115")),
		("/manga/goblin_slayer/v01/c001.5/", Some("v01/c001.5")),
		("/manga/goblin_slayer/", None),
		("/manga/goblin_slayer/comments", None),
		("/manga/goblin_slayer/c115/featured.html/x", None),
	] {
		assert_eq!(chapter_key(url).as_deref(), key, "{url}");
	}
	let chapter = chapter_from_key("v01/c001.5".into());
	assert_eq!(
		(chapter.volume_number, chapter.chapter_number),
		(Some(1.0), Some(1.5))
	);
	let chapter = chapter_from_key("c115".into());
	assert_eq!(
		(chapter.volume_number, chapter.chapter_number),
		(None, Some(115.0))
	);
	assert_eq!(chapter_from_key("vTBD/c010".into()).volume_number, None);
}

// The runner can't parse a format without a time, so only relative dates are checked.
#[aidoku_test]
fn review_dates() {
	let now = current_date();
	assert!((parse_date("11 minute ago").unwrap() - (now - 660)).abs() < 5);
	assert!((parse_date("2 hours ago").unwrap() - (now - 7200)).abs() < 5);
	assert_eq!(parse_date("soon"), None);
}

#[aidoku_test]
fn review_ratings_and_viewers() {
	let tags = |names: &[&str]| {
		names
			.iter()
			.map(|name| String::from(*name))
			.collect::<Vec<_>>()
	};
	assert_eq!(content_rating(&tags(&["Action"])), ContentRating::Safe);
	assert_eq!(
		content_rating(&tags(&["Mature"])),
		ContentRating::Suggestive
	);
	assert_eq!(content_rating(&tags(&["Smut"])), ContentRating::NSFW);
	assert_eq!(viewer(Some("Manhua"), &[]), Viewer::Webtoon);
	assert_eq!(viewer(Some("Manga"), &tags(&["Webtoons"])), Viewer::Webtoon);
	assert_eq!(viewer(Some("Manga"), &[]), Viewer::RightToLeft);
}

#[aidoku_test]
fn review_search_urls() {
	for (query, filters, expected) in [
		(None, vec![], "/directory/0-0-0-0-0-0/2.htm"),
		(
			None,
			vec![
				sort(2),
				select("demographic", "Shoujo Ai"),
				select("completed", "0"),
				genres(&["Slice Of Life"], &[]),
			],
			"/directory/shoujo_ai-slice_of_life-0-ongoing-0-0/2.htm?rating.za",
		),
		(Some("a b"), vec![sort(1)], "/search?name=a%20b&page=2"),
		(
			Some("one"),
			vec![
				select("demographic", "Shoujo Ai"),
				select("completed", "1"),
				genres(&["Slice Of Life"], &["Action"]),
			],
			"/search?name=one&demographic=Shoujo%20Ai&is_completed=1&genres%5BSlice%20Of%20Life%5D=1&genres%5BAction%5D=2&page=2",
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
			"/directory/0-0-0-0-0-0/2.htm",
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
	let rows: String = [
		"SHOUJO", "SEINEN", "SHOUNEN", "ROMANCE", "NEW", "FEATURED", "HOT",
	]
	.into_iter()
	.map(|heading| {
		format!(
			"<div class=\"cartoon\"><div class=\"cartoon-left\"><p>{heading}<br>Manga<br>releases<br><a>more</a></p></div><div class=\"cartoon-content\"><ul><li><a class=\"manga-cover\" rel=\"{heading} Series\" href=\"/manga/{heading}/c001\"><img src=\"http://img/a.jpg\"></a></li></ul></div></div>"
		)
	})
	.collect();
	let home = Html::parse(rows).unwrap();
	let list = Html::parse("<ul class=\"manga_pic_list\"><li><a class=\"manga_cover\" href=\"/manga/a/\" title=\"A\"><img src=\"http://img/a.jpg\"></a><p class=\"view\">Status: Ongoing</p><p class=\"new_chapter\"><a href=\"/manga/a/c012/\">A 12</a></p><p class=\"view\">11 minute ago</p></li></ul>").unwrap();
	let layout = layout(Some(&home), Some(&list), Some(&list));
	let found: Vec<_> = layout
		.components
		.iter()
		.map(|component| {
			let (kind, size, first) = match &component.value {
				HomeComponentValue::Scroller { entries, .. } => {
					("scroller", None, entries[0].title.clone())
				}
				HomeComponentValue::MangaList {
					ranking: true,
					page_size,
					entries,
					..
				} => ("ranked", *page_size, entries[0].title.clone()),
				HomeComponentValue::MangaChapterList {
					page_size, entries, ..
				} => {
					assert_eq!(entries[0].chapter.chapter_number, Some(12.0));
					assert!(entries[0].chapter.date_uploaded.is_some());
					("latest", *page_size, entries[0].manga.title.clone())
				}
				_ => panic!("unexpected component"),
			};
			(component.title.clone().unwrap(), kind, size, first)
		})
		.collect();
	let expected = [
		("Hot Manga Releases", "scroller", None, "HOT Series"),
		("New Manga Releases", "scroller", None, "NEW Series"),
		(
			"Featured Manga Releases",
			"ranked",
			Some(4),
			"FEATURED Series",
		),
		("Romance Manga Releases", "scroller", None, "ROMANCE Series"),
		("Shounen Manga Releases", "scroller", None, "SHOUNEN Series"),
		("Latest Releases", "latest", Some(4), "A"),
		("Seinen Manga Releases", "scroller", None, "SEINEN Series"),
		("Shoujo Manga Releases", "scroller", None, "SHOUJO Series"),
		("Hot This Week", "ranked", Some(4), "A"),
	]
	.map(|(title, kind, size, first)| (title.to_string(), kind, size, first.to_string()));
	assert_eq!(found, expected);
}

#[aidoku_test]
fn live_home() {
	let home = MangaTown::new().get_home().unwrap();
	assert_eq!(home.components.len(), 9);
	for component in home.components {
		let title = component.title.unwrap();
		let count = match component.value {
			HomeComponentValue::Scroller { entries, .. }
			| HomeComponentValue::MangaList { entries, .. } => {
				assert!(entries.iter().all(|link| link.subtitle.is_none()));
				entries.len()
			}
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
		assert!(count > 0, "{title} is empty");
	}
}

#[aidoku_test]
fn live_listings() {
	let source = MangaTown::new();
	let home = MangaTown::new().get_home().unwrap();
	for component in home.components {
		let (HomeComponentValue::Scroller {
			entries,
			listing: Some(listing),
		}
		| HomeComponentValue::MangaList {
			entries,
			listing: Some(listing),
			..
		}) = component.value
		else {
			continue;
		};
		// The site's hot row and its hot list only share some series.
		if listing.id == "hot_total" {
			continue;
		}
		let id = listing.id.clone();
		let list = source.get_manga_list(listing, 1).unwrap();
		let titles: BTreeSet<_> = list.entries.iter().map(|manga| &manga.title).collect();
		let shared = entries
			.iter()
			.filter(|entry| titles.contains(&entry.title))
			.count();
		assert!(shared * 2 > entries.len(), "{id} shares {shared}");
	}

	let mut firsts = BTreeSet::new();
	for id in [
		"views",
		"latest",
		"rating",
		"new",
		"featured",
		"romance",
		"shounen",
		"seinen",
		"shoujo",
		"josei",
		"yaoi",
		"shounen_ai",
		"hot_total",
		"hot_today",
		"hot_week",
		"hot_month",
		"top_shounen",
		"top_seinen",
		"top_shoujo",
		"top_yaoi",
	] {
		let listing = || Listing {
			id: id.into(),
			..Default::default()
		};
		let first = source.get_manga_list(listing(), 1).unwrap();
		assert_cards(&first.entries, id);
		let keys: Vec<_> = first.entries.iter().map(|m| m.key.as_str()).collect();
		firsts.insert(keys.join(","));
		if id == "featured" {
			assert!(!first.has_next_page);
			continue;
		}
		assert!(first.has_next_page, "{id}");
		let second = source.get_manga_list(listing(), 2).unwrap();
		assert_cards(&second.entries, id);
		assert_ne!(first.entries[0].key, second.entries[0].key, "{id}");
	}
	assert!(firsts.len() >= 18, "{} distinct listings", firsts.len());
}

#[aidoku_test]
fn live_filters() {
	let source = MangaTown::new();
	let run = |query: Option<&str>, filters: Vec<FilterValue>| {
		source
			.get_search_manga_list(query.map(Into::into), 1, filters)
			.unwrap()
	};
	let mut firsts = BTreeSet::new();
	for index in 0..4 {
		let result = run(None, vec![sort(index)]);
		assert_cards(&result.entries, "sort");
		firsts.insert(result.entries[0].key.clone());
	}
	assert!(firsts.len() >= 3, "sorts do not differ");

	for (query, filters) in [
		(Some("gate"), vec![]),
		(Some("gate"), vec![select("completed", "1")]),
		(Some("love"), vec![genres(&["Romance"], &["Comedy"])]),
		(None, vec![genres(&["Slice Of Life", "Sci Fi"], &[])]),
		(None, vec![genres(&["4 Koma"], &[])]),
		(
			None,
			vec![select("demographic", "Shoujo Ai"), select("completed", "0")],
		),
		(
			None,
			vec![select("demographic", "Yuri"), select("rating", "gt-4")],
		),
		(
			None,
			vec![select("demographic", "Yuri"), select("rating", "lt-3")],
		),
		(None, vec![text("released", "2020")]),
		(
			None,
			vec![select("released_method", "lt"), text("released", "1985")],
		),
		(None, vec![text("author", "boichi")]),
		(None, vec![text("artist", "boichi")]),
	] {
		let context = search_url(query, 1, &filters);
		assert_cards(&run(query, filters).entries, &context);
	}
	assert!(run(Some("zzzzqqqqxxxx"), vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_details_and_chapters() {
	let source = MangaTown::new();
	let manga = source
		.get_manga_update(series("goblin_slayer"), true, true)
		.unwrap();
	assert_eq!(manga.title, "Goblin Slayer");
	assert_eq!(manga.authors, Some(vec!["KAGYU Kumo".into()]));
	assert_eq!(manga.artists, Some(vec!["KUROSE Kousuke".into()]));
	assert_eq!(
		manga.tags,
		Some(vec![
			"Action".into(),
			"Ecchi".into(),
			"Fantasy".into(),
			"Mature".into(),
			"Seinen".into()
		])
	);
	assert_eq!(manga.viewer, Viewer::RightToLeft);
	assert_eq!(manga.status, aidoku::MangaStatus::Ongoing);
	let description = manga.description.unwrap();
	assert!(
		description.starts_with("A young priestess"),
		"{description}"
	);
	assert!(!description.contains("HIDE"), "{description}");
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 100);
	let keys: BTreeSet<_> = chapters.iter().map(|chapter| &chapter.key).collect();
	assert_eq!(keys.len(), chapters.len());
	assert!(
		chapters
			.iter()
			.all(|chapter| chapter.chapter_number.is_some())
	);
	assert!(chapters.iter().any(|chapter| chapter.title.is_some()));

	let credited = source
		.get_manga_update(series("number_30"), true, false)
		.unwrap();
	assert_eq!(
		credited.authors,
		Some(vec!["Jeokce".into(), "Songeum".into()])
	);
	assert!(
		source
			.get_manga_update(series("no_such_series_here"), true, true)
			.is_err()
	);
}

#[aidoku_test]
fn live_pages() {
	let source = MangaTown::new();
	let pages = |manga: &str, chapter: &str| {
		source
			.get_page_list(
				series(manga),
				Chapter {
					key: chapter.into(),
					..Default::default()
				},
			)
			.unwrap()
	};
	for (manga, chapter, count) in [("goblin_slayer", "c115", 21), ("eleceed", "c433", 136)] {
		let pages = pages(manga, chapter);
		assert!(pages.len() >= count, "{manga} has {}", pages.len());
		let last = pages.into_iter().next_back().unwrap();
		let PageContent::Url(url, context) = last.content else {
			panic!("page is not an image");
		};
		assert_eq!(context.is_some(), manga == "goblin_slayer");
		let response = source
			.get_image_request(url, context)
			.unwrap()
			.send()
			.unwrap();
		assert_eq!(response.status_code(), 200);
		assert!(
			response
				.get_header("Content-Type")
				.unwrap()
				.starts_with("image/")
		);
	}
}

#[aidoku_test]
fn live_links() {
	let source = MangaTown::new();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/manga/goblin_slayer/c115/3.html"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "goblin_slayer".into(),
			key: "c115".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://m.mangatown.com/manga/goblin_slayer/".into())
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "goblin_slayer".into()
		})
	);
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}/hot/")).unwrap(),
		None
	);
	let pasted = source
		.get_search_manga_list(Some(format!("{BASE_URL}/manga/goblin_slayer/")), 1, vec![])
		.unwrap();
	assert_eq!(pasted.entries.len(), 1);
	assert_cards(&pasted.entries, "pasted link");
}
