use crate::{
	BASE_URL, Bunkobon, PAGE_SIZE,
	helpers::{Section, catalog_query, display_title, release_day, title_case, volume_title},
	markdown::{self, Styles},
	models::{CatalogResponse, Series},
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, HashMap, Home,
	HomeComponentValue, ImageRequest, ImageResponse, Listing, ListingProvider, Manga, MangaStatus,
	PageContent, PageImageProcessor, Source,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::QueryParameters,
	imports::{
		canvas::ImageRef,
		defaults::{DefaultValue, defaults_set},
		html::Html,
	},
	prelude::*,
};
use aidoku_test::aidoku_test;
use serde_json::{Value, json};

const REZERO: &str = "3343/en";

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn select(key: &str, values: &[&str]) {
	defaults_set(
		key,
		DefaultValue::StringArray(values.iter().map(|value| value.to_string()).collect()),
	);
}

fn picks(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let owned = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: owned(included),
		excluded: owned(excluded),
	}
}

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> (Vec<Manga>, bool) {
	let result = Bunkobon::new()
		.get_search_manga_list(query.map(String::from), page, filters)
		.expect("search");
	(result.entries, result.has_next_page)
}

fn categories(entries: &[Manga]) -> Vec<&str> {
	let mut found: Vec<&str> = entries
		.iter()
		.map(|manga| manga.key.split_once('/').expect("category").1)
		.collect();
	found.sort_unstable();
	found.dedup();
	found
}

