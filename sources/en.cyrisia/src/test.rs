use crate::{
	BASE_URL, Cyrisia, PAGE_SIZE,
	epub::Section,
	helpers::{
		Volume, content_rating, display_title, has_label, library, normalize, parse_chapter_label,
		parse_volume_label, sort_volumes, viewer,
	},
	home,
	markdown::{self, Styles},
	models::{BLOCKED, Kind, Metadata, Picks, Series, Updates},
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	ImageRequestProvider, Listing, ListingProvider, Manga, MangaStatus, PageContent, Source,
	Viewer,
	alloc::{String, Vec, string::ToString, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		html::Html,
		net::Request,
	},
	prelude::*,
};
use aidoku_test::aidoku_test;
use serde_json::{Value, json};

const BOOKWORM: &str = "Ascendance of a Bookworm";
const MUSHOKU: &str = "Mushoku Tensei";
const REZERO: &str = "ReZero - Starting Life in Another World";

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn series(name: &str, kind: &str, week: u32, labels: &[&str]) -> Series {
	let mut series: Series = serde_json::from_value(json!({
		"name": name,
		"kind": kind,
		"epubs": ["00001 - Chapter 1.txt"],
		"count": 1,
		"updated": 1,
		"week": week,
		"mature": labels.contains(&"Adult"),
	}))
	.expect("series");
	series.metadata = Metadata {
		genres: labels.iter().map(|label| label.to_string()).collect(),
		status: "ongoing".into(),
		..Default::default()
	};
	series
}

fn picks(names: &[&str]) -> Picks {
	serde_json::from_value(json!({ "ok": true, "series": names })).expect("picks")
}

fn updates(items: &[(&str, u32)]) -> Updates {
	let items: Vec<Value> = items
		.iter()
		.map(|(name, count)| {
			json!({
				"name": name,
				"added_volumes": count,
				"added_at": "2027-01-02T08:19:44.388194+00:00",
			})
		})
		.collect();
	serde_json::from_value(json!({ "series": items })).expect("updates")
}

fn labels(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let owned = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: owned(included),
		excluded: owned(excluded),
	}
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
	}
}

fn update(key: &str, details: bool, chapters: bool) -> aidoku::Result<Manga> {
	Cyrisia::new().get_manga_update(
		Manga {
			key: key.into(),
			..Default::default()
		},
		details,
		chapters,
	)
}

fn pages(series: &str, file: &str) -> aidoku::Result<Vec<aidoku::Page>> {
	Cyrisia::new().get_page_list(
		Manga {
			key: series.into(),
			..Default::default()
		},
		Chapter {
			key: file.into(),
			..Default::default()
		},
	)
}

fn text(series: &str, file: &str) -> String {
	let mut pages = pages(series, file).expect("pages");
	assert_eq!(pages.len(), 1, "the text reader needs a single page");
	match pages.remove(0).content {
		PageContent::Text(text) => text,
		_ => panic!("{series} is not text"),
	}
}

#[aidoku_test]
fn review_chapter_labels() {
	for (label, volume, number, title) in [
		("Chapter 1", None, Some(1.0), None),
		("vol 1 · Chapter 2.1", Some(1.0), Some(2.1), None),
		(
			"Chapter 1: Nightmare Begins",
			None,
			Some(1.0),
			Some("Nightmare Begins"),
		),
		(
			"Chapter 3289 Broken Covenant",
			None,
			Some(3289.0),
			Some("Broken Covenant"),
		),
		("Chapter 162 [1 more]", None, Some(162.0), Some("[1 more]")),
		("185 - Admire", None, Some(185.0), Some("Admire")),
		("Prologue", None, None, Some("Prologue")),
		("100 Days Later", None, None, Some("100 Days Later")),
	] {
		let parsed = parse_chapter_label(label);
		assert_eq!(
			(parsed.0, parsed.1, parsed.2.as_deref()),
			(volume, number, title),
			"{label}"
		);
	}
}

