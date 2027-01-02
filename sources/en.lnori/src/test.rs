use crate::{
	BASE_URL, LNori, PAGE_SIZE, book,
	helpers::{parse_volume_label, title_case, volumes},
	home, markdown,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Listing, ListingProvider, Manga, Page, PageContent, Source,
	alloc::{String, Vec, string::ToString, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		html::Html,
		net::Request,
	},
	prelude::*,
};
use aidoku_test::aidoku_test;

const BOOKWORM: &str = "4239/ascendance-of-a-bookworm-ill-do-anything-to-become-a-librarian";

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> Vec<Manga> {
	LNori::new()
		.get_search_manga_list(query.map(Into::into), 1, filters)
		.expect("search failed")
		.entries
}

fn switch(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

fn genres(names: &[&str]) -> FilterValue {
	FilterValue::MultiSelect {
		id: "genres".into(),
		included: names.iter().map(|name| name.to_string()).collect(),
		excluded: Vec::new(),
	}
}

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
	}
}

fn year(value: &str) -> FilterValue {
	FilterValue::Select {
		id: "year".into(),
		value: value.into(),
	}
}

// Text without the Markdown around it
fn letters(text: &str) -> String {
	let mut output = String::new();
	for (index, part) in text.split("![](").enumerate() {
		let part = if index == 0 {
			part
		} else {
			part.split_once(')').map_or("", |(_, part)| part)
		};
		output.extend(part.chars().filter(|c| c.is_alphanumeric()));
	}
	output
}

fn update(key: &str, details: bool, chapters: bool) -> aidoku::Result<Manga> {
	LNori::new().get_manga_update(
		Manga {
			key: key.into(),
			..Default::default()
		},
		details,
		chapters,
	)
}

#[aidoku_test]
fn review_volume_labels() {
	for (name, subtitle, number, title) in [
		("Volume 4", None, Some(4.0), None),
		("Volume 4", Some(".5"), Some(4.5), None),
		(
			"Volume 9",
			Some(".5: Summer Stories"),
			Some(9.5),
			Some("Summer Stories"),
		),
		("Volume 7", Some("Finale"), Some(7.0), Some("Finale")),
		(
			"Volume 1",
			Some("- Elesia Kingdom Arc"),
			Some(1.0),
			Some("Elesia Kingdom Arc"),
		),
		(
			"Volume 4",
			Some("- Magic Nation Eva - City Arc"),
			Some(4.0),
			Some("Magic Nation Eva - City Arc"),
		),
		("Suzume", None, Some(1.0), None),
		("Suzume: After", None, None, Some("Suzume: After")),
		(
			"Suzume 3: Fairy Dance",
			None,
			Some(3.0),
			Some("Fairy Dance"),
		),
		("Suzume 2", None, Some(2.0), None),
		("Suzume 1st Date", None, None, Some("Suzume 1st Date")),
		(
			"Suzume Part 1: A Soldier Volume 2",
			None,
			Some(2.0),
			Some("Part 1: A Soldier"),
		),
		("Volume One", None, None, Some("Volume One")),
	] {
		let label = parse_volume_label(name, subtitle, "Suzume");
		assert_eq!(
			(label.0, label.1.as_deref()),
			(number, title),
			"{name} {subtitle:?}"
		);
	}
}

#[aidoku_test]
fn review_titles() {
	for (text, title) in [
		("SUMMER 2026 ANIME", "Summer 2026 Anime"),
		("slice of life", "Slice of Life"),
		("anime tie-in", "Anime Tie-In"),
		("op power", "OP Power"),
		("the end", "The End"),
	] {
		assert_eq!(title_case(text), title);
	}
}

