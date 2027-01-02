#![expect(clippy::unwrap_used)]

use super::{
	MangaHere,
	helpers::{
		BASE_URL, chapter_from_key, chapter_key, content_rating, manga_key, manga_url, parse_date,
		request, search_url, viewer,
	},
	home::layout,
	reader::{image_list, image_url, script_number, unpack},
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ImageRequestProvider, LinkValue, Listing, ListingProvider, Manga, MangaStatus, Page,
	PageContent, Source, Viewer,
	alloc::{String, Vec, collections::BTreeSet, format, string::ToString, vec},
	imports::{html::Html, net::Request, std::current_date},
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
		assert!(
			!entry.title.is_empty() && !entry.title.ends_with("..."),
			"{context}: {} is cut short",
			entry.title
		);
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
	assert_eq!(manga_key("/manga/gate/"), Some("gate".into()));
	assert_eq!(
		manga_key("https://newm.mangahere.cc/manga/gate?x=1"),
		Some("gate".into())
	);
	assert_eq!(
		manga_key("https://m.mangahere.cc/roll_manga/gate/v02/c005/"),
		Some("gate".into())
	);
	assert_eq!(manga_key("https://www.mangahere.cc/hot/"), None);
	assert_eq!(manga_key("https://example.com/manga/gate/"), None);
	for (url, key) in [
		("/manga/gate/v02/c005/1.html", Some("v02/c005")),
		("/manga/gate/c005.5/", Some("c005.5")),
		("/manga/gate/", None),
		("/manga/gate/comments/", None),
		(
			"https://m.mangahere.cc/roll_manga/gate/v02/c005/",
			Some("v02/c005"),
		),
	] {
		assert_eq!(chapter_key(url).as_deref(), key, "{url}");
	}
	let chapter = chapter_from_key("v02/c005.5".into());
	assert_eq!(
		(chapter.volume_number, chapter.chapter_number),
		(Some(2.0), Some(5.5))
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
	let tag = |name: &str| [String::from(name)];
	assert_eq!(content_rating(&tag("Action")), ContentRating::Safe);
	assert_eq!(content_rating(&tag("Mature")), ContentRating::Suggestive);
	assert_eq!(content_rating(&tag("Adult")), ContentRating::NSFW);
	assert_eq!(viewer(&tag("Webtoons")), Viewer::Webtoon);
	assert_eq!(viewer(&tag("Action")), Viewer::RightToLeft);
}

#[aidoku_test]
fn review_search_urls() {
	for (query, filters, expected) in [
		(None, vec![], "/directory/2.htm"),
		(None, vec![sort(2)], "/directory/2.htm?rating"),
		(
			None,
			vec![sort(1), select("status", "on_going")],
			"/on_going/2.htm?az",
		),
		(
			None,
			vec![
				select("status", "completed"),
				genres(&["20-slice-of-life"], &[]),
			],
			"/slice-of-life/completed/2.htm",
		),
		(Some("a b"), vec![sort(1)], "/search?title=a%20b&page=2"),
		(
			Some("one"),
			vec![
				select("status", "completed"),
				select("type", "2"),
				genres(&["1-action", "9-romance"], &["28-yaoi"]),
			],
			"/search?title=one&st=2&type=2&genres=1,9&nogenres=28&page=2",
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
			"/directory/2.htm",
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
fn review_packed_reader() {
	let packed = r#"eval(function(p,a,c,k,e,d){return p;}('5 3(){0 1="//2.4/001.9";0 6=["/a.7","/b.7"];}0 d;',20,20,'var|pix|img|dm5imagefun|org|function|pvalue|jpg'.split('|'),0,{}))"#;
	assert_eq!(
		unpack(packed).unwrap(),
		r#"function dm5imagefun(){var pix="//img.org/001.9";var pvalue=["/a.jpg","/b.jpg"];}var d;"#
	);
	assert_eq!(
		image_url(packed),
		Some("https://img.org/001.9/a.jpg".into())
	);
	assert_eq!(image_url(""), None);

	let list = r#"<script>eval(function(p,a,c,k,e,d){return p;}('0 1=[\'//2/3.4\',\'//2/A.4\'];0 x=[1];',62,37,'var|newImgs|host|p1|jpg||||||||||||||||||||||||||||||||p2'.split('|'),0,{}))</script>"#;
	let urls: Vec<String> = image_list(list)
		.unwrap()
		.into_iter()
		.map(|page| match page.content {
			PageContent::Url(url, None) => url,
			_ => panic!("page is not an image"),
		})
		.collect();
	assert_eq!(urls, ["https://host/p1.jpg", "https://host/p2.jpg"]);
	assert!(image_list("<script>var a;</script>").is_none());
	assert!(image_list("<script>eval(function(p,a,c,k,e,d){return p;}('0 1=[];',62,2,'var|newImgs'.split('|'),0,{}))</script>").is_none());

	let script = "var chapterid =33037; var imagecount=88;";
	assert_eq!(script_number(script, "chapterid"), Some(33037));
	assert_eq!(script_number(script, "imagecount"), Some(88));
	assert_eq!(script_number(script, "missing"), None);
}

#[aidoku_test]
fn review_home_order_and_page_sizes() {
	let item = |name: &str| {
		format!(
			"<li><a href=\"/manga/{name}/\" title=\"{name}\"><img src=\"http://img/a.jpg\"></a></li>"
		)
	};
	let rows: String = [
		"Trending Manga",
		"New Manga Releases",
		"Recommended",
		"Hot Manga Releases",
	]
	.into_iter()
	.map(|heading| {
		format!(
			"<div class=\"manga-list\"><div class=\"manga-list-title\">{heading}<a><img></a></div><ul class=\"manga-list-2\">{}</ul></div>",
			item(heading)
		)
	})
	.collect();
	let home = Html::parse(format!(
		"{rows}<div id=\"rank_list\"><div class=\"swiper-slide\">{}</div><div class=\"swiper-slide\">{}</div><div class=\"swiper-slide\">{}</div></div>",
		item("week1"),
		item("week2"),
		item("month1")
	))
	.unwrap();
	let latest = Html::parse("<ul class=\"manga-list-4-list\"><li><a href=\"/manga/a/\" title=\"A\"><img src=\"http://img/a.jpg\"></a><p class=\"manga-list-4-item-subtitle\">1 New Chapter <span>13 minute ago</span></p><ul class=\"manga-list-4-item-part\"><li><a href=\"/manga/a/c028/1.html\">Ch.028</a></li></ul></li></ul>").unwrap();
	let layout = layout(Some(&home), Some(&latest));
	let found: Vec<_> = layout
		.components
		.iter()
		.map(|component| {
			let (kind, size, names) = match &component.value {
				HomeComponentValue::Scroller { entries, .. } => {
					("scroller", None, entries[0].title.clone())
				}
				HomeComponentValue::MangaList {
					ranking: true,
					page_size,
					entries,
					..
				} => (
					"ranked",
					*page_size,
					entries
						.iter()
						.map(|link| link.title.as_str())
						.collect::<Vec<_>>()
						.join(","),
				),
				HomeComponentValue::MangaChapterList {
					page_size, entries, ..
				} => {
					assert_eq!(entries[0].chapter.chapter_number, Some(28.0));
					assert!(entries[0].chapter.date_uploaded.is_some());
					("latest", *page_size, entries[0].manga.title.clone())
				}
				_ => panic!("unexpected component"),
			};
			(
				component.title.clone().unwrap_or_default(),
				kind,
				size,
				names,
			)
		})
		.collect();
	let expected = [
		("Hot Manga Releases", "scroller", None, "Hot Manga Releases"),
		("Recommended", "scroller", None, "Recommended"),
		("New Manga Releases", "scroller", None, "New Manga Releases"),
		("Latest Updates", "latest", Some(4), "A"),
		("Trending Manga", "scroller", None, "Trending Manga"),
		("Ranking (Weekly)", "ranked", Some(4), "week1,week2"),
	]
	.map(|(title, kind, size, names)| (title.to_string(), kind, size, names.to_string()));
	assert_eq!(found, expected);
}

#[aidoku_test]
fn live_home() {
	let home = MangaHere::new().get_home().unwrap();
	assert_eq!(home.components.len(), 6);
	for component in home.components {
		let title = component.title.unwrap_or_default();
		let count = match component.value {
			HomeComponentValue::Scroller { entries, .. }
			| HomeComponentValue::MangaList { entries, .. } => {
				assert!(entries.iter().all(|link| link.subtitle.is_none()));
				entries.len()
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert!(entries.iter().all(|entry| {
					entry.chapter.chapter_number.is_some() && entry.chapter.date_uploaded.is_some()
				}));
				entries.len()
			}
			_ => panic!("unexpected component"),
		};
		let least = if title == "Ranking (Weekly)" { 10 } else { 5 };
		assert!(count >= least, "{title} has {count}");
	}
}

// The site keeps linking some series after removing them.
#[aidoku_test]
fn live_home_series_open() {
	let source = MangaHere::new();
	let mut keys = BTreeSet::new();
	for component in source.get_home().unwrap().components {
		match component.value {
			HomeComponentValue::Scroller { entries, .. }
			| HomeComponentValue::MangaList { entries, .. } => {
				for entry in entries {
					let Some(LinkValue::Manga(manga)) = entry.value else {
						panic!("{} is not a series", entry.title);
					};
					keys.insert(manga.key);
				}
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				keys.extend(entries.into_iter().map(|entry| entry.manga.key));
			}
			_ => panic!("unexpected component"),
		}
	}
	let requests = keys.iter().map(|key| request(&manga_url(key)).unwrap());
	for (key, response) in keys.iter().zip(Request::send_all(requests)) {
		assert_eq!(response.unwrap().status_code(), 200, "{key}");
	}
}

#[aidoku_test]
fn live_listings() {
	let source = MangaHere::new();
	for (id, paged) in [
		("hot", false),
		("recommended", false),
		("trending", false),
		("ranking", false),
		("new", true),
		("latest", true),
	] {
		let listing = || Listing {
			id: id.into(),
			..Default::default()
		};
		let first = source.get_manga_list(listing(), 1).unwrap();
		assert_cards(&first.entries, id);
		assert_eq!(first.has_next_page, paged, "{id}");
		if paged {
			let second = source.get_manga_list(listing(), 2).unwrap();
			assert_cards(&second.entries, id);
			assert_ne!(first.entries[0].key, second.entries[0].key, "{id}");
		}
	}
}

#[aidoku_test]
fn live_filters() {
	let source = MangaHere::new();
	let run = |query: Option<&str>, page: i32, filters: Vec<FilterValue>| {
		source
			.get_search_manga_list(query.map(Into::into), page, filters)
			.unwrap()
	};
	let mut firsts = BTreeSet::new();
	for index in 0..5 {
		let result = run(None, 1, vec![sort(index)]);
		assert_cards(&result.entries, "sort");
		assert!(result.has_next_page);
		firsts.insert(result.entries[0].key.clone());
	}
	assert!(firsts.len() >= 4, "sorts do not differ");

	let first = run(Some("love"), 1, vec![]);
	let second = run(Some("love"), 2, vec![]);
	assert!(first.has_next_page);
	assert_cards(&first.entries, "love");
	assert_ne!(first.entries[0].key, second.entries[0].key);

	for (query, filters) in [
		(Some("gate"), vec![select("status", "completed")]),
		(Some("love"), vec![genres(&["9-romance"], &["3-comedy"])]),
		(None, vec![genres(&["21-sci-fi"], &[])]),
		(None, vec![select("status", "on_going")]),
		(None, vec![select("type", "4"), select("rating", "gt-4")]),
		(None, vec![select("type", "4"), select("rating", "lt-2")]),
		(None, vec![select("type", "4"), text("released", "2005")]),
		(
			None,
			vec![
				select("type", "4"),
				select("released_method", "lt"),
				text("released", "2005"),
			],
		),
		(None, vec![text("author", "boichi")]),
		(None, vec![text("artist", "boichi")]),
	] {
		let context = search_url(query, 1, &filters);
		let entries = run(query, 1, filters).entries;
		assert_cards(&entries, &context);
		if context.contains("st=2") {
			assert!(
				entries
					.iter()
					.all(|entry| entry.status == MangaStatus::Completed)
			);
		}
	}
	assert!(run(Some("zzzzqqqqxxxx"), 1, vec![]).entries.is_empty());
}

#[aidoku_test]
fn live_details_and_chapters() {
	let source = MangaHere::new();
	let manga = source
		.get_manga_update(series("get_backers"), true, true)
		.unwrap();
	assert_eq!(manga.title, "Get Backers");
	assert_eq!(manga.authors, Some(vec!["AOKI Yuuya".into()]));
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.viewer, Viewer::RightToLeft);
	assert!(manga.tags.unwrap().contains(&"Sci-fi".into()));
	let description = manga.description.unwrap();
	assert!(description.starts_with("Blonde, hip"), "{description}");
	assert!(!description.contains("...more"), "{description}");
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 400);
	let keys: BTreeSet<_> = chapters.iter().map(|chapter| &chapter.key).collect();
	assert_eq!(keys.len(), chapters.len());
	let named = chapters
		.iter()
		.find(|chapter| chapter.key == "v20/c001")
		.unwrap();
	assert_eq!(named.title.as_deref(), Some("A Light in the Darkness"));
	assert_eq!(chapters[0].title, None);

	// Adult series show their details only with the cookie.
	let adult = source
		.get_manga_update(series("secret_class"), true, true)
		.unwrap();
	assert_eq!(adult.viewer, Viewer::Webtoon);
	assert!(!adult.chapters.unwrap().is_empty());
	assert!(
		source
			.get_manga_update(series("no_such_series_here"), true, true)
			.is_err()
	);
}

#[aidoku_test]
fn live_pages() {
	let source = MangaHere::new();
	let pages = |manga: &str, chapter: &str| {
		source.get_page_list(
			series(manga),
			Chapter {
				key: chapter.into(),
				..Default::default()
			},
		)
	};
	let fetch = |page: Page| {
		let PageContent::Url(url, context) = page.content else {
			panic!("page is not an image");
		};
		let lazy = context.is_some();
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
		lazy
	};
	for (manga, chapter, count, lazy) in [
		("magic_emperor", "c001", 1, false),
		("secret_class", "c001", 21, false),
		("yancha_gal_no_anjou_san", "c001", 17, true),
	] {
		let pages = pages(manga, chapter).unwrap();
		assert!(pages.len() >= count, "{manga} has {}", pages.len());
		assert_eq!(
			fetch(pages.into_iter().next_back().unwrap()),
			lazy,
			"{manga}"
		);
	}
	// The site withholds this one.
	assert!(pages("vinland_saga", "v01/c001").is_err());
}

#[aidoku_test]
fn live_links() {
	let source = MangaHere::new();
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
			.handle_deep_link("https://newm.mangahere.cc/manga/gate/".into())
			.unwrap(),
		Some(DeepLinkResult::Manga { key: "gate".into() })
	);
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}/hot/")).unwrap(),
		None
	);
	let pasted = source
		.get_search_manga_list(Some(format!("{BASE_URL}/manga/gate/")), 1, vec![])
		.unwrap();
	assert_eq!(pasted.entries.len(), 1);
	assert_cards(&pasted.entries, "pasted link");
}