#[aidoku_test]
fn review_volume_labels() {
	for (file, series, number, name, publisher) in [
		(
			"86 - Volume 01 [Yen Press][Kobo].epub",
			"86",
			Some(1.0),
			"Volume 1",
			Some("Yen Press"),
		),
		(
			"Chitose - Volume 06.5 [Yen Press]{v2}[Kobo].epub",
			"Chitose",
			Some(6.5),
			"Volume 6.5",
			Some("Yen Press"),
		),
		(
			"Bakemono - Volume 01 - Bakemonogatari (Part 1) [Vertical].epub",
			"Bakemono",
			Some(1.0),
			"Volume 1, Bakemonogatari (Part 1)",
			Some("Vertical"),
		),
		(
			"Bookworm - Part 5 Avatar of a Goddess v10 [J-Novel Club].epub",
			"Bookworm",
			Some(10.0),
			"Part 5 Avatar of a Goddess, Volume 10",
			Some("J-Novel Club"),
		),
		(
			"Slime - Volume 03 [Yen Press].epub",
			"Slime (Light Novel)",
			Some(3.0),
			"Volume 3",
			Some("Yen Press"),
		),
		(
			"Bookworm - Short Story Collection 02 [J-Novel Club].epub",
			"Bookworm",
			None,
			"Short Story Collection 02",
			Some("J-Novel Club"),
		),
		(
			"Omnibus - Volume 01-02 [Kodansha].epub",
			"Omnibus",
			None,
			"Volume 01-02",
			Some("Kodansha"),
		),
		(
			"Archmage [Book 1].epub",
			"Archmage",
			Some(1.0),
			"Volume 1",
			None,
		),
		(
			"Moscow 2160, Vol. 1.epub",
			"Moscow 2160",
			Some(1.0),
			"Volume 1",
			None,
		),
		("Sahan.epub", "Sahan", None, "", None),
		(
			"Kokoro - Complete [Dover Publications].epub",
			"Kokoro",
			None,
			"Complete",
			Some("Dover Publications"),
		),
		(
			"I'm the Hero - Vol 14 [Yen Press].epub",
			"I’m The Hero",
			Some(14.0),
			"Volume 14",
			Some("Yen Press"),
		),
		(
			"Re-ZERO -Starting Life in Another World- - Short Story Collection 01 [Yen Press].epub",
			REZERO,
			None,
			"Short Story Collection 01",
			Some("Yen Press"),
		),
	] {
		let volume = parse_volume_label(file, series);
		assert_eq!(
			(
				volume.number,
				volume.name().as_str(),
				volume.publisher.as_deref()
			),
			(number, name, publisher),
			"{file}"
		);
	}
}

// Numbered volumes in order, each part by itself, then the extras
#[aidoku_test]
fn review_volume_order() {
	let sorted = |series: &str, files: &[&str]| -> Vec<String> {
		let mut volumes: Vec<(String, Volume)> = files
			.iter()
			.map(|file| (file.to_string(), parse_volume_label(file, series)))
			.collect();
		sort_volumes(&mut volumes);
		volumes.iter().map(|(_, volume)| volume.name()).collect()
	};
	assert_eq!(
		sorted(
			REZERO,
			&[
				"Re-ZERO -Starting Life in Another World- - Short Story Collection 01 [Yen Press].epub",
				"ReZero - Starting Life in Another World - Vol 29 [Yen Press].epub",
				"ReZero - Starting Life in Another World - Short Story Compendium 01.epub",
				"ReZero - Starting Life in Another World - Volume 01 [Yen Press].epub",
				"ReZero - Starting Life in Another World - Volume 10 [Yen Press].epub",
				"ReZero - Starting Life in Another World - Volume 02 [Yen Press].epub",
			]
		),
		[
			"Volume 1",
			"Volume 2",
			"Volume 10",
			"Volume 29",
			"Short Story Collection 01",
			"Short Story Compendium 01",
		]
	);
	assert_eq!(
		sorted(
			"Bookworm",
			&[
				"Bookworm - Fanbook 01.epub",
				"Bookworm - Part 1 Daughter v01.epub",
				"Bookworm - Part 1 Daughter v02.epub",
				"Bookworm - Part 2 Apprentice v01.epub",
			]
		),
		[
			"Part 1 Daughter, Volume 1",
			"Part 1 Daughter, Volume 2",
			"Part 2 Apprentice, Volume 1",
			"Fanbook 01",
		]
	);
}

#[aidoku_test]
fn review_section_keys() {
	const FILE: &str = "A #1 - Volume 01 [X].epub";
	let key = format!("{FILE}#5-7-2-3");
	let (file, section) = Section::from_key(&key);
	assert_eq!(file, FILE);
	let section = section.expect("section");
	assert_eq!(section.key(file), key);
	assert!(Section::from_key(FILE).1.is_none());

	// Every paragraph is in one part, in order
	let text = (0..50)
		.map(|index| format!("Paragraph {index}"))
		.collect::<Vec<_>>()
		.join("\n\n");
	let parts: Vec<String> = (1..=3)
		.map(|part| {
			Section::from_key(&format!("{FILE}#0-1-{part}-3"))
				.1
				.expect("part")
				.cut(&text)
		})
		.collect();
	assert!(parts.iter().all(|part| !part.is_empty()));
	assert_eq!(parts.join("\n\n"), text);
}

