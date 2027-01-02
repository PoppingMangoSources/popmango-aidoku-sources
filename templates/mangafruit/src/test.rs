#![expect(clippy::unwrap_used)]
use crate::{
	Featured, Params, Row, RowStyle,
	helpers::{cards, chapters, details, manga_key, named_chapter, reader_url, status},
	home,
};
use aidoku::{
	ContentRating, HomeComponentValue, Manga, MangaStatus, Viewer,
	alloc::{Vec, string::String},
	imports::html::{Document, Html},
};
use aidoku_test::aidoku_test;

const ROWS: &[Row] = &[
	Row {
		heading: "Most read",
		title: "Most Read",
		listing: "browse?sort=popular",
		style: RowStyle::Scroller,
	},
	Row {
		heading: "Latest updates",
		title: "Latest Updates",
		listing: "latest",
		style: RowStyle::Chapters,
	},
	Row {
		heading: "Popular manga.",
		title: "Popular",
		listing: "browse?sort=popular",
		style: RowStyle::Scroller,
	},
];

fn params(series_in_reader: bool) -> Params {
	Params {
		base_url: "https://fruit.test".into(),
		home_path: "/home",
		featured: Some(Featured::Slides { title: "Featured" }),
		rows: ROWS,
		series_in_reader,
	}
}

fn html(body: &str) -> Document {
	Html::parse_with_url(body, "https://fruit.test").unwrap()
}

const CARD: &str = r#"<article class="card"><a href="https://fruit.test/title/fig"><img src="/c/1.webp"></a>
<h3><a href="https://fruit.test/title/fig">Fig</a></h3><p class="card__sub">Comedy · 9.1K views</p>
<a href="https://fruit.test/read/52"><span>Ch. 50</span><time datetime="2026-12-11T06:28:35+00:00">3w</time></a></article>"#;

#[aidoku_test]
fn review_keys_and_reader_links() {
	assert_eq!(
		manga_key("https://fruit.test/title/fig?ref=1").as_deref(),
		Some("fig")
	);
	assert_eq!(manga_key("https://fruit.test/title/"), None);
	assert_eq!(manga_key("https://fruit.test/browse"), None);
	assert_eq!(
		reader_url(&params(true), "fig", "52"),
		"https://fruit.test/read/fig/52"
	);
	assert_eq!(
		reader_url(&params(false), "fig", "52"),
		"https://fruit.test/read/52"
	);
}

#[aidoku_test]
fn review_chapter_names() {
	for (name, number, volume, title, group) in [
		("Chapter 117 END", Some(117.0), None, Some("END"), None),
		("Ch. 78.5", Some(78.5), None, None, None),
		("Chapter 12 RAW", Some(12.0), None, None, Some("RAW")),
		("Volume 3", None, Some(3.0), None, None),
		("Chapter Oneshot", None, None, Some("Chapter Oneshot"), None),
	] {
		let chapter = named_chapter(name);
		assert_eq!(chapter.chapter_number, number, "{name}");
		assert_eq!(chapter.volume_number, volume, "{name}");
		assert_eq!(chapter.title.as_deref(), title, "{name}");
		assert_eq!(
			chapter
				.scanlators
				.and_then(|groups| groups.into_iter().next())
				.as_deref(),
			group,
			"{name}"
		);
	}
}

#[aidoku_test]
fn review_cards_carry_no_details() {
	let html = html(&[CARD, "<article><h3>Nothing</h3></article>"].concat());
	let cards = cards(html.select("article"));
	assert_eq!(cards.len(), 1);
	assert_eq!(cards[0].key, "fig");
	assert_eq!(
		cards[0].cover.as_deref(),
		Some("https://fruit.test/c/1.webp")
	);
	assert!(cards[0].tags.is_none() && cards[0].description.is_none());
	assert_eq!(status("COMPLETED STORY"), MangaStatus::Completed);
	assert_eq!(status("Discontinued"), MangaStatus::Cancelled);
	assert_eq!(status("Reader favourite"), MangaStatus::Unknown);
}