fn manga(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

fn update(key: &str, details: bool, chapters: bool) -> Manga {
	Bunkobon::new()
		.get_manga_update(manga(key), details, chapters)
		.expect("update")
}

fn open(source: &Bunkobon, series: &str, chapter: String) -> Vec<PageContent> {
	source
		.get_page_list(
			manga(series),
			Chapter {
				key: chapter,
				..Default::default()
			},
		)
		.expect("pages")
		.into_iter()
		.map(|page| page.content)
		.collect()
}

fn text(mut pages: Vec<PageContent>) -> String {
	assert_eq!(pages.len(), 1);
	match pages.remove(0) {
		PageContent::Text(text) => text,
		_ => panic!("not text"),
	}
}

fn series() -> Value {
	json!({
		"id": 1,
		"title": "Sword & Spoon",
		"publication_status": "stalled",
		"book_description": { "description": "", "description_ja": "日本語" },
		"books": [
			{ "id": 10, "title": "Sword & Spoon", "c_release_date": 20140199, "c_release_dates": { "ja": 20140199 } },
			{ "id": 11, "title": "Sword & Spoon 2: Soup", "c_release_date": 20150225, "c_release_dates": { "en": 20160719, "ja": 20150225 } },
			{ "id": 12, "title": "Sword & Spoon, Vol. 3", "c_release_date": null },
		],
		"staff": [
			{ "role_type": "author", "name": "山田", "romaji": "Yamada" },
			{ "role_type": "author", "name": "山田", "romaji": "Yamada" },
			{ "role_type": "translator", "name": "Someone", "romaji": null },
			{ "role_type": "artist", "name": "Mika", "romaji": null },
		],
		"tags": [
			{ "name": "ecchi", "ttype": "tag" },
			{ "name": "action", "ttype": "genre" },
			{ "name": "action", "ttype": "tag" },
		],
	})
}

fn parsed() -> Series {
	serde_json::from_value(series()).expect("series")
}

#[aidoku_test]
fn review_sections() {
	let keys = || -> Vec<String> {
		Section::all()
			.iter()
			.map(|section| section.key("10"))
			.collect()
	};
	assert_eq!(
		keys(),
		[
			"10/1-5",
			"10/2-5",
			"10/3-5",
			"10/4-5",
			"10/5-5",
			"10/illustrations"
		]
	);
	for key in keys() {
		let (book, section) = Section::from_key(&key);
		assert_eq!(section.key(book), key);
	}
	switch("wholeVolumes", true);
	assert_eq!(keys(), ["10", "10/illustrations"]);
	assert_eq!(Section::from_key("10"), ("10", Section::Part(1, 1)));
	switch("showIllustrations", false);
	assert_eq!(keys(), ["10"]);
}

#[aidoku_test]
fn review_chapters() {
	let chapters = parsed().take_chapters("en");
	let titles: Vec<&str> = chapters
		.iter()
		.filter_map(|chapter| chapter.title.as_deref())
		.collect();
	assert_eq!(titles.len(), 18);
	assert_eq!(titles[0], "Vol. 3 - Illustrations");
	assert_eq!(titles[1], "Vol. 3 - Part 5");
	assert_eq!(titles[5], "Vol. 3 - Part 1");
	assert_eq!(titles[6], "Volume 2: Soup - Illustrations");
	assert_eq!(titles[17], "Sword & Spoon - Part 1");
	assert!(chapters.iter().all(
		|chapter| chapter.language.as_deref() == Some("en") && chapter.volume_number.is_none()
	));
	let japanese = parsed().take_chapters("jp");
	assert_eq!(japanese[6].language.as_deref(), Some("ja"));
	assert_eq!(release_day(20160719), "2016-07-19");
	assert_eq!(release_day(20140199), "2014-01-01");
	assert_eq!(release_day(20141200), "2014-12-01");
}

#[aidoku_test]
fn review_details() {
	let manga = parsed().into_manga("ut", true);
	assert_eq!(manga.key, "1/ut");
	assert_eq!(manga.title, "Sword & Spoon (Unofficial)");
	assert_eq!(manga.authors, Some(vec!["Yamada".into()]));
	assert_eq!(manga.artists, Some(vec!["Mika".into()]));
	assert_eq!(manga.description.as_deref(), Some("日本語"));
	assert_eq!(manga.status, MangaStatus::Hiatus);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(manga.tags, Some(vec!["Action".into(), "Ecchi".into()]));
	assert_eq!(
		parsed().into_manga("jp", false).authors,
		Some(vec!["山田".into()])
	);
}

#[aidoku_test]
fn review_titles() {
	assert_eq!(display_title("A", "en", true), "A (Official)");
	assert_eq!(display_title("A", "ut", true), "A (Unofficial)");
	assert_eq!(display_title("A", "jp", true), "A (Japanese)");
	assert_eq!(display_title("A", "en", false), "A");
	assert_eq!(
		volume_title("86--EIGHTY-SIX, Vol. 1", "86--EIGHTY-SIX"),
		"Vol. 1"
	);
	assert_eq!(volume_title("Fate(1)", "Fate"), "Volume 1");
	assert_eq!(volume_title("86", "Another"), "86");
	assert_eq!(volume_title("Other: Side", "Another"), "Other: Side");
}

#[aidoku_test]
fn review_query() {
	let query = |categories: &[&str], show_mature| {
		let categories: Vec<String> = categories.iter().map(|name| name.to_string()).collect();
		let mut qs = QueryParameters::new();
		catalog_query(&mut qs, "popular", &categories, show_mature);
		qs.to_string()
	};
	assert_eq!(query(&["en", "ut", "jp"], true), "sort=popular&limit=40");
	assert_eq!(
		query(&["ut"], false),
		"sort=popular&limit=40&exclude_cat=en&exclude_cat=jp&exclude_genre=hentai"
	);
}

#[aidoku_test]
fn review_cleared_settings_show_nothing() {
	select("languages", &[]);
	assert!(search(None, 1, Vec::new()).0.is_empty());
	assert!(
		Bunkobon::new()
			.get_home()
			.expect("home")
			.components
			.is_empty()
	);
	select("languages", &["en"]);
	select("translations", &[]);
	assert!(search(None, 1, Vec::new()).0.is_empty());
}

#[aidoku_test]
fn review_filters_match_details() {
	let filters: Value = serde_json::from_str(include_str!("../res/filters.json")).expect("json");
	let filters = filters.as_array().expect("filters");
	let ids: Vec<&str> = filters
		.iter()
		.filter_map(|filter| filter["id"].as_str())
		.collect();
	assert_eq!(ids, ["sort", "category", "status", "genre", "tag"]);
	// A tapped tag finds its filter by name
	for filter in &filters[3..] {
		let options = filter["options"].as_array().expect("options");
		let ids = filter["ids"].as_array().expect("ids");
		assert_eq!(options.len(), ids.len());
		for (option, id) in options.iter().zip(ids) {
			assert_eq!(
				title_case(id.as_str().expect("id")),
				option.as_str().expect("option")
			);
		}
	}
}

#[aidoku_test]
fn review_readings() {
	let html = Html::parse(
		"<body><p><ruby>魔<rt>ま</rt>法<rt>ほう</rt></ruby>と<ruby>幻想殺し<rp>(</rp>\
		<rt>イマジンブレイカー</rt><rp>)</rp></ruby></p></body>",
	)
	.expect("html");
	assert_eq!(
		markdown::parse(
			&html.select_first("body").expect("body"),
			&Styles::default()
		),
		"魔法と幻想殺し(イマジンブレイカー)"
	);
}

#[aidoku_test]
fn review_cards() {
	let response: CatalogResponse = serde_json::from_value(json!({
		"items": [{ "ranobedbId": 5, "cat": "jp", "lang": "jp", "title": "狼", "genres": ["ecchi", "hentai"] }],
		"total": 1,
	}))
	.expect("catalog");
	let card = response
		.items
		.into_iter()
		.next()
		.expect("card")
		.into_manga(true);
	assert_eq!(card.key, "5/jp");
	assert_eq!(
		card.cover,
		Some(format!("{BASE_URL}/data/jp/covers/5.webp"))
	);
	assert_eq!(card.content_rating, ContentRating::NSFW);
	assert!(card.description.is_none() && card.tags.is_none() && card.authors.is_none());
}

#[aidoku_test]
fn live_home() {
	let layout = Bunkobon::new().get_home().expect("home");
	let rows: Vec<(String, usize)> = layout
		.components
		.iter()
		.map(|component| match &component.value {
			HomeComponentValue::Scroller { entries, .. } => {
				assert!(
					entries
						.iter()
						.all(|link| link.subtitle.is_none() && link.image_url.is_some())
				);
				(component.title.clone().unwrap_or_default(), entries.len())
			}
			_ => panic!("not a scroller"),
		})
		.collect();
	assert_eq!(
		rows,
		[("Trending".into(), 20), ("All-Time Classics".into(), 8)]
	);

	// A category without every classic still has a row
	select("languages", &["en"]);
	select("translations", &["ut"]);
	let layout = Bunkobon::new().get_home().expect("home");
	assert!(layout.components.iter().any(|component| {
		matches!(&component.value, HomeComponentValue::Scroller { entries, .. }
			if entries.iter().all(|link| link.title.ends_with("(Unofficial)")))
	}));
}

#[aidoku_test]
fn live_paging_and_sorts() {
	let (first, more) = search(None, 1, Vec::new());
	let (second, _) = search(None, 2, Vec::new());
	assert!(more && first.len() == PAGE_SIZE as usize);
	assert!(
		second
			.iter()
			.all(|manga| first.iter().all(|other| other.key != manga.key))
	);
	let mut orders: Vec<Vec<String>> = (0..5)
		.map(|index| {
			let sort = FilterValue::Sort {
				id: "sort".into(),
				index,
				ascending: false,
			};
			search(None, 1, vec![sort])
				.0
				.into_iter()
				.map(|manga| manga.key)
				.collect()
		})
		.collect();
	orders.sort_unstable();
	orders.dedup();
	assert_eq!(orders.len(), 5);
}

#[aidoku_test]
fn live_categories() {
	assert_eq!(
		categories(&search(None, 1, Vec::new()).0),
		["en", "jp", "ut"]
	);
	select("languages", &["en"]);
	let (entries, _) = search(None, 1, vec![picks("category", &[], &["en"])]);
	assert_eq!(categories(&entries), ["ut"]);
	assert!(entries[0].title.ends_with("(Unofficial)"));
	// The filter brings back what the settings leave out
	let (entries, _) = search(None, 1, vec![picks("category", &["jp"], &[])]);
	assert_eq!(categories(&entries), ["jp"]);
	select("translations", &["ut"]);
	assert_eq!(categories(&search(None, 1, Vec::new()).0), ["ut"]);
	let (entries, _) = search(None, 1, vec![picks("category", &[], &["ut"])]);
	assert!(entries.is_empty());
}

#[aidoku_test]
fn live_filters() {
	let total = |filters| search(None, 1, filters).0.len();
	// Together these match everything once, so one of them alone matches less
	let (ongoing, _) = search(None, 1, vec![picks("status", &["hiatus"], &[])]);
	assert!(!ongoing.is_empty() && ongoing.len() < PAGE_SIZE as usize);
	assert_eq!(
		total(vec![picks("status", &["hiatus"], &["hiatus"])]),
		0,
		"both ways"
	);
	let (both, _) = search(
		None,
		1,
		vec![
			picks("genre", &["girls love"], &["fantasy"]),
			picks("tag", &["school"], &[]),
		],
	);
	assert!(!both.is_empty());
	let details = update(&both[0].key, true, false);
	let tags = details.tags.expect("tags");
	assert!(tags.iter().any(|tag| tag == "Girls Love"));
	assert!(tags.iter().any(|tag| tag == "School"));
	assert!(!tags.iter().any(|tag| tag == "Fantasy"));
}

#[aidoku_test]
fn live_mature() {
	let hentai = |manga: &Manga| manga.content_rating == ContentRating::NSFW;
	let (shown, _) = search(None, 1, vec![picks("genre", &["hentai"], &[])]);
	assert!(!shown.is_empty() && shown.iter().all(hentai));
	let query = Some("Goetia Shock");
	assert!(search(query, 1, Vec::new()).0.is_empty());
	switch("showMature", true);
	assert!(search(query, 1, Vec::new()).0.iter().any(hentai));
}

#[aidoku_test]
fn live_search() {
	// Its id isn't a number
	let (entries, _) = search(Some("durarara!! sh"), 1, Vec::new());
	assert!(entries.iter().any(|manga| manga.key == "489-sh/en"));
	let manga = update("489-sh/en", true, true);
	assert!(manga.key == "489-sh/en" && manga.chapters.is_some_and(|chapters| chapters.len() > 5));

	let (entries, more) = search(Some("haruhi"), 1, Vec::new());
	assert!(!more);
	assert!(entries.iter().any(|manga| manga.key == "413/en"));
	assert!(
		search(Some("no such title zzz"), 1, Vec::new())
			.0
			.is_empty()
	);
}

#[aidoku_test]
fn live_listings() {
	for (id, found) in [
		("trending", vec!["en", "jp", "ut"]),
		("ut", vec!["ut"]),
		("jp", vec!["jp"]),
	] {
		let result = Bunkobon::new()
			.get_manga_list(
				Listing {
					id: id.into(),
					..Default::default()
				},
				1,
			)
			.expect("listing");
		assert_eq!(categories(&result.entries), found);
	}
}

#[aidoku_test]
fn live_details() {
	let manga = update(REZERO, true, true);
	assert_eq!(
		manga.title,
		"Re:ZERO -Starting Life in Another World- (Official)"
	);
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.authors, Some(vec!["Nagatsuki Tappei".into()]));
	let chapters = manga.chapters.expect("chapters");
	let oldest: Vec<&str> = chapters
		.iter()
		.rev()
		.take(7)
		.filter_map(|chapter| chapter.title.as_deref())
		.collect();
	assert_eq!(
		oldest,
		[
			"Vol. 1 - Part 1",
			"Vol. 1 - Part 2",
			"Vol. 1 - Part 3",
			"Vol. 1 - Part 4",
			"Vol. 1 - Part 5",
			"Vol. 1 - Illustrations",
			"Vol. 2 - Part 1",
		]
	);
	let japanese = update("3343/jp", true, false);
	assert!(japanese.title.ends_with("(Japanese)") && japanese.chapters.is_none());
	assert!(
		Bunkobon::new()
			.get_manga_update(super::test::manga("999999999/en"), true, true)
			.is_err()
	);
}