// An empty answer, which is what the app's cache can hold, is asked for again
#[aidoku_test]
fn live_empty_library_recovers() {
	let empty = |path: &str| {
		let response = Request::head(format!("{BASE_URL}/api/{path}"))
			.expect("url")
			.send()
			.expect("response");
		assert!(response.get_data().unwrap_or_default().is_empty());
		response
	};
	let library = library(
		&mut ["bookshelf", "metadata-all"]
			.map(|path| Ok(empty(path)))
			.into_iter(),
	)
	.expect("library");
	assert!(library.len() > 70_000);
}

#[aidoku_test]
fn review_novels_are_labelled_once() {
	assert_eq!(display_title("86", Kind::LightNovel, true), "86 (Novel)");
	assert_eq!(display_title("86", Kind::LightNovel, false), "86");
	assert_eq!(
		display_title("Overgeared (Web Novel)", Kind::WebNovel, true),
		"Overgeared (Web Novel)"
	);
	assert_eq!(display_title("Blue Lock", Kind::Comic, true), "Blue Lock");
}

#[aidoku_test]
fn review_search_rank() {
	let mut item = series("I'm Not a Hero!", "webnovel", 0, &["Isekai"]);
	item.metadata.aliases = "Boku wa Yuusha\nHero Denied".into();
	for (query, rank) in [
		("im not a hero", Some(0)),
		("hero denied", Some(0)),
		("I’m not", Some(1)),
		("yuusha", Some(2)),
		("isekai", Some(3)),
		("dragon", None),
	] {
		assert_eq!(item.rank(&normalize(query)), rank, "{query}");
	}
}

#[aidoku_test]
fn review_ratings_and_viewers() {
	let own =
		|labels: &[&str]| -> Vec<String> { labels.iter().map(|label| label.to_string()).collect() };
	assert_eq!(
		content_rating(own(&["Drama", "adult"]).iter()),
		ContentRating::NSFW
	);
	assert_eq!(
		content_rating(own(&["Ecchi"]).iter()),
		ContentRating::Suggestive
	);
	assert_eq!(
		content_rating(own(&["Drama"]).iter()),
		ContentRating::Unknown
	);
	assert_eq!(viewer(Kind::Comic, &own(&["Manhwa"])), Viewer::Webtoon);
	assert_eq!(viewer(Kind::Comic, &own(&["Drama"])), Viewer::RightToLeft);
	assert_eq!(viewer(Kind::WebNovel, &own(&["Manhwa"])), Viewer::Unknown);
}

// The order, row styles and content the owner asked for. The runner can't read the rows' ISO dates.
#[aidoku_test]
fn review_home_rows() {
	let library = [
		series("First", "webnovel", 1, &["Fantasy", "Action"]),
		series("Second", "ln", 9, &[]),
		series("Third", "comic", 5, &[]),
	];
	let layout = home::layout(
		&library,
		&picks(&["Third", "First", "Gone"]),
		updates(&[("Second", 1), ("First", 5)]),
	);
	let titles: Vec<&str> = layout
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect();
	assert_eq!(
		titles,
		[
			"Cyrisia's Picks",
			"Popular",
			"Trending This Week",
			"Latest Updates"
		]
	);
	let names = |index: usize| -> Vec<String> {
		match &layout.components[index].value {
			HomeComponentValue::BigScroller { entries, .. } => {
				entries.iter().map(|manga| manga.title.clone()).collect()
			}
			HomeComponentValue::Scroller { entries, .. } => {
				entries.iter().map(|link| link.title.clone()).collect()
			}
			HomeComponentValue::MangaChapterList { entries, .. } => entries
				.iter()
				.map(|entry| {
					format!(
						"{} {}",
						entry.manga.title,
						entry.chapter.title.as_deref().unwrap_or_default()
					)
				})
				.collect(),
			_ => panic!("unexpected row"),
		}
	};
	assert!(matches!(
		layout.components[0].value,
		HomeComponentValue::BigScroller { .. }
	));
	assert!(matches!(
		layout.components[3].value,
		HomeComponentValue::MangaChapterList { .. }
	));
	assert_eq!(names(0), ["Third", "First (Novel)"]);
	assert_eq!(names(1), ["First (Novel)", "Second (Novel)", "Third"]);
	assert_eq!(names(2), ["Second (Novel)", "Third", "First (Novel)"]);
	assert_eq!(
		names(3),
		["Second (Novel) +1 Volume", "First (Novel) +5 Chapters"]
	);
	let HomeComponentValue::BigScroller { entries, .. } = &layout.components[0].value else {
		panic!("the picks are not a big scroller");
	};
	assert_eq!(
		entries[1].tags,
		Some(vec!["Action".into(), "Fantasy".into()])
	);
	assert_eq!(entries[1].status, MangaStatus::Ongoing);
}