#[aidoku_test]
fn review_details_of_each_site() {
	let details_of = |body: &str| {
		let mut manga = Manga::default();
		details(&html(body), &mut manga).unwrap();
		manga
	};

	let manga = details_of(
		r#"<section class="detail"><img class="detail-cover" src="/c/1"><div><div class="eyebrow pink">ongoing · 15 CHAPTERS</div>
		<h1>Fig</h1><p class="muted">Kamio Yuu,TAIHEI Hiromi, Art: Ishida Souji · 2023 </p>
		<div class="tags"><a>Manhwa</a><a>Action</a></div><p class="synopsis">A fig.</p></div></section>"#,
	);
	assert_eq!(manga.title, "Fig");
	assert_eq!(manga.authors.unwrap(), ["Kamio Yuu", "TAIHEI Hiromi"]);
	assert_eq!(manga.artists.unwrap(), ["Ishida Souji"]);
	assert_eq!(manga.tags.unwrap(), ["Action", "Manhwa"]);
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_eq!(manga.content_rating, ContentRating::Unknown);

	let manga = details_of(
		r#"<section class="detail"><h1>Fig</h1><p class="muted">Author not listed · 2026 </p><p class="synopsis">-</p></section>"#,
	);
	assert_eq!(manga.authors.unwrap(), [] as [String; 0]);
	assert!(manga.description.is_none());

	let manga = details_of(
		r#"<section class="cherri-detail"><div><img src="/c/1"></div><div class="cherri-detail__copy"><p class="eyebrow">ROSE LIBRARY · COMPLETED</p>
		<h1>Fig</h1><nav class="cherri-detail__chips"><a>Romance</a></nav><div><strong>★ 0.0</strong></div><div class="cherri-detail__description">A fig.</div>
		<div class="cherri-detail__description"><p class="eyebrow">FIRST BLOOMED · 2025</p></div><p><strong>Abe Wakana (NMB48), Soragami Sei</strong></p></div></section>"#,
	);
	assert_eq!(
		manga.authors.unwrap(),
		["Abe Wakana (NMB48)", "Soragami Sei"]
	);
	assert_eq!(manga.description.as_deref(), Some("A fig."));
	assert_eq!(manga.status, MangaStatus::Completed);

	let manga = details_of(
		r#"<div class="book__in"><div class="book__cover"><img src="/c/1"></div><h1>Fig</h1><p class="book__credit">Ongoing · 18+ · By Naruki · 2021</p>
		<nav class="chips"><a>Ecchi</a></nav></div><section class="synopsis"><div class="clamp"><p>A fig.</p></div></section>"#,
	);
	assert_eq!(manga.authors.unwrap(), ["Naruki"]);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert_eq!(manga.cover.as_deref(), Some("https://fruit.test/c/1"));

	let manga = details_of(
		r#"<div class="book__in"><h1>Fig</h1><p class="book__credit">Ongoing</p></div>"#,
	);
	assert_eq!(manga.authors.unwrap(), [] as [String; 0]);
}

#[aidoku_test]
fn review_chapter_rows_of_each_site() {
	let html = html(
		r#"<a data-chapter-group="chapters" href="https://fruit.test/read/fig/48"><strong>Chapter 50</strong><span>56 views · Oct 31, 2026 <span>↗</span></span></a>
		<a data-chapter-row href="https://fruit.test/read/49"><span><small>LATEST</small><strong>Chapter 51 END</strong></span><time datetime="2026-06-19T17:21:44+00:00"></time></a>
		<ul><li data-chapter-row><a href="https://fruit.test/read/50"><span class="chapterlist__name">Chapter 52<em>New</em></span><time datetime="2026-06-19T17:21:44+00:00"></time></a></li></ul>"#,
	);
	let chapters: Vec<_> = chapters(&html)
		.into_iter()
		.map(|chapter| (chapter.key, chapter.chapter_number.unwrap(), chapter.title))
		.collect();
	assert_eq!(
		chapters,
		[
			("48".into(), 50.0, None),
			("49".into(), 51.0, Some("END".into())),
			("50".into(), 52.0, None),
		]
	);
}