#[aidoku_test]
fn review_repeated_volumes_take_their_edition() {
	let card = |slug: &str| {
		format!(
			r#"<article class="card"><a href="/book/{slug}" aria-label="Volume 1"><img src="/c.webp"></a></article>"#
		)
	};
	let titles = |slugs: &[&str]| -> Vec<Option<String>> {
		let cards: String = slugs.iter().map(|slug| card(slug)).collect();
		let html = Html::parse(format!(r#"<section class="vol-grid">{cards}</section>"#)).unwrap();
		volumes(&html, "5/elite", "Elite")
			.into_iter()
			.map(|chapter| chapter.title)
			.collect()
	};
	assert_eq!(
		titles(&["1/elite-vol-1", "2/elite-year-2-vol-1"]),
		[Some("Year 2".into()), None]
	);
	assert_eq!(titles(&["1/elite-light-novel-vol-1"]), [None]);
}

#[aidoku_test]
fn review_text_keeps_emphasis_and_images() {
	let html = Html::parse(
		r#"<article class="content-body"><section class="chapter"><h2 class="chapter-title">Prologue</h2><section><h2 class="chapter-title">Prologue</h2><div><picture><source srcset="a.avif"><img src="https://img.lnori.com/1-02.jpg" alt="Insert"></picture></div><p><span id="page-1"></span>She <em>knew</em> 3 * 4.</p><p><strong>Ballista<picture><img src="https://img.lnori.com/1-07.jpg"></picture>Rei</strong></p></section></section><hr class="chapter-separator"><p>- End</p></article>"#,
	)
	.unwrap();
	assert_eq!(
		markdown::parse(&html.select_first(".content-body").unwrap()),
		"## Prologue\n\n![](https://img.lnori.com/1-02.jpg)\n\nShe *knew* 3 \\* 4.\n\n**Ballista![](https://img.lnori.com/1-07.jpg)Rei**\n\n---\n\n\\- End"
	);
}

// Most of the site's bold and italic text is styled instead of tagged
#[aidoku_test]
fn review_styled_text() {
	let html = Html::parse(
		r#"<div><p><span style=" font-weight: bold; font-size: 1.17em;">Prologue</span></p><p><span style=" font-weight: bold; font-size: 3.00em;">I</span><span style=" font-weight: bold;"></span><span style=" font-size: 1.00em;">was <span style=" font-style: italic; font-size: 1.00em;">late</span>.</span></p></div>"#,
	)
	.unwrap();
	assert_eq!(
		markdown::parse(&html.select_first("div").unwrap()),
		"**Prologue**\n\n**I** was *late*."
	);
}

// Pictures join the chapter after them or close the last one, and a comic stays by itself
#[aidoku_test]
fn review_art_joins_a_chapter() {
	let page = |id: &str, title: &str, rest: &str| {
		(
			format!(r##"<li><a href="#{id}">{title}</a></li>"##),
			format!(
				r#"<section class="chapter" id="{id}"><h2 class="chapter-title">{title}</h2>{rest}</section><hr class="chapter-separator">"#
			),
		)
	};
	let image =
		|name: &str| format!(r#"<picture><img src="https://img.example/{name}.jpg"></picture>"#);
	let (links, pages): (Vec<String>, Vec<String>) = [
		page("p1", "Cover", &image("cover")),
		page("p2", "Color Illustrations", &image("color")),
		page("p3", "Table of Contents", "<p>List</p>"),
		page("p4", "Map", &image("map")),
		page("p5", "One", "<p>First</p>"),
		page("p6", "Insert", &image("insert")),
		page("p7", "one", "<p>Second</p>"),
		page("p8", "Bonus Comic", &image("comic")),
		page("p9", "Two", "<p>Third</p>"),
		page("p10", "Bonus Art", &image("bonus")),
	]
	.into_iter()
	.unzip();
	let html = format!(
		r#"<nav id="toc-list"><ul>{}</ul></nav><article class="content-body">{}</article>"#,
		links.concat(),
		pages.concat()
	);
	let listed: Vec<(String, String)> = book::sections(&html)
		.into_iter()
		.map(|section| (section.id, section.title))
		.collect();
	assert_eq!(
		listed
			.iter()
			.map(|(id, title)| (id.as_str(), title.as_str()))
			.collect::<Vec<_>>(),
		[("p5", "One"), ("p8", "Bonus Comic"), ("p9", "Two")]
	);
	let text = |id: &str| match &book::pages(&html, Some(id)).unwrap()[..] {
		[
			Page {
				content: PageContent::Text(text),
				..
			},
		] => text
			.replace("\n\n---", "")
			.replace("https://img.example/", ""),
		_ => panic!("{id} isn't text"),
	};
	assert_eq!(
		text("p5"),
		"![](color.jpg)\n\n![](map.jpg)\n\nFirst\n\n![](insert.jpg)\n\nSecond"
	);
	assert_eq!(text("p9"), "Third\n\n![](bonus.jpg)");
	let comic = book::pages(&html, Some("p8")).unwrap();
	assert!(
		matches!(&comic[..], [Page { content: PageContent::Url(url, _), .. }] if url.ends_with("comic.jpg"))
	);
}

#[aidoku_test]
fn review_sections() {
	let page = |id: &str, size: usize| {
		format!(
			r#"<section class="chapter" id="{id}"><p>{}</p></section>"#,
			"word ".repeat(size / 5)
		)
	};
	let link = |id: &str, title: &str| format!(r##"<li><a href="#{id}">{title}</a></li>"##);
	let html = format!(
		r#"<nav id="toc-list"><ul>{}</ul></nav><article class="content-body">{}</article>"#,
		[
			link("p1", "Cover"),
			link("p2", "Title Page"),
			link("p3", "One"),
			link("p3", "A heading in it"),
			link("p4", "Two"),
			link("p5", "two"),
		]
		.concat(),
		[
			page("p1", 50),
			page("p2", 30_000),
			page("p3", 100),
			page("p4", 200_000),
			page("p5", 100)
		]
		.concat()
	);
	let sections = book::sections(&html);
	let listed: Vec<(&str, &str)> = sections
		.iter()
		.map(|section| (section.id.as_str(), section.title.as_str()))
		.collect();
	assert_eq!(
		listed,
		[
			("p2", "Title Page"),
			("p3", "One"),
			("p4", "Two (Part 1)"),
			("p4-2", "Two (Part 2)"),
		]
	);
	assert!(book::sections("<html></html>").is_empty());

	let text = (0..50)
		.map(|index| format!("Paragraph {index}"))
		.collect::<Vec<_>>()
		.join("\n\n");
	let parts: Vec<String> = (1..=3).map(|part| book::cut(&text, part, 3)).collect();
	assert!(parts.iter().all(|part| !part.is_empty()));
	assert_eq!(parts.join("\n\n"), text);
}

// The owner's order: a featured banner, the seasonal row as a plain scroller, then a ranked popular
// list of five to a page.
#[aidoku_test]
fn review_home_rows() {
	let html = Request::get(BASE_URL).unwrap().html().unwrap();
	let layout = home::layout(&html);
	let titles: Vec<&str> = layout
		.components
		.iter()
		.filter_map(|row| row.title.as_deref())
		.collect();
	assert_eq!(titles.len(), 3, "{titles:?}");
	assert_eq!((titles[0], titles[2]), ("Featured", "Popular Novels"));
	assert!(titles[1].ends_with("Anime"), "{titles:?}");

	let HomeComponentValue::BigScroller { entries, .. } = &layout.components[0].value else {
		panic!("Featured isn't a banner");
	};
	assert!(entries.len() >= 3);
	for manga in entries {
		assert!(manga.key.contains('/') && !manga.title.is_empty());
		assert!(manga.cover.is_some() && manga.authors.is_some() && manga.description.is_some());
	}
	let HomeComponentValue::Scroller { entries, .. } = &layout.components[1].value else {
		panic!("the seasonal row isn't a scroller");
	};
	assert!(entries.len() >= 5 && entries.iter().all(|link| link.subtitle.is_none()));
	let HomeComponentValue::MangaList {
		ranking,
		page_size,
		entries,
		listing,
	} = &layout.components[2].value
	else {
		panic!("Popular isn't a list");
	};
	assert!(*ranking && *page_size == Some(5) && entries.len() >= 20);
	assert!(entries.iter().all(|link| link.subtitle.is_none()));

	// "See all" continues the same order
	let listed = LNori::new()
		.get_manga_list(listing.clone().unwrap(), 1)
		.unwrap()
		.entries;
	assert_eq!(listed[0].title, entries[0].title);
	assert_eq!(listed[PAGE_SIZE - 1].title, entries[PAGE_SIZE - 1].title);
}

#[aidoku_test]
fn live_home() {
	assert_eq!(LNori::new().get_home().unwrap().components.len(), 3);
}

#[aidoku_test]
fn live_browse_pages() {
	let source = LNori::new();
	let page = |page| {
		source
			.get_search_manga_list(None, page, Vec::new())
			.unwrap()
	};
	let first = page(1);
	let second = page(2);
	assert!(first.has_next_page && first.entries.len() == PAGE_SIZE);
	assert!(
		second
			.entries
			.iter()
			.all(|manga| !first.entries.iter().any(|other| other.key == manga.key))
	);
	let pages = (1..).find(|number| !page(*number).has_next_page).unwrap();
	let total = (pages as usize - 1) * PAGE_SIZE + page(pages).entries.len();
	assert_eq!(total, source.library.borrow().len());
	assert!(total > 800, "{total}");
	assert!(page(pages + 1).entries.is_empty());
}

#[aidoku_test]
fn live_sorts() {
	let source = LNori::new();
	let first = |index| {
		source
			.get_search_manga_list(None, 1, vec![sort(index)])
			.unwrap()
			.entries
	};
	let titles: Vec<String> = first(1)
		.into_iter()
		.map(|manga| manga.title.to_lowercase())
		.collect();
	assert!(titles.is_sorted(), "{titles:?}");
	let lookup = |manga: &Manga| {
		let library = source.library.borrow();
		let series = library
			.iter()
			.find(|series| series.manga.key == manga.key)
			.unwrap();
		(series.year.clone(), series.volumes)
	};
	assert!(
		first(2)
			.iter()
			.map(|manga| lookup(manga).0)
			.is_sorted_by(|a, b| a >= b)
	);
	assert!(
		first(3)
			.iter()
			.map(|manga| lookup(manga).1)
			.is_sorted_by(|a, b| a >= b)
	);
	assert!(lookup(&first(3)[0]).1 > 30);
}

#[aidoku_test]
fn live_filters() {
	let source = LNori::new();
	let find = |query: Option<&str>, filters| {
		source
			.get_search_manga_list(query.map(Into::into), 1, filters)
			.unwrap()
			.entries
	};
	// Every genre has to match, as on the site
	let both = find(None, vec![genres(&["villainess", "isekai"])]);
	assert!(!both.is_empty());
	let listed = LNori::new();
	listed.load_library().unwrap();
	let library = listed.library.borrow();
	let series = |key: &str| {
		library
			.iter()
			.find(|series| series.manga.key == key)
			.unwrap()
	};
	for manga in &both {
		let genres = &series(&manga.key).genres;
		assert!(genres.contains(&"villainess".into()) && genres.contains(&"isekai".into()));
	}
	assert_eq!(find(None, vec![genres(&[])]).len(), PAGE_SIZE);
	assert!(find(None, vec![genres(&["no such genre"])]).is_empty());

	let dated = find(None, vec![year("2014")]);
	assert!(!dated.is_empty() && dated.iter().all(|manga| series(&manga.key).year == "2014"));

	assert_eq!(find(Some("overlord"), Vec::new())[0].title, "Overlord");
	assert_eq!(
		find(Some("Maruyama Kugane"), Vec::new())[0].title,
		"Overlord"
	);
	assert!(find(Some("zzzzqqqq"), Vec::new()).is_empty());
	assert!(find(Some("overlord"), vec![year("1973")]).is_empty());

	// Tapping an author's name sends only the author
	let by = FilterValue::Text {
		id: "author".into(),
		value: "Maruyama Kugane".into(),
	};
	let written = find(None, vec![by]);
	assert!(!written.is_empty());
	assert!(
		written
			.iter()
			.all(|manga| series(&manga.key).author == "Maruyama Kugane")
	);
}

// A genre or year the site adds has to reach filters.json
#[aidoku_test]
fn live_filter_options_match_the_site() {
	let options = include_str!("../res/filters.json");
	let html = Request::get(format!("{BASE_URL}/library"))
		.unwrap()
		.html()
		.unwrap();
	for name in ["tag", "year"] {
		for option in html.select(format!("[data-{name}]")).unwrap() {
			let value = option.attr(format!("data-{name}")).unwrap_or_default();
			// The site gives a series without a year 9999
			if value != "9999" {
				assert!(options.contains(&format!("\"{value}\"")), "{name} {value}");
			}
		}
	}
}

#[aidoku_test]
fn live_details() {
	let manga = update(BOOKWORM, true, true).unwrap();
	assert!(manga.title.starts_with("Ascendance of a Bookworm"));
	assert_eq!(
		manga.authors.as_deref(),
		Some(&["Kazuki Miya".to_string()][..])
	);
	assert!(manga.cover.unwrap().starts_with("https://"));
	assert!(manga.description.unwrap().len() > 100);
	let tags = manga.tags.unwrap();
	assert!(
		tags.is_sorted() && tags.contains(&"Fantasy".into()),
		"{tags:?}"
	);
	assert!(
		tags.iter()
			.all(|tag| include_str!("../res/filters.json").contains(&format!("\"{tag}\"")))
	);
	assert_eq!(manga.content_rating, ContentRating::Safe);
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 500);
	assert_eq!(
		chapters.last().unwrap().title.as_deref(),
		Some("Volume 1, Part 1: Daughter of a Soldier - Prologue")
	);
	assert!(
		chapters
			.iter()
			.all(|chapter| chapter.thumbnail.is_some() && chapter.url.is_some())
	);

	let chapters_only = update(BOOKWORM, false, true).unwrap();
	assert!(chapters_only.title.is_empty() && chapters_only.chapters.is_some());
	assert!(update(BOOKWORM, true, false).unwrap().chapters.is_none());
	assert!(update("1/nothing", true, true).is_err());

	let mature = search(None, vec![genres(&["mature"])]);
	assert!(
		mature
			.iter()
			.all(|manga| manga.content_rating == ContentRating::Suggestive)
	);
	assert_eq!(
		update(&mature[0].key, true, false).unwrap().content_rating,
		ContentRating::Suggestive
	);
}

#[aidoku_test]
fn live_sequel_volumes() {
	const KEY: &str = "4557/classroom-of-the-elite";
	let html = Request::get(format!("{BASE_URL}/series/{KEY}"))
		.unwrap()
		.html()
		.unwrap();
	let volumes = volumes(
		&html,
		KEY,
		&html.select_first(".s-title").unwrap().text().unwrap(),
	);
	let named = |number: f32| -> Vec<Option<&str>> {
		volumes
			.iter()
			.filter(|volume| volume.volume_number == Some(number))
			.map(|volume| volume.title.as_deref())
			.collect()
	};
	assert_eq!(named(1.0), [Some("Year 3"), Some("Year 2"), None]);
	assert_eq!(named(4.5), [Some("Year 2"), None]);
}

#[aidoku_test]
fn live_volume_chapters() {
	let chapters = update("3336/mushoku-tensei-jobless-reincarnation", false, true)
		.unwrap()
		.chapters
		.unwrap();
	let mut titles: Vec<&str> = chapters
		.iter()
		.filter_map(|chapter| chapter.title.as_deref())
		.collect();
	titles.reverse();
	println!("{}\n{:#?}", titles.len(), &titles[..20]);
	assert_eq!(
		titles[..3],
		[
			"Volume 1 - Prologue",
			"Volume 1 - Chapter 1: Is This Another World?",
			"Volume 1 - Chapter 2: The Creeped-Out Maid",
		]
	);
	// The app skips a chapter that shares its number or title with the one before it
	assert!(titles.windows(2).all(|pair| pair[0] != pair[1]));
	assert!(
		chapters
			.iter()
			.all(|chapter| chapter.volume_number.is_none() && chapter.chapter_number.is_none())
	);

	let key = |title: &str| {
		&chapters
			.iter()
			.find(|chapter| chapter.title.as_deref() == Some(title))
			.unwrap()
			.key
	};
	let pages = read(key("Volume 1 - Prologue"));
	let PageContent::Text(text) = &pages[0].content else {
		panic!("the prologue isn't text");
	};
	println!("{}", text.chars().take(300).collect::<String>());
	// The color inserts come first
	let (pictures, text) = text.split_once("**Prologue**\n\n").unwrap();
	assert!(pictures.matches("![](https://img.").count() > 3);
	assert!(text.starts_with("**I** was a thirty-four-year-old"));
	assert!(!text.contains("Is This Another World"));

	// A switch lists the volumes themselves, which open whole
	switch("wholeVolumes", true);
	let volumes = update("3336/mushoku-tensei-jobless-reincarnation", false, true)
		.unwrap()
		.chapters
		.unwrap();
	switch("wholeVolumes", false);
	assert!(volumes.len() < 40 && volumes.iter().all(|volume| volume.volume_number.is_some()));
	let pages = read(&volumes.last().unwrap().key);
	assert!(
		matches!(&pages[..], [Page { content: PageContent::Text(text), .. }] if text.len() > 200_000)
	);
}

// A comic in a book stays a chapter, and opens in the comic reader
#[aidoku_test]
fn live_comic_in_a_book() {
	let html = Request::get(format!(
		"{BASE_URL}/book/28766/sasaki-and-miyano-firstyears-vol-1"
	))
	.unwrap()
	.string()
	.unwrap();
	let sections = book::sections(&html);
	let comic = sections.last().unwrap();
	assert!(comic.title.starts_with("Bonus Comic"), "{}", comic.title);
	let pages = book::pages(&html, Some(&comic.id)).unwrap();
	assert!(pages.len() > 1);
	assert!(pages.iter().all(
		|page| matches!(&page.content, PageContent::Url(url, _) if url.starts_with("https://img."))
	));
}

#[aidoku_test]
fn live_pages() {
	for key in [
		"9177/overlord-vol-1-the-undead-king",
		"45040/86eighty-six-alter-vol-2-fight-magical-girl-reinalena-go-starship-san-magnolia",
		"28939/the-do-over-damsel-conquers-the-dragon-emperor-vol-1",
	] {
		let html = Request::get(format!("{BASE_URL}/book/{key}"))
			.unwrap()
			.html()
			.unwrap();
		let images = html.select(".content-body img").unwrap().count();
		let paragraphs: Vec<String> = html
			.select(".content-body p")
			.unwrap()
			.filter_map(|paragraph| paragraph.text())
			.map(|text| letters(&text))
			.filter(|text| !text.is_empty())
			.collect();
		let pages = LNori::new()
			.get_page_list(
				Manga::default(),
				Chapter {
					key: key.into(),
					..Default::default()
				},
			)
			.unwrap();
		assert_eq!(pages.len(), 1);
		let PageContent::Text(text) = &pages[0].content else {
			panic!("{key} isn't text");
		};
		assert_eq!(
			text.matches("![](https://img.lnori.com/").count(),
			images,
			"{key}"
		);
		// Every paragraph of the book comes through whole and in order
		let text_letters = letters(text);
		let mut rest = text_letters.as_str();
		for paragraph in &paragraphs {
			let Some((_, after)) = rest.split_once(paragraph.as_str()) else {
				panic!("{key} lost {paragraph}");
			};
			rest = after;
		}
		let headings = text.matches("\n\n## Chapter 1").count();
		assert!(headings <= 1, "{key} repeats its headings");
	}
	assert!(
		LNori::new()
			.get_page_list(
				Manga::default(),
				Chapter {
					key: "1/nothing".into(),
					..Default::default()
				}
			)
			.is_err()
	);
}

fn read(key: &str) -> Vec<Page> {
	LNori::new()
		.get_page_list(
			Manga::default(),
			Chapter {
				key: key.into(),
				..Default::default()
			},
		)
		.unwrap()
}

// Joined back together, the chapters of a book are the whole book
#[aidoku_test]
fn live_chapters_cover_the_book() {
	for key in [
		"12020/mushoku-tensei-jobless-reincarnation-vol-1",
		"28895/i-m-a-noble-on-the-brink-of-ruin-so-i-might-as-well-try-mastering-magic-volume-1",
		"21127/kino-no-tabi-volume-1",
		"37418/accidentally-in-love-the-witch-the-knight-and-the-love-potion-slipup-volume-1",
	] {
		let html = Request::get(format!("{BASE_URL}/book/{key}"))
			.unwrap()
			.string()
			.unwrap();
		let of = |id: Option<&str>| match &book::pages(&html, id).unwrap()[0].content {
			PageContent::Text(text) => letters(text),
			_ => String::new(),
		};
		let sections = book::sections(&html);
		let whole = of(None);
		let mut joined = 0;
		let mut rest = whole.as_str();
		for section in &sections {
			let text = of(Some(&section.id));
			println!("{key} {} {} {}", section.id, section.title, text.len());
			assert!(text.len() < 130_000);
			joined += text.len();
			rest = rest.split_once(&text).expect("a chapter out of order").1;
		}
		// Only title and copyright pages are left out
		assert!(
			whole.len() - joined < 6_000,
			"{key} {} {joined}",
			whole.len()
		);
	}
}

#[aidoku_test]
fn live_deep_links() {
	let open = |path: &str| {
		LNori::new()
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert_eq!(
		open("/series/2405/overlord?from=home"),
		Some(DeepLinkResult::Manga {
			key: "2405/overlord".into()
		})
	);
	assert_eq!(
		open("/book/9177/overlord-vol-1-the-undead-king#page07"),
		Some(DeepLinkResult::Manga {
			key: "2405/overlord".into()
		})
	);
	for path in [
		"",
		"/library",
		"/genre/isekai",
		"/series/2405",
		"/book/1/nothing",
	] {
		assert_eq!(open(path), None, "{path}");
	}
	assert!(LNori::new().get_manga_list(Listing::default(), 1).is_err());
}