#[aidoku_test]
fn review_settings_reach_every_row() {
	let library = [
		series("Plain", "webnovel", 1, &[]),
		series("Adult", "comic", 2, &["Adult"]),
		series("Machine", "webnovel", 3, &["MTL"]),
	];
	let rows = || -> Vec<usize> {
		home::layout(
			&library,
			&picks(&["Plain", "Adult", "Machine"]),
			updates(&[("Plain", 1), ("Adult", 1), ("Machine", 1)]),
		)
		.components
		.iter()
		.map(|component| match &component.value {
			HomeComponentValue::BigScroller { entries, .. } => entries.len(),
			HomeComponentValue::Scroller { entries, .. } => entries.len(),
			HomeComponentValue::MangaChapterList { entries, .. } => entries.len(),
			_ => 0,
		})
		.collect()
	};
	assert_eq!(rows(), [2; 4], "mature is hidden and MTL shown by default");
	switch("showMature", true);
	assert_eq!(rows(), [3; 4]);
	switch("hideMtl", true);
	assert_eq!(rows(), [2; 4]);
	switch("showMature", false);
	assert_eq!(rows(), [1; 4]);
}

#[aidoku_test]
fn review_resources_match_the_request() {
	let source: Value = serde_json::from_str(include_str!("../res/source.json")).expect("source");
	let names: Vec<&str> = source["listings"]
		.as_array()
		.expect("listings")
		.iter()
		.filter_map(|listing| listing["name"].as_str())
		.collect();
	assert_eq!(names, ["Light Novels", "Web Novels", "Comics"]);

	let settings: Value =
		serde_json::from_str(include_str!("../res/settings.json")).expect("settings");
	let login = &settings[0]["items"][0];
	assert_eq!(login["type"], "login");
	assert_eq!(login["method"], "basic");
	let switches: Vec<(&str, bool)> = settings[1]["items"]
		.as_array()
		.expect("switches")
		.iter()
		.filter_map(|item| Some((item["key"].as_str()?, item["default"].as_bool()?)))
		.collect();
	assert_eq!(
		switches,
		[
			("showMature", false),
			("hideMtl", false),
			("labelNovels", true)
		]
	);

	let filters: Value =
		serde_json::from_str(include_str!("../res/filters.json")).expect("filters");
	for index in [3, 4] {
		assert_eq!(filters[index]["canExclude"], true);
		let options: Vec<String> = filters[index]["options"]
			.as_array()
			.expect("options")
			.iter()
			.filter_map(|option| Some(option.as_str()?.into()))
			.collect();
		assert!(options.len() > 150 && !has_label(options.iter(), &BLOCKED));
	}
}

#[aidoku_test]
fn review_text_is_one_paragraph_per_line() {
	let html = Html::parse(
		"<body><h2>Chapter 1</h2><p>A line\n  wrapped by the <i>book</i>.</p>\
		<p><img src='a.jpg'/></p><div><p><b>Loud</b><br/>1. Not a list [x]</p></div></body>",
	)
	.expect("html");
	assert_eq!(
		markdown::parse(
			&html.select_first("body").expect("body"),
			&Styles::default()
		),
		"## Chapter 1\n\nA line wrapped by the *book*.\n\n**Loud**\n\n1\\. Not a list \\[x\\]"
	);
}

// Headings and drop caps are often bold by style or stylesheet alone
#[aidoku_test]
fn review_styled_text_is_bold() {
	let mut styles = Styles::default();
	styles.add(
		"@media all { .note { color: red } } p.head, h2.big { font-size: 2em; font-weight:bold; }\n\
		.thought { font-style: italic } .plain { font-weight: normal }",
	);
	for (body, expected) in [
		(
			"<p><span><span style=' font-weight: bold; font-size: 1.17em;'>Prologue</span></span></p>\
			<p><span style='font-weight: bold; font-size: 3.00em;'>I</span>\
			<span style='font-weight: bold;'> </span><span>was here</span></p>",
			"**Prologue**\n\n**I** was here",
		),
		(
			"<p><span style='font-weight:700'>W</span>hen</p>",
			"**W**hen",
		),
		(
			"<p class='x head'>Chapter<br/>One</p>",
			"**Chapter**\n\n**One**",
		),
		("<h2 class='big'>One</h2>", "## One"),
		("<p class='plain note'>Plain</p>", "Plain"),
		("<p class='thought'>Huh? <b>No.</b></p>", "*Huh? **No.***"),
		("<p><b>“</b>I see</p>", "“I see"),
		("<p>A <b>Note:</b>text</p>", "A **Note**:text"),
		("<p><b>Note:</b> text</p>", "**Note:** text"),
	] {
		let html = Html::parse(format!("<body>{body}</body>")).expect("html");
		assert_eq!(
			markdown::parse(&html.select_first("body").expect("body"), &styles),
			expected
		);
	}
}