// One download: the parts together are the whole volume, and its pictures come from the same file
#[aidoku_test]
fn live_volume() {
	let source = Bunkobon::new();
	let parts: Vec<String> = (1..=5)
		.map(|part| text(open(&source, REZERO, format!("12040/{part}-5"))))
		.collect();
	let whole = text(open(&source, REZERO, "12040".into()));
	println!(
		"{:?} of {}",
		parts.iter().map(String::len).collect::<Vec<_>>(),
		whole.len()
	);
	assert!(parts.join("\n\n") == whole);
	assert!(whole.starts_with("PROLOGUE") || whole.contains("WASTE HEAT"));
	assert!(!whole.contains("Yen Press newsletter") && !whole.contains("All rights reserved"));
	assert!(parts.iter().all(|part| part.len() > whole.len() / 10));
	let pictures = open(&source, REZERO, "12040/illustrations".into());
	println!("{} pictures", pictures.len());
	assert!(pictures.len() > 10);
}

// Given as images, these froze the app. Opening the next volume mustn't cost a download for each.
#[aidoku_test]
fn live_pictures() {
	let source = Bunkobon::new();
	let pictures = open(&source, "3768/en", "46622/illustrations".into());
	assert!(pictures.len() > 5);
	text(open(&source, "3768/en", "41629/1-5".into()));
	let mut addresses = Vec::new();
	for picture in pictures {
		let PageContent::Url(url, context) = picture else {
			panic!("not an address")
		};
		let image = source
			.process_page_image(
				ImageResponse {
					code: 200,
					headers: HashMap::new(),
					request: ImageRequest {
						url: Some(url.clone()),
						headers: HashMap::new(),
					},
					image: ImageRef::new(&[]),
				},
				context,
			)
			.expect("picture");
		println!("{} x {} {url}", image.width(), image.height());
		assert!(image.width() > 300.0 && !addresses.contains(&url));
		addresses.push(url);
	}
	assert_eq!(source.books.borrow().len(), 2);
}

