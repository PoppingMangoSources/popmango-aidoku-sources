use crate::{
	Params,
	helpers::{card, chapters, details},
	home, markdown,
};
use aidoku::{
	ContentRating, HomeComponentValue, Manga, MangaStatus,
	alloc::{String, Vec, format},
	imports::html::{Document, Html},
};
use aidoku_test::aidoku_test;

const SITE: &str = "https://example.com";

fn params() -> Params {
	Params {
		base_url: SITE,
		..Default::default()
	}
}

fn page(html: &str) -> Document {
	Html::parse_with_url(html, SITE).unwrap()
}

fn row(slug: &str, number: &str, title: &str, class: &str) -> String {
	format!(
		r#"<li class="{class}"><a href="{SITE}/{slug}/"><div class="epl-num">{number}</div>
		<div class="epl-title">{title}</div><div class="epl-date">October 18, 2024</div></a></li>"#
	)
}

#[aidoku_test]
fn review_chapters_are_newest_first() {
	let first = row(
		"novel-chapter-1",
		"Ch. 1",
		"A Novel Chapter 1",
		"tseplsfrst",
	);
	let second = row("novel-chapter-2", "Ch. 2", "A Novel Chapter 2: Rain", "");
	for rows in [format!("{first}{second}"), format!("{second}{first}")] {
		let html = page(&format!(r#"<div class="eplister"><ul>{rows}</ul></div>"#));
		let chapters = chapters(&params(), &html);
		let keys: Vec<&str> = chapters.iter().map(|c| c.key.as_str()).collect();
		assert_eq!(keys, ["novel-chapter-2", "novel-chapter-1"]);
		assert_eq!(chapters[0].title.as_deref(), Some("Rain"));
		assert_eq!(chapters[1].title, None);
	}
}

#[aidoku_test]
fn review_chapter_names() {
	let rows = [
		row("a", "Ch. 98", "Extra 2", ""),
		row("b", "Ch. T/N", "TYM T/N", ""),
		row("c", "Vol. 2 Ch. 14.5", "VL Chapter14.5", ""),
		row("d", "Ch. 3", "The Last Chapter 5 Was a Lie", ""),
	]
	.concat();
	let html = page(&format!(r#"<div class="eplister"><ul>{rows}</ul></div>"#));
	let names: Vec<_> = chapters(&params(), &html)
		.into_iter()
		.map(|c| (c.volume_number, c.chapter_number, c.title))
		.collect();
	assert_eq!(
		names,
		[
			(None, Some(98.0), Some("Extra 2".into())),
			(None, None, Some("TYM T/N".into())),
			(Some(2.0), Some(14.5), None),
			(None, Some(3.0), Some("The Last Chapter 5 Was a Lie".into())),
		]
	);
}

#[aidoku_test]
fn review_both_details_layouts() {
	let layouts = [
		r#"<div class="infox"><div class="spe"><span><b>Status:</b> Completed</span>
			<span><b>Author:</b> <a>Bullet</a>, <a>Book Blossom (translator)</a></span></div>
			<div class="genxed"><a>Romance</a> <a>Mature</a></div></div>
			<div class="synp"><div class="entry-content"><p>One<br>two</p></div></div>"#,
		r#"<div class="sertostat"><span class="Completed">Completed</span></div>
			<div class="sertoauth"><div class="serl"><span class="sername">Author</span>
			<span class="serval"><a>Bullet</a></span></div></div>
			<div class="sertogenre"><a>Romance</a> <a>Mature</a></div>
			<div class="sersys entry-content"><p>One<br>two</p></div>"#,
	];
	for layout in layouts {
		let mut manga = Manga {
			key: "a-novel".into(),
			..Default::default()
		};
		let html = page(&format!(r#"<h1 class="entry-title">A Novel</h1>{layout}"#));
		details(&params(), &html, &mut manga).unwrap();
		assert_eq!(manga.title, "A Novel");
		assert_eq!(manga.status, MangaStatus::Completed);
		assert_eq!(manga.authors, Some(["Bullet".into()].into()));
		assert_eq!(manga.content_rating, ContentRating::NSFW);
		assert_eq!(manga.description.as_deref(), Some("One\n\ntwo"));
		assert_eq!(
			manga.url.as_deref(),
			Some("https://example.com/series/a-novel/")
		);
	}
	assert!(details(&params(), &page("<p>Gone</p>"), &mut Manga::default()).is_err());
}

#[aidoku_test]
fn review_covers_are_card_width() {
	let cover = |image: &str| {
		let html = page(&format!(
			r#"<article><a class="tip" href="{SITE}/series/a/" title="A"><img {image}></a></article>"#
		));
		card(&params(), &html.select_first("article").unwrap())
			.unwrap()
			.cover
	};
	assert_eq!(
		cover(r#"src="https://i3.wp.com/example.com/a.jpg?resize=151,215""#).as_deref(),
		Some("https://i3.wp.com/example.com/a.jpg?w=480")
	);
	assert_eq!(
		cover(r#"src="/blank.gif" data-lazy-src="https://i3.wp.com/example.com/b.jpg?x=1""#)
			.as_deref(),
		Some("https://i3.wp.com/example.com/b.jpg?w=480")
	);
	assert_eq!(
		cover(r#"src="/a.webp""#).as_deref(),
		Some("https://example.com/a.webp")
	);
}

const HOME: &str = r##"
<div class="slidtop"><div class="slide-item"><div class="slide-content">
	<div class="poster"><a href="/series/a/"><img src="/a.jpg"></a></div>
	<span class="ellipsis"><a href="/series/a/">A</a></span>
	<div class="excerpt"><span class="title">Summary</span><p class="story"></p><p>Long ago…</p></div>
	<span class="director"><strong>Status:</strong> Ongoing</span>
	<div class="slid-gen"><a>Drama</a>, <a>BL</a></div></div></div></div>
<div class="trendarea"><div class="trendlist"><a class="tip" href="/series/b/"><img src="/b.jpg"></a>
	<div class="trenti"><a class="tip" href="/series/b/">B</a></div></div></div>
<div class="homehot"><div class="hotoday"><a class="tip" href="/series/c/" title="C"></a></div></div>
<div class="utao"><a class="series tip" href="/series/d/" title="D"></a>
	<ul><li><a href="/d-chapter-82/">Ch. 82</a></li></ul></div>
<div class="series-gen"><div class="tab-pane"><article class="bs"><a class="tip" href="/series/e/" title="E"></a></article></div>
	<div class="tab-pane"><article class="bs"><a class="tip" href="/series/e/" title="E"></a></article></div></div>
<div id="sidebar"><div class="section"><div class="releases"><h3>Trending</h3></div>
	<div class="serieslist wpop-weekly"><ul><li><a class="series" href="/series/f/"></a><h4><a>F</a></h4></li></ul></div>
	<div class="serieslist wpop-monthly"><ul><li><a class="series" href="/series/g/"></a><h4><a>G</a></h4></li></ul></div></div>
<div class="section"><div class="releases"><h3>New Series</h3></div>
	<div class="serieslist"><ul><li><a class="series" href="/series/h/"></a><h4><a>H</a></h4></li></ul></div></div></div>"##;

#[aidoku_test]
fn review_home_rows() {
	let components = home::parse(&params(), Some(&page(HOME)), None);
	let rows: Vec<(&str, &str, usize)> = components
		.iter()
		.map(|component| {
			let (kind, count) = match &component.value {
				HomeComponentValue::BigScroller { entries, .. } => {
					assert_eq!(entries[0].description.as_deref(), Some("Long ago…"));
					assert_eq!(entries[0].status, MangaStatus::Ongoing);
					assert_eq!(entries[0].tags.as_ref().map(Vec::len), Some(2));
					("big", entries.len())
				}
				HomeComponentValue::Scroller { entries, .. } => ("scroller", entries.len()),
				HomeComponentValue::MangaChapterList { entries, .. } => {
					assert_eq!(entries[0].chapter.key, "d-chapter-82");
					assert_eq!(entries[0].chapter.chapter_number, Some(82.0));
					("chapters", entries.len())
				}
				HomeComponentValue::MangaList { ranking: true, .. } => ("ranking", 1),
				_ => ("", 0),
			};
			(component.title.as_deref().unwrap(), kind, count)
		})
		.collect();
	assert_eq!(
		rows,
		[
			("Editor's Choice", "big", 1),
			("Trending This Week", "scroller", 1),
			("Popular Today", "scroller", 1),
			("Latest Release", "chapters", 1),
			("Recommendation", "scroller", 1),
			("Trending", "ranking", 1),
			("New Series", "scroller", 1),
		]
	);
}

// Some sites' releases don't name their novels
#[aidoku_test]
fn review_latest_from_the_list() {
	let list = page(
		r#"<article class="maindet"><a class="tip" href="/series/z/" title="Z"></a>
		<span class="nchapter"><a href="/z-chapter-5/">Ch. 5</a></span></article>"#,
	);
	let components = home::parse(&params(), None, Some(&list));
	assert_eq!(components.len(), 1);
	assert_eq!(components[0].title.as_deref(), Some("Latest Release"));
}

#[aidoku_test]
fn review_text_skips_banners() {
	let html = page(
		r#"<div class="epcontent"><p>One <b>two</b></p><div class="kln"><a><img src="/ad.png"></a></div>
		<script>ad()</script><p>* * *</p><p>Three</p></div>"#,
	);
	assert_eq!(
		markdown::parse(&html.select_first(".epcontent").unwrap()),
		"One **two**\n\n\\* \\* \\*\n\nThree"
	);
}