#[aidoku_test]
fn review_deep_links() {
	let open = |path: &str| {
		Cyrisia::new()
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.expect("deep link")
	};
	assert!(matches!(
		open("/series/Ascendance%20of%20a%20Bookworm?tab=1"),
		Some(DeepLinkResult::Manga { key }) if key == BOOKWORM
	));
	assert!(matches!(
		open("/read/Blue%20Lock/Chapter%20001.cbz"),
		Some(DeepLinkResult::Chapter { manga_key, key })
			if manga_key == "Blue Lock" && key == "Chapter 001.cbz"
	));
	assert!(matches!(
		open("/read/86/86%20-%20Volume%2001.epub"),
		Some(DeepLinkResult::Manga { key }) if key == "86"
	));
	for path in ["", "/", "/series/", "/read/Blue%20Lock", "/bookmarks"] {
		assert!(open(path).is_none(), "{path}");
	}
}

#[aidoku_test]
fn live_home() {
	let layout = Cyrisia::new().get_home().expect("home");
	assert_eq!(layout.components.len(), 4);
	for component in layout.components {
		let covers: Vec<Option<String>> = match component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				entries.into_iter().map(|manga| manga.cover).collect()
			}
			HomeComponentValue::Scroller { entries, .. } => {
				entries.into_iter().map(|link| link.image_url).collect()
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				entries.into_iter().map(|entry| entry.manga.cover).collect()
			}
			_ => panic!("unexpected row"),
		};
		println!("{:?} {}", component.title, covers.len());
		// The site has no cover yet for some of its newest series
		assert!(covers.iter().flatten().take(5).any(|cover| {
			let response = Request::get(cover).expect("url").send().expect("cover");
			response.status_code() == 200
		}));
	}
}

#[aidoku_test]
fn live_search() {
	let source = Cyrisia::new();
	let search = |query: Option<&str>, page: i32, filters: Vec<FilterValue>| {
		source
			.get_search_manga_list(query.map(Into::into), page, filters)
			.expect("search")
	};
	let keys = |query: Option<&str>, filters: Vec<FilterValue>| -> Vec<String> {
		search(query, 1, filters)
			.entries
			.into_iter()
			.map(|manga| manga.key)
			.collect()
	};
	let first = search(None, 1, Vec::new());
	let second = search(None, 2, Vec::new());
	assert!(first.has_next_page && second.has_next_page);
	assert_eq!(first.entries.len(), PAGE_SIZE);
	assert!(
		first
			.entries
			.iter()
			.all(|manga| second.entries.iter().all(|other| other.key != manga.key))
	);
	assert_eq!(
		keys(Some("ascendance of a bookworm"), Vec::new())[0],
		BOOKWORM
	);
	assert!(keys(Some("zzqqxxyy"), Vec::new()).is_empty());

	let library = source.library.borrow();
	assert!(library.len() > 70_000);
	assert!(
		library
			.iter()
			.all(|series| { !has_label(series.metadata.labels(), &BLOCKED) })
	);
	let find = |key: &String| {
		library
			.iter()
			.find(|series| series.name == *key)
			.expect("series")
	};
	let in_order = |index: i32, ordered: fn(&Series, &Series) -> bool| {
		let found = keys(None, vec![sort(index)]);
		assert!(
			found
				.windows(2)
				.all(|pair| ordered(find(&pair[0]), find(&pair[1]))),
			"sort {index}: {found:?}"
		);
	};
	in_order(1, |a, b| a.rating >= b.rating);
	in_order(2, |a, b| a.week >= b.week);
	in_order(3, |a, b| a.views >= b.views);
	in_order(4, |a, b| a.favorites >= b.favorites);
	in_order(5, |a, b| a.name.to_lowercase() <= b.name.to_lowercase());
	in_order(6, |a, b| a.name.to_lowercase() >= b.name.to_lowercase());
	in_order(7, |a, b| a.updated >= b.updated);
	in_order(8, |a, b| a.count >= b.count);
	in_order(9, |a, b| a.count <= b.count);

	for (id, kind) in [
		("ln", Kind::LightNovel),
		("webnovel", Kind::WebNovel),
		("comic", Kind::Comic),
	] {
		let found = source
			.get_manga_list(
				Listing {
					id: id.into(),
					..Default::default()
				},
				1,
			)
			.expect("listing")
			.entries;
		assert_eq!(found.len(), PAGE_SIZE);
		assert!(
			found.iter().all(|manga| find(&manga.key).kind == kind),
			"{id}"
		);
	}
	for status in ["ongoing", "completed"] {
		let found = keys(None, vec![select("status", status)]);
		assert!(!found.is_empty());
		assert!(found.iter().all(|key| find(key).metadata.status == status));
	}
	let found = keys(
		None,
		vec![
			labels("genres", &["Slice Of Life", "Comedy"], &["Romance"]),
			labels("tags", &["Isekai"], &["Magic"]),
		],
	);
	assert!(!found.is_empty());
	assert!(found.iter().all(|key| {
		let metadata = &find(key).metadata;
		["Slice of life", "Comedy", "Isekai"]
			.iter()
			.all(|label| metadata.has(label))
			&& !metadata.has("Romance")
			&& !metadata.has("Magic")
	}));

	let adult = || keys(None, vec![labels("genres", &["Adult"], &[])]);
	assert!(adult().is_empty());
	switch("showMature", true);
	assert!(!adult().is_empty());
	switch("hideMtl", true);
	let found = keys(None, vec![select("type", "webnovel"), sort(7)]);
	assert!(found.iter().all(|key| !find(key).metadata.has("MTL")));
	assert!(!keys(None, vec![labels("tags", &["MTL"], &[])]).is_empty());
}