#[aidoku_test]
fn live_japanese_volume() {
	let source = Bunkobon::new();
	let part = text(open(&source, "3343/jp", "12040/3-5".into()));
	println!("{} bytes", part.len());
	assert!(part.len() > 40_000);
}

#[aidoku_test]
fn live_unofficial_volume() {
	let source = Bunkobon::new();
	// One long page holds the whole book
	let parts: Vec<String> = (1..=5)
		.map(|part| text(open(&source, "1000104/ut", format!("1000107/{part}-5"))))
		.collect();
	println!("{:?}", parts.iter().map(String::len).collect::<Vec<_>>());
	assert!(parts.iter().all(|part| part.len() > 50_000));
	assert!(
		source
			.get_page_list(
				manga("1000104/ut"),
				Chapter {
					key: "999999999/1-5".into(),
					..Default::default()
				}
			)
			.is_err()
	);
}

#[aidoku_test]
fn live_deep_links() {
	let source = Bunkobon::new();
	let link = |path: &str| {
		source
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.expect("link")
	};
	assert_eq!(
		link("/series/3343/ut?x=1"),
		Some(DeepLinkResult::Manga {
			key: "3343/ut".into()
		})
	);
	assert_eq!(
		link("/book/12156/en"),
		Some(DeepLinkResult::Chapter {
			manga_key: REZERO.into(),
			key: "12156/1-5".into()
		})
	);
	assert_eq!(link("/info"), None);
	assert_eq!(link("/recent/all"), None);
}