#[aidoku_test]
fn review_home_rows_follow_params() {
	let page = [
		r#"<article class="spotlight__slide"><img src="/c/1"><p class="eyebrow">Reader favourite · #1</p><h2><a href="https://fruit.test/title/fig">Fig</a></h2>
		<p class="spotlight__meta">Ongoing · Comedy · Drama · 93 ch</p><p class="spotlight__summary">A fig.</p></article>
		<section><header class="section__head"><div><h2>Latest updates</h2></div></header><div class="grid">"#,
		CARD,
		r#"</div></section><section><header class="section__head"><h2>Most read</h2></header><div class="rail">"#,
		CARD,
		"</div></section>",
	]
	.concat();
	let components = home::parse(&params(false), Some(html(&page)), None);
	let titles: Vec<_> = components
		.iter()
		.map(|row| row.title.as_deref().unwrap())
		.collect();
	assert_eq!(titles, ["Featured", "Most Read", "Latest Updates"]);
	let HomeComponentValue::BigScroller { entries, .. } = &components[0].value else {
		panic!("not a big scroller");
	};
	assert_eq!(entries[0].status, MangaStatus::Ongoing);
	assert_eq!(
		entries[0].tags.as_deref().unwrap(),
		["Comedy", "Drama", "93 Chapters"]
	);
	assert_eq!(entries[0].description.as_deref(), Some("A fig."));
	let HomeComponentValue::MangaChapterList { entries, .. } = &components[2].value else {
		panic!("not a chapter list");
	};
	assert_eq!(entries[0].chapter.key, "52");
	assert_eq!(entries[0].chapter.chapter_number, Some(50.0));
}

#[aidoku_test]
fn review_hero_facts() {
	let page = r#"<section class="hero"><img src="/c/1"><h2>Fig</h2><div class="hero-tags"><span>● ongoing</span><span>Action</span></div>
		<p class="hero-description">A fig.</p><a href="https://fruit.test/title/fig">Explore</a></section>
		<section><header class="section-heading"><h2>Popular manga<span>.</span></h2></header><div><article><a href="https://fruit.test/title/fig"><img src="/c/1"><h3>Fig</h3></a></article></div></section>"#;
	let components = home::parse(&params(true), Some(html(page)), None);
	assert_eq!(components.len(), 2);
	let HomeComponentValue::BigScroller { entries, .. } = &components[0].value else {
		panic!("not a big scroller");
	};
	assert_eq!(entries[0].status, MangaStatus::Ongoing);
	assert_eq!(entries[0].tags.as_deref().unwrap(), ["Action"]);
}

#[aidoku_test]
fn review_big_row_from_a_list() {
	let params = Params {
		featured: Some(Featured::List {
			title: "Most Read",
			path: "/browse?sort=popular",
		}),
		..params(true)
	};
	let list = r#"<article><a href="/title/a"><img src="/a.jpg"><span class="cover-label">ongoing</span><h3>A</h3></a><div class="card-meta"><span>Action</span><span>55 chapters</span></div></article>"#;
	// The row still shows when the home page itself doesn't load.
	let components = home::parse(&params, None, Some(html(list)));
	assert_eq!(components.len(), 1);
	assert_eq!(components[0].title.as_deref(), Some("Most Read"));
	let HomeComponentValue::BigScroller { entries, .. } = &components[0].value else {
		panic!("not a big scroller");
	};
	assert_eq!(entries[0].key, "a");
	assert_eq!(entries[0].status, MangaStatus::Ongoing);
	assert_eq!(
		entries[0].tags.as_deref().unwrap(),
		["Action", "55 Chapters"]
	);
	assert!(home::parse(&params, None, None).is_empty());
}