#[aidoku_test]
fn live_filter_options_match_the_site() {
	let source = Cyrisia::new();
	source.load_library().expect("library");
	let library = source.library.borrow();
	let filters: Value =
		serde_json::from_str(include_str!("../res/filters.json")).expect("filters");
	let mut options: Vec<String> = [3, 4]
		.iter()
		.filter_map(|&index: &usize| filters[index]["options"].as_array())
		.flatten()
		.filter_map(|option| Some(option.as_str()?.to_lowercase()))
		.collect();
	options.sort_unstable();
	let mut site: Vec<String> = library
		.iter()
		.flat_map(|series| series.metadata.labels())
		.map(|label| label.to_lowercase())
		.collect();
	site.sort_unstable();
	site.dedup();
	let missing: Vec<&String> = site
		.iter()
		.filter(|label| options.binary_search(label).is_err())
		.collect();
	assert!(missing.is_empty(), "the site has new labels: {missing:?}");
}

#[aidoku_test]
fn live_light_novel() {
	let manga = update(BOOKWORM, true, false).expect("details");
	assert_eq!(manga.title, "Ascendance of a Bookworm (Novel)");
	assert_eq!(manga.status, MangaStatus::Completed);
	assert!(manga.description.expect("description").contains("Myne"));
	assert!(manga.tags.expect("tags").contains(&"Isekai".into()));
}

// The book the app crashed on, when a whole volume was one chapter
#[aidoku_test]
fn live_mushoku_tensei() {
	let chapters = update(MUSHOKU, false, true)
		.expect("chapters")
		.chapters
		.expect("chapters");
	let mut titles: Vec<&str> = chapters
		.iter()
		.filter_map(|chapter| chapter.title.as_deref())
		.collect();
	titles.reverse();
	println!("{}\n{:#?}", titles.len(), &titles[..40]);
	// The app skips chapters it takes for duplicates
	assert!(
		titles
			.iter()
			.enumerate()
			.all(|(index, title)| !titles[index + 1..].contains(title))
	);
	assert_eq!(
		titles[..7],
		[
			"Volume 1 - Color Inserts",
			"Volume 1 - Prologue",
			"Volume 1 - Prologue - Illustrations",
			"Volume 1 - Chapter 1: Is This Another World?",
			"Volume 1 - Chapter 2: The Creeped-Out Maid",
			"Volume 1 - Chapter 3: A Textbook of Magic",
			"Volume 1 - Chapter 3: A Textbook of Magic - Illustrations",
		]
	);
	let volume = |number: u32| {
		titles
			.iter()
			.position(|title| title.starts_with(&format!("Volume {number} - ")))
			.expect("volume")
	};
	assert!((1..26).all(|number| volume(number) < volume(number + 1)));
	assert!(titles.last().expect("last").starts_with("Recollections"));
	assert!(titles.iter().all(|title| !title.contains("  ")));

	let key = |title: &str| {
		chapters
			.iter()
			.find(|chapter| chapter.title.as_deref() == Some(title))
			.expect("chapter")
			.key
			.clone()
	};
	let prologue = text(MUSHOKU, &key("Volume 1 - Prologue"));
	println!("{}", prologue.chars().take(300).collect::<String>());
	assert!(prologue.starts_with("**Prologue**\n\n**I** was a thirty-four-year-old"));
	assert!(!prologue.contains("Is This Another World"));
	let pictures = pages(MUSHOKU, &key("Volume 1 - Color Inserts")).expect("pictures");
	assert_eq!(pictures.len(), 3);

	// A chapter's pictures come right after it
	let illustrated: Vec<usize> = (0..titles.len())
		.filter(|index| {
			titles[*index].starts_with("Volume 1 - ")
				&& titles[*index].ends_with(" - Illustrations")
		})
		.collect();
	println!("{:#?}", &titles[..40]);
	assert!(illustrated.len() > 3);
	for index in &illustrated {
		let chapter = titles[*index].trim_end_matches(" - Illustrations");
		assert!(chapter == "Volume 1" || titles[index - 1].starts_with(chapter));
	}
	// The address earlier versions gave a volume's pictures still opens all of them
	let (file, _) = chapters
		.last()
		.and_then(|chapter| chapter.key.split_once('#'))
		.expect("key");
	let illustrations = pages(MUSHOKU, &format!("{file}#illustrations")).expect("illustrations");
	let gathered: usize = illustrated
		.iter()
		.map(|index| {
			pages(MUSHOKU, &key(titles[*index]))
				.expect("pictures")
				.len()
		})
		.sum();
	println!("{gathered} pictures after their chapters");
	let gallery = pages(MUSHOKU, &key("Volume 1 - Character Design Concept Gallery"));
	// The cover is left out
	let listed = gathered + pictures.len() + gallery.expect("gallery").len() + 1;
	println!("{listed} of {}", illustrations.len());
	assert!(listed >= illustrations.len());
	println!("{} illustrations", illustrations.len());
	assert!(illustrations.len() > 10);
	let url = |page: &aidoku::Page| match &page.content {
		PageContent::Url(url, Some(headers)) => (url.clone(), headers.clone()),
		content => panic!("{content:?}"),
	};
	let urls: Vec<String> = illustrations.iter().map(|page| url(page).0).collect();
	assert!(pictures.iter().all(|page| urls.contains(&url(page).0)));
	assert!((1..urls.len()).all(|index| !urls[index..].contains(&urls[index - 1])));
	for page in [&illustrations[0], &illustrations[illustrations.len() - 1]] {
		let (url, headers) = url(page);
		let data = Cyrisia::new()
			.get_image_request(url, Some(headers))
			.expect("request")
			.data()
			.expect("picture");
		let picture = crate::epub::unpack(&data, data.len()).expect("picture");
		assert!(picture.len() > 20_000 && data.len() < 5_000_000);
		assert!(picture.starts_with(b"\xFF\xD8\xFF") || picture.starts_with(b"\x89PNG"));
	}
}

// Turned off, the volumes keep every chapter but the added one
#[aidoku_test]
fn live_illustrations_setting() {
	let titles = || -> Vec<String> {
		update("The Mimosa Confessions", false, true)
			.expect("chapters")
			.chapters
			.expect("chapters")
			.into_iter()
			.filter_map(|chapter| chapter.title)
			.collect()
	};
	let mut shown = titles();
	println!("{shown:#?}");
	assert!(
		shown
			.iter()
			.any(|title| title.ends_with(" - Illustrations"))
	);
	switch("showIllustrations", false);
	let hidden = titles();
	shown.retain(|title| !title.ends_with(" - Illustrations"));
	assert_eq!(shown, hidden);
}

// Turned on, each volume is one chapter with its illustrations after it, and opens whole
#[aidoku_test]
fn live_whole_volumes_setting() {
	let chapters = || {
		update("The Mimosa Confessions", false, true)
			.expect("chapters")
			.chapters
			.expect("chapters")
	};
	let split = chapters();
	switch("wholeVolumes", true);
	let whole = chapters();
	switch("wholeVolumes", false);
	let (pictures, volumes): (Vec<&Chapter>, Vec<&Chapter>) = whole
		.iter()
		.partition(|chapter| chapter.key.ends_with(".epub#illustrations"));
	assert!(!volumes.is_empty() && volumes.len() == pictures.len());
	assert!(split.len() > whole.len() * 2);
	let volume = volumes.last().expect("a volume");
	assert!(volume.key.ends_with(".epub"), "{}", volume.key);
	let text = text("The Mimosa Confessions", &volume.key);
	println!("{:?} {}", volume.title, text.len());
	assert!(text.len() > 200_000);
}

// Books from different publishers, whose files are laid out differently
#[aidoku_test]
fn live_epub_layouts() {
	for series in [
		"Kokoro",
		"The Mimosa Confessions",
		"Disney Twisted-Wonderland",
		"The Wrong Way to Use Healing Magic",
	] {
		let chapters = update(series, false, true)
			.expect("chapters")
			.chapters
			.expect("chapters");
		let first = &chapters.last().expect("first").key;
		let (file, _) = Section::from_key(first);
		let volume: Vec<&Chapter> = chapters
			.iter()
			.rev()
			.filter(|chapter| Section::from_key(&chapter.key).0 == file)
			.collect();
		println!("== {file}: {} of {}", volume.len(), chapters.len());
		assert!(volume.len() > 1, "{file}");
		let middle = volume[volume.len() / 2];
		let text = text(series, &middle.key);
		println!(
			"{:?}: {} bytes\n{}",
			middle.title,
			text.len(),
			text.chars().take(300).collect::<String>()
		);
		assert!(text.len() > 1_000 && text.len() < 130_000, "{file}");
	}
}

// Where each publisher's pictures end up
#[aidoku_test]
fn live_illustration_places() {
	for series in [
		"Bride of the Barrier Master",
		"Occultic Nine",
		"Thousand Autumns",
		"World Teacher",
	] {
		let chapters = update(series, false, true)
			.expect("chapters")
			.chapters
			.expect("chapters");
		let titles: Vec<&str> = chapters
			.iter()
			.rev()
			.filter_map(|chapter| chapter.title.as_deref())
			.collect();
		println!(
			"== {series} {}: {:#?}",
			titles.len(),
			&titles[..40.min(titles.len())]
		);
		assert!(titles.iter().any(|title| title.ends_with("Illustrations")));
		assert!(titles.windows(2).all(|pair| pair[0] != pair[1]));
		for chapter in chapters
			.iter()
			.rev()
			.filter(|chapter| chapter.key.ends_with("#illustrations"))
			.take(3)
		{
			let count = pages(series, &chapter.key).map(|pages| pages.len());
			println!("{:?} {} {count:?}", chapter.title, chapter.key);
			assert!(count.is_ok_and(|count| count > 0));
		}
	}
}

// A publisher's sign-up and welcome pages are no part of a book, and the art after them still is
#[aidoku_test]
fn live_publisher_pages() {
	let chapters = update(REZERO, false, true)
		.expect("chapters")
		.chapters
		.expect("chapters");
	let titles: Vec<&str> = chapters
		.iter()
		.rev()
		.filter_map(|chapter| chapter.title.as_deref())
		.collect();
	println!("{}: {:#?}", titles.len(), &titles[..12]);
	for name in ["Welcome", "Newsletter", "Copyright"] {
		assert!(titles.iter().all(|title| !title.contains(name)), "{name}");
	}
	let insert = chapters
		.iter()
		.rfind(|chapter| chapter.title.as_deref() == Some("Volume 1 - Insert"))
		.expect("insert");
	assert!(pages(REZERO, &insert.key).expect("pages").len() > 3);
}

#[aidoku_test]
fn live_web_novel() {
	const KEY: &str = "I'm Not a Supernatural Entity!";
	let manga = update(KEY, false, true).expect("chapters");
	let chapters = manga.chapters.expect("chapters");
	let first = chapters.last().expect("first chapter");
	assert_eq!(first.chapter_number, Some(1.0));
	assert_eq!(first.title.as_deref(), Some("Small Merchandise Store"));
	assert!(
		chapters
			.windows(2)
			.all(|pair| pair[0].chapter_number > pair[1].chapter_number)
	);
	let text = text(KEY, &first.key);
	println!("{}", &text.chars().take(400).collect::<String>());
	assert!(text.len() > 2_000);
}

#[aidoku_test]
fn live_comics() {
	for (series, file, hosted) in [
		("Blue Lock", "Chapter 001.cbz", false),
		(
			"Mabarai-san Hunts Me Down",
			"Vol 01 - Chapter 001.cbz",
			true,
		),
	] {
		let mut pages = pages(series, file).expect("pages");
		assert!(pages.len() > 10);
		let PageContent::Url(url, context) = pages.swap_remove(1).content else {
			panic!("not an image page");
		};
		assert_eq!(url.starts_with(BASE_URL), hosted, "{url}");
		let response = Cyrisia::new()
			.get_image_request(url, context)
			.expect("request")
			.send()
			.expect("image");
		assert_eq!(response.status_code(), 200);
		assert!(response.get_data().expect("data").len() > 5_000);
	}
	let manga = update("Mabarai-san Hunts Me Down", true, true).expect("details");
	assert_ne!(manga.viewer, Viewer::Unknown);
	let chapters = manga.chapters.expect("chapters");
	let first = chapters.last().expect("first");
	assert_eq!(
		(first.volume_number, first.chapter_number),
		(Some(1.0), Some(1.0))
	);
}

#[aidoku_test]
fn live_unknown_series() {
	const KEY: &str = "No Such Series Here";
	let error = update(KEY, true, false).expect_err("details");
	println!("{error:?}");
	assert!(format!("{error:?}").contains("doesn't list"));
	assert!(update(KEY, false, true).is_err());
	assert!(pages(KEY, "Chapter 001.cbz").is_err());
	assert!(pages(KEY, "00001 - Chapter 1.txt").is_err());
	assert!(pages(KEY, "Volume 01.epub").is_err());
}
