#![expect(clippy::unwrap_used)]

use crate::{
	Impl, Obsidian, Params, Row, Slides,
	helpers::{chapter_title, content_rating, is_expired, manga_slug, status, tags},
	home::layout,
	imp::browse_query,
	models::{Series, SeriesDetails},
};
use aidoku::{
	ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, HomeComponent, HomeComponentValue,
	ImageRequestProvider, Link, LinkValue, Manga, MangaStatus, MangaWithChapter, PageContext,
	Source, Viewer,
	alloc::{String, Vec, format, string::ToString, vec},
	imports::html::Html,
};
use aidoku_test::aidoku_test;

const KEN_URL: &str = "https://kencomics.com";
const RENA_URL: &str = "https://renascans.net";

// The rows the two sites' sources configure.
const KEN_ROWS: &[(&str, Row)] = &[
	(
		"",
		Row::Featured(Slides {
			item: "section.hero3 a.h3slide",
			title: "h2",
			description: "",
			genres: ".h3gen",
			badges: ".chip",
		}),
	),
	(
		"Popular Today",
		Row::Scroller {
			item: "#s-trend article.tile",
			title: "",
		},
	),
	("Latest Releases", Row::Latest),
	(
		"Top Rated",
		Row::Scroller {
			item: "#s-top article.tile",
			title: "",
		},
	),
	(
		"Recently Added",
		Row::Scroller {
			item: "#s-new article.tile",
			title: "",
		},
	),
	("Editor's Choice", Row::Picks(r#""picks":"#)),
	(
		"Completed Series",
		Row::Scroller {
			item: "#s-done article.tile",
			title: "",
		},
	),
];

const RENA_ROWS: &[(&str, Row)] = &[
	(
		"",
		Row::Featured(Slides {
			item: "a[class*=_slide][href]",
			title: "h2",
			description: "p",
			genres: "",
			badges: "[class$=_badge], [class$=_status]",
		}),
	),
	(
		"Trending",
		Row::Scroller {
			item: "a[class*=_trendItem]",
			title: "[class$=_t]",
		},
	),
	("Latest Releases", Row::Latest),
	(
		"Most Popular",
		Row::Scroller {
			item: "a.pop-item",
			title: ".cap",
		},
	),
];

// The newest series as the browse API lists them, with mixed casing and locked chapters.
const LATEST: &str = r#"[
	{"id":111,"title":"I Have Max Level Luck","slug":"i-have-max-level-luck-hfsq2syf","cover":"https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1791856676362786514_41343e0f3f9833c7.webp&we&il","status":"completed","type":"manhwa","rate":5,"chapter_count":127,"recent_chapters":[{"id":4176,"chapter_number":127,"is_locked":true,"created_at":"2026-10-13T02:01:10.80121Z"},{"id":4154,"chapter_number":105,"is_locked":false,"created_at":"2026-10-13T02:00:15.62998Z"}],"genres":["Adventure","Drama","action"],"featured_in_slider":true},
	{"id":110,"title":"Yard for Two","slug":"yard-for-two-tsij4vrw","cover":null,"status":"Ongoing","type":"Manhwa","recent_chapters":[{"id":4217,"chapter_number":63,"is_locked":true,"created_at":"2026-10-14T02:00:00Z"}],"genres":["Smut"]},
	{"id":109,"title":"No Chapters Yet","slug":"no-chapters-yet","status":"ongoing","type":"manga","recent_chapters":[]}
]"#;

struct Ken;

impl Impl for Ken {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: KEN_URL,
			home_rows: KEN_ROWS,
		}
	}
}

fn params(base_url: &'static str, home_rows: &'static [(&'static str, Row)]) -> Params {
	Params {
		base_url,
		home_rows,
	}
}

fn latest() -> Vec<Series> {
	serde_json::from_str(LATEST).unwrap()
}

fn shape(components: &[HomeComponent]) -> Vec<(Option<&str>, &'static str)> {
	components
		.iter()
		.map(|component| {
			let kind = match component.value {
				HomeComponentValue::BigScroller { .. } => "big scroller",
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaChapterList { .. } => "latest",
				_ => "other",
			};
			(component.title.as_deref(), kind)
		})
		.collect()
}

fn big(component: &HomeComponent) -> &[Manga] {
	match &component.value {
		HomeComponentValue::BigScroller { entries, .. } => entries,
		_ => panic!("not a big scroller"),
	}
}

fn links(component: &HomeComponent) -> &[Link] {
	match &component.value {
		HomeComponentValue::Scroller { entries, .. } => entries,
		_ => panic!("not a scroller"),
	}
}

fn chapters(component: &HomeComponent) -> &[MangaWithChapter] {
	match &component.value {
		HomeComponentValue::MangaChapterList {
			entries, page_size, ..
		} => {
			assert_eq!(*page_size, Some(5));
			entries
		}
		_ => panic!("not a chapter list"),
	}
}

fn card(link: &Link) -> &Manga {
	assert_eq!(link.subtitle, None);
	match &link.value {
		Some(LinkValue::Manga(manga)) => manga,
		_ => panic!("not a series link"),
	}
}

fn strings(values: &[&str]) -> Vec<String> {
	values.iter().map(|value| value.to_string()).collect()
}

#[aidoku_test]
fn review_ken_home_rows_in_site_order() {
	let page = Html::parse(KEN_HOME).unwrap();
	let home = layout(&params(KEN_URL, KEN_ROWS), Some(&page), latest(), false);
	assert_eq!(
		shape(&home),
		[
			(None, "big scroller"),
			(Some("Popular Today"), "scroller"),
			(Some("Latest Releases"), "latest"),
			(Some("Top Rated"), "scroller"),
			(Some("Recently Added"), "scroller"),
			(Some("Editor's Choice"), "big scroller"),
			(Some("Completed Series"), "scroller"),
		]
	);

	// The featured slides show what the slide carries, and nothing fetched per card.
	let featured = big(&home[0]);
	assert_eq!(featured.len(), 2);
	assert_eq!(featured[0].key, "wheat-butter-and-revenge");
	assert_eq!(featured[0].title, "Wheat, Butter, And Revenge");
	assert_eq!(
		featured[0].cover.as_deref(),
		Some(
			"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818926488854711_4472274db6abc174.png&we&il&w=500&output=webp&q=70"
		)
	);
	assert_eq!(
		featured[0].tags,
		Some(strings(&["Drama", "Josei", "Manhwa", "Romance"]))
	);
	assert_eq!(featured[0].status, MangaStatus::Ongoing);
	assert_eq!(featured[0].description, None);
	assert_eq!(
		featured[1].tags,
		Some(strings(&["Drama", "Josei", "Manga", "Romance"]))
	);

	// Card titles leave out the hidden rank text and the cover's caption.
	let top = links(&home[3]);
	assert_eq!(top.len(), 2);
	assert_eq!(top[0].title, "Wheat, Butter, And Revenge");
	let first = card(&top[0]);
	assert_eq!(first.key, "wheat-butter-and-revenge");
	assert_eq!(first.tags, None);
	assert_eq!(first.description, None);
	assert_eq!(
		card(&links(&home[1])[0]).cover.as_deref(),
		Some(
			"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795906098817131091_b0831ff00fb1825c.webp&we&il&w=340&output=webp&q=70"
		)
	);
	assert_eq!(links(&home[4])[0].title, "Joseon's Yakshas");
	assert_eq!(links(&home[6])[0].title, "Swept Up By the Wind Spirit");

	// Picks name their genres by reference, so a featured series lends its own.
	let picks = big(&home[5]);
	assert_eq!(
		picks
			.iter()
			.map(|manga| manga.key.as_str())
			.collect::<Vec<_>>(),
		[
			"wheat-butter-and-revenge",
			"camouflage-couple",
			"date-or-die"
		]
	);
	assert_eq!(picks[0].tags, featured[0].tags);
	assert_eq!(picks[0].status, MangaStatus::Ongoing);
	assert_eq!(picks[2].tags, Some(strings(&["Manhwa"])));
	assert_eq!(picks[2].description, None);
	// The test runner escapes a script's text; the app reads it as data.
	assert_eq!(
		picks[2].cover.as_deref().map(|cover| cover.replace("&amp;", "&")),
		Some("https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818922286876950_b0dba7b6be8bc923.png&we&il".into())
	);
}

#[aidoku_test]
fn review_renascans_home_rows_in_site_order() {
	let page = Html::parse(RENA_HOME).unwrap();
	let home = layout(&params(RENA_URL, RENA_ROWS), Some(&page), latest(), false);
	assert_eq!(
		shape(&home),
		[
			(None, "big scroller"),
			(Some("Trending"), "scroller"),
			(Some("Latest Releases"), "latest"),
			(Some("Most Popular"), "scroller"),
		]
	);

	// The carousel repeats its first slide to loop; each series shows once.
	let featured = big(&home[0]);
	assert_eq!(
		featured
			.iter()
			.map(|manga| manga.key.as_str())
			.collect::<Vec<_>>(),
		[
			"a-single-dad-in-another-world",
			"i-became-the-daughter-of-a-top-star-actress",
			"yard-for-two-tsij4vrw"
		]
	);
	assert_eq!(featured[0].tags, Some(strings(&["Manhwa"])));
	assert_eq!(featured[0].status, MangaStatus::Ongoing);
	assert!(
		featured[0]
			.description
			.as_deref()
			.unwrap()
			.starts_with("His wife has gone missing.")
	);
	assert_eq!(
		featured[0].cover.as_deref(),
		Some(
			"https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/debdeb16e9aa5234b14837c95e4e727c.webp&we&il&w=320&output=webp&q=70"
		)
	);

	// These covers are only in <noscript>.
	for (row, title, width) in [(1, "Yard for Two", 200), (3, "Yard for Two", 360)] {
		let entries = links(&home[row]);
		assert_eq!(entries.len(), 2);
		assert_eq!(entries[0].title, title);
		assert_eq!(
			card(&entries[0]).cover.as_deref(),
			Some(format!("https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289663023390280_f4d38c163135193d.webp&we&il&w={width}&output=webp&q=70").as_str())
		);
	}
	assert_eq!(links(&home[1])[1].title, "The Epitome of a Male Lead");
}

#[aidoku_test]
fn review_latest_releases_name_a_real_chapter() {
	let home = layout(&params(RENA_URL, RENA_ROWS), None, latest(), false);
	// Without the page only the API's row is left.
	assert_eq!(shape(&home), [(Some("Latest Releases"), "latest")]);
	let entries = chapters(&home[0]);
	// A locked newest chapter is passed over, and a series with nothing to read is left out.
	assert_eq!(entries.len(), 1);
	assert_eq!(entries[0].manga.key, "i-have-max-level-luck-hfsq2syf");
	assert_eq!(entries[0].manga.tags, None);
	assert_eq!(entries[0].manga.status, MangaStatus::Completed);
	assert_eq!(entries[0].chapter.key, "4154");
	assert_eq!(entries[0].chapter.chapter_number, Some(105.0));
	assert_eq!(entries[0].chapter.date_uploaded, Some(1_791_856_815));
	assert!(!entries[0].chapter.locked);

	let shown = layout(&params(RENA_URL, RENA_ROWS), None, latest(), true);
	let entries = chapters(&shown[0]);
	assert_eq!(
		entries
			.iter()
			.map(|entry| (entry.chapter.key.as_str(), entry.chapter.locked))
			.collect::<Vec<_>>(),
		[("4176", true), ("4217", true)]
	);
	assert_eq!(entries[1].chapter.chapter_number, Some(63.0));
	assert_eq!(entries[1].manga.content_rating, ContentRating::NSFW);
	assert!(layout(&params(RENA_URL, RENA_ROWS), None, Vec::new(), true).is_empty());
}

#[aidoku_test]
fn review_browse_query_follows_the_filters() {
	assert_eq!(
		browse_query(None, 0, Vec::new()).to_string(),
		"limit=24&offset=0&sort=newest"
	);
	let query = browse_query(
		Some("solo leveling"),
		48,
		vec![
			FilterValue::Sort {
				id: String::new(),
				index: 3,
				ascending: false,
			},
			FilterValue::Select {
				id: "type".into(),
				value: "manhwa".into(),
			},
			FilterValue::Select {
				id: "status".into(),
				value: String::new(),
			},
			FilterValue::MultiSelect {
				id: "genres".into(),
				included: strings(&["Martial Arts", "Romance"]),
				excluded: strings(&["Smut"]),
			},
			FilterValue::Range {
				id: "chapters".into(),
				from: Some(10.0),
				to: None,
			},
			FilterValue::Text {
				id: "created_after".into(),
				value: "2026-01-01".into(),
			},
		],
	);
	assert_eq!(
		query.to_string(),
		"limit=24&offset=48&q=solo%20leveling&type=manhwa&genres=Martial%20Arts%2CRomance&exclude_genres=Smut&min_chapters=10&created_after=2026-01-01&sort=chapters"
	);
	// A tag tapped on a series page browses that genre.
	assert_eq!(
		browse_query(
			None,
			0,
			vec![FilterValue::Select {
				id: "genre".into(),
				value: "Josei".into(),
			}],
		)
		.to_string(),
		"limit=24&offset=0&genres=Josei&sort=newest"
	);
}

#[aidoku_test]
fn review_details_and_chapters() {
	let details: SeriesDetails = serde_json::from_str(
		r#"{"id":1,"title":"Camouflage Couple","slug":"camouflage-couple","cover":"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/a.webp&we&il","status":"ongoing","type":"Manga","description":"<p>First <strong>line</strong>.</p><p>Second line.</p>","author":"Kim, Lee & Kim","artist":"","genres":["Romance","drama","Mature"],"chapters":[{"id":12,"chapter_number":2,"title":"Chapter 2","is_locked":true,"created_at":"2026-10-02T00:00:00Z"},{"id":11,"chapter_number":1.5,"title":"The Wedding","is_locked":false,"released_at":"2026-10-01T00:00:00Z","created_at":"2026-09-01T00:00:00Z"}]}"#,
	)
	.unwrap();
	let manga = details.to_details(KEN_URL);
	assert_eq!(manga.key, "camouflage-couple");
	assert_eq!(
		manga.url.as_deref(),
		Some("https://kencomics.com/manga/camouflage-couple")
	);
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/a.webp&we&il")
	);
	assert_eq!(manga.authors, Some(strings(&["Kim", "Lee"])));
	assert_eq!(manga.artists, None);
	assert_eq!(
		manga.tags,
		Some(strings(&["Drama", "Manga", "Mature", "Romance"]))
	);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(manga.viewer, Viewer::RightToLeft);
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(
		manga.description.as_deref(),
		Some("First **line**.\n\nSecond line.")
	);

	let chapters: Vec<_> = details
		.chapters
		.into_iter()
		.map(|chapter| chapter.into_chapter(KEN_URL, "camouflage-couple"))
		.collect();
	assert_eq!(chapters[0].key, "12");
	assert_eq!(chapters[0].title, None);
	assert!(chapters[0].locked);
	assert_eq!(chapters[1].title.as_deref(), Some("The Wedding"));
	assert_eq!(chapters[1].chapter_number, Some(1.5));
	assert_eq!(chapters[1].date_uploaded, Some(1_790_812_800));
	assert_eq!(
		chapters[1].url.as_deref(),
		Some("https://kencomics.com/manga/camouflage-couple/chapter-1.5")
	);
}

#[aidoku_test]
fn review_helpers() {
	assert_eq!(
		manga_slug("/manga/date-or-die/?ref=home").as_deref(),
		Some("date-or-die")
	);
	assert_eq!(manga_slug("/manga/date-or-die/chapter-1"), None);
	assert_eq!(chapter_title("🔒 Chapter 12", 12.0), None);
	assert_eq!(
		chapter_title("Ch. 3 - The End", 3.0).as_deref(),
		Some("Ch. 3 - The End")
	);
	assert_eq!(status(Some(" Completed ")), MangaStatus::Completed);
	assert_eq!(status(Some("ONGOING")), MangaStatus::Ongoing);
	assert_eq!(
		tags(Some("manhwa"), &["action", "Action", "BL"]),
		strings(&["Action", "BL", "Manhwa"])
	);
	assert_eq!(content_rating(&strings(&["Romance"])), ContentRating::Safe);
	assert!(is_expired("https://x/p.webp?exp=100&sig=a#9", 90));
	assert!(!is_expired("https://x/p.webp?exp=4102444800&sig=a#9", 90));
	assert!(!is_expired("https://x/p.webp", 90));
}

#[aidoku_test]
fn review_deep_links_and_image_requests() {
	let source = Obsidian::<Ken>::new();
	for url in [
		format!("{KEN_URL}/manga/date-or-die"),
		format!("{KEN_URL}/series/date-or-die/?ref=home"),
	] {
		assert_eq!(
			source.handle_deep_link(url).unwrap(),
			Some(DeepLinkResult::Manga {
				key: "date-or-die".into()
			})
		);
	}
	for url in [
		format!("{KEN_URL}/manga/date-or-die/reviews"),
		format!("{KEN_URL}/shop"),
		"https://example.com/manga/date-or-die".into(),
	] {
		assert_eq!(source.handle_deep_link(url).unwrap(), None);
	}

	// A link that has not expired is requested as it is.
	let url: String =
		"https://storage.kencomics.com/uploads/chapters/p.webp?exp=4102444800&sig=ok".into();
	let mut context = PageContext::new();
	context.insert("chapter".into(), "42".into());
	let request = source
		.get_image_request(url.clone(), Some(context))
		.unwrap();
	assert_eq!(request.url().unwrap().as_str(), url);
}

const KEN_HOME: &str = r##"<html><body><section aria-label="Featured series" class="hero3"><div aria-label="Featured series" aria-roledescription="carousel" class="h3wrap" role="region"><div class="h3stage"><a aria-label="Wheat, Butter, And Revenge" class="h3slide c" href="/manga/wheat-butter-and-revenge"><img alt="" class="art" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818926488854711_4472274db6abc174.png&amp;we&amp;il&amp;w=500&amp;output=webp&amp;q=70"/><div class="h3in"><div class="chips"><span class="chip">Manhwa</span><span class="chip st">Ongoing</span><span class="chip">5.0</span></div><h2>Wheat, Butter, And Revenge</h2><p class="h3gen">Drama · Josei · Romance</p><span class="h3cta">Read now</span></div></a><a aria-label="Camouflage Couple" class="h3slide" href="/manga/camouflage-couple"><img alt="" class="art" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818944862142875_ca4a2f409e6105d1.webp&amp;we&amp;il&amp;w=500&amp;output=webp&amp;q=70"/><div class="h3in"><div class="chips"><span class="chip">Manga</span><span class="chip st">Ongoing</span><span class="chip">5.0</span></div><h2>Camouflage Couple</h2><p class="h3gen">Drama · Josei · Romance</p><span class="h3cta">Read now</span></div></a></div><button aria-label="Previous series" class="h3arrow l" type="button"></button><button aria-label="Next series" class="h3arrow r" type="button"></button></div><div class="h3ctrl"><div aria-label="Choose a featured series" class="h3dots" role="group"><button aria-current="true" aria-label="Show Wheat, Butter, And Revenge" class="h3dot" type="button"></button><button aria-current="false" aria-label="Show Camouflage Couple" class="h3dot" type="button"></button><button aria-current="false" aria-label="Show Date or Die" class="h3dot" type="button"></button><button aria-current="false" aria-label="Show Fight Me One Round" class="h3dot" type="button"></button><button aria-current="false" aria-label="Show My Comeback as the Youngest Member" class="h3dot" type="button"></button><button aria-current="false" aria-label="Show Even When I'm Dead" class="h3dot" type="button"></button></div></div></section><section aria-labelledby="trend-h" class="blk" id="s-trend"><div class="sec-head"><h2 class="sec-title" id="trend-h">Popular Today</h2><div class="arrows"><button aria-label="Scroll popular left" class="round" type="button"></button><button aria-label="Scroll popular right" class="round" type="button"></button></div></div><div aria-label="Popular series, scrollable" class="rail" id="row-trend"><article class="tile"><a aria-label="Open Liberal Arts X Natural Sciences" class="cv" href="/manga/liberal-arts-x-natural-sciences"><img alt="Liberal Arts X Natural Sciences cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795906098817131091_b0831ff00fb1825c.webp&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/liberal-arts-x-natural-sciences">Liberal Arts X Natural Sciences</a></h3><p class="gn">Romance, School Life, Shoujo</p></div></div></article><article class="tile"><a aria-label="Open No Office Romance!" class="cv" href="/manga/no-office-romance"><img alt="No Office Romance! cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818925754658920_631ebf19bb8bbfb2.webp&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/no-office-romance">No Office Romance!</a></h3><p class="gn">Comedy, Drama, Romance</p></div></div></article></div></section><section aria-labelledby="top-h" class="blk" id="s-top"><div class="sec-head"><h2 class="sec-title" id="top-h">Top Rated</h2><div class="arrows"><button aria-label="Scroll top rated left" class="round" type="button"></button><button aria-label="Scroll top rated right" class="round" type="button"></button></div></div><div aria-label="Top rated series, scrollable" class="rail" id="row-top"><article class="tile"><a aria-label="Open Wheat, Butter, And Revenge" class="cv" href="/manga/wheat-butter-and-revenge"><img alt="Wheat, Butter, And Revenge cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818926488854711_4472274db6abc174.png&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip">Manhwa</span></span></a><div class="tl"><span class="rk">1</span><div><h3><a href="/manga/wheat-butter-and-revenge"><span class="sr-only">Rank <!-- -->1<!-- -->: </span>Wheat, Butter, And Revenge</a></h3><p class="gn">5.0 rating · 20 chapters</p></div></div></article><article class="tile"><a aria-label="Open Camouflage Couple" class="cv" href="/manga/camouflage-couple"><img alt="Camouflage Couple cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818944862142875_ca4a2f409e6105d1.webp&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip">Manga</span></span></a><div class="tl"><span class="rk">2</span><div><h3><a href="/manga/camouflage-couple"><span class="sr-only">Rank <!-- -->2<!-- -->: </span>Camouflage Couple</a></h3><p class="gn">5.0 rating · 98 chapters</p></div></div></article></div></section><section aria-labelledby="new-h" class="blk" id="s-new"><div class="sec-head"><h2 class="sec-title" id="new-h">Recently Added</h2><a class="sec-link" href="/series">View all </a></div><div class="grid6"><article class="tile"><a aria-label="Open Joseon's Yakshas" class="cv" href="/manga/joseon-yakshas"><img alt="Joseon's Yakshas cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/65ee207816fa0ecd0602c39a7595cd21.jpg&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip new">New</span><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/joseon-yakshas">Joseon's Yakshas</a></h3><p class="gn">Action, Adventure, Fantasy</p></div></div></article><article class="tile"><a aria-label="Open Kkwae-ae-aek" class="cv" href="/manga/kkwae-ae-aek"><img alt="Kkwae-ae-aek cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/c2b6a1ace2959668ca8e2f589910e4d8.webp&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip new">New</span><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/kkwae-ae-aek">Kkwae-ae-aek</a></h3><p class="gn">Comedy, Drama, Josei</p></div></div></article></div></section><section aria-labelledby="done-h" class="blk" id="s-done"><div class="sec-head"><h2 class="sec-title" id="done-h">Completed Series</h2><a class="sec-link" href="/series?status=completed">View all </a></div><div class="grid6"><article class="tile"><a aria-label="Open Swept Up By the Wind Spirit" class="cv" href="/manga/swept-up-by-the-wind-spirit"><img alt="Swept Up By the Wind Spirit cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795819039272515301_7b2d5324a48b89a4.webp&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip done">Completed</span><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/swept-up-by-the-wind-spirit">Swept Up By the Wind Spirit</a></h3><p class="gn">0 chapters</p></div></div></article><article class="tile"><a aria-label="Open How to Turn You Around" class="cv" href="/manga/how-to-turn-you-around"><img alt="How to Turn You Around cover" src="https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818945580609008_986ffc1e7a987b7e.png&amp;we&amp;il&amp;w=340&amp;output=webp&amp;q=70"/><span class="chips"><span class="chip done">Completed</span><span class="chip">Manhwa</span></span></a><div class="tl"><div><h3><a href="/manga/how-to-turn-you-around">How to Turn You Around</a></h3><p class="gn">20 chapters</p></div></div></article></div></section><script>self.__next_f.push([1, "[\"$\",\"$Lb6\",null,{\"picks\":[{\"id\":285,\"title\":\"Wheat, Butter, And Revenge\",\"slug\":\"wheat-butter-and-revenge\",\"cover\":\"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818926488854711_4472274db6abc174.png&we&il\",\"type\":\"Manhwa\",\"genres\":\"$4:props:children:2:props:children:2:props:items:0:genres\",\"chapters\":20,\"views\":158,\"synopsis\":\"\",\"firstFree\":12},{\"id\":198,\"title\":\"Camouflage Couple\",\"slug\":\"camouflage-couple\",\"cover\":\"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/co"])</script><script>self.__next_f.push([1, "vers/1795818944862142875_ca4a2f409e6105d1.webp&we&il\",\"type\":\"Manga\",\"genres\":\"$4:props:children:2:props:children:2:props:items:1:genres\",\"chapters\":98,\"views\":464,\"synopsis\":\"\",\"firstFree\":63},{\"id\":303,\"title\":\"Date or Die\",\"slug\":\"date-or-die\",\"cover\":\"https://images.weserv.nl/?url=ssl:storage.kencomics.com/uploads/covers/1795818922286876950_b0dba7b6be8bc923.png&we&il\",\"type\":\"Manhwa\",\"genres\":\"$4:props:children:2:props:children:2:props:items:2:genres\",\"chapters\":17,\"views\":305,\"synopsis\":\"\",\"firstFree\":78}]}]"])</script></body></html>"##;

const RENA_HOME: &str = r##"<html><body><div class="x_track"><a class="pVFa3a_slide pVFa3a_pos pVFa3a_dimmedCard" href="/manga/a-single-dad-in-another-world"><div class="pVFa3a_art"><noscript><img alt="A Single Dad in Another World" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/debdeb16e9aa5234b14837c95e4e727c.webp&amp;we&amp;il&amp;w=320&amp;output=webp&amp;q=70"/></noscript></div><div class="pVFa3a_fade"></div><div class="pVFa3a_badge">MANHWA</div><div class="pVFa3a_info"><div class="pVFa3a_status"><span class="pVFa3a_dot"></span> <!-- -->ONGOING</div><h2>A Single Dad in Another World</h2><p>His wife has gone missing. His baby daughter is terminally ill. But as Junhu falls to his death, he wakes up in his wife’s unfinished dark fantasy novel--a world infested with vile demons. Armed with knowledge of the story, he allies with powerful demon hunters to avert the tragedies to come. Yet every action rewrites the story in unpredictable ways, and Junhu must seek answers if he hopes to keep</p></div></a><a class="pVFa3a_slide pVFa3a_pos pVFa3a_dimmedCard" href="/manga/i-became-the-daughter-of-a-top-star-actress"><div class="pVFa3a_art"><noscript><img alt="I Became the Daughter of a Top-Star Actress" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/acba00e4a0d5672e0326e2525affa573.webp&amp;we&amp;il&amp;w=320&amp;output=webp&amp;q=70"/></noscript></div><div class="pVFa3a_fade"></div><div class="pVFa3a_badge">MANHWA</div><div class="pVFa3a_info"><div class="pVFa3a_status"><span class="pVFa3a_dot"></span> <!-- -->ONGOING</div><h2>I Became the Daughter of a Top-Star Actress</h2><p>Rumin is an acting prodigy with a Newtube channel that often goes viral. As it happens, she is also the spitting image of her favorite A-list actor Hajin Jeong. A shocking turn of events reveals that Hajin is actually Rumin’s biological father. The cold-hearted actor reluctantly takes her in, but pointedly vows no affection. However, as Rumin’s raw talent shines, Hajin finds himself becoming an un</p></div></a><a class="pVFa3a_slide pVFa3a_pos pVFa3a_dimmedCard" href="/manga/yard-for-two-tsij4vrw"><div class="pVFa3a_art"><noscript><img alt="Yard for Two" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289663023390280_f4d38c163135193d.webp&amp;we&amp;il&amp;w=320&amp;output=webp&amp;q=70"/></noscript></div><div class="pVFa3a_fade"></div><div class="pVFa3a_badge">MANHWA</div><div class="pVFa3a_info"><div class="pVFa3a_status"><span class="pVFa3a_dot"></span> <!-- -->ONGOING</div><h2>Yard for Two</h2><p>In the once peaceful Goat Village, Woo I-ram suddenly became a cursed omen. Shunned and burdened with despair, she made a decision— to end it all by seeking out a wolf to devour her. But there was just one problem… This wolf wasn’t normal. As she embarks on a journey toward what she believes to be the perfect death, I-ram begins to question everything. Can she find a reason to live… in the last pl</p></div></a><a class="pVFa3a_slide pVFa3a_pos pVFa3a_dimmedCard" href="/manga/a-single-dad-in-another-world"><div class="pVFa3a_art"><noscript><img alt="A Single Dad in Another World" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/debdeb16e9aa5234b14837c95e4e727c.webp&amp;we&amp;il&amp;w=320&amp;output=webp&amp;q=70"/></noscript></div><div class="pVFa3a_fade"></div><div class="pVFa3a_badge">MANHWA</div><div class="pVFa3a_info"><div class="pVFa3a_status"><span class="pVFa3a_dot"></span> <!-- -->ONGOING</div><h2>A Single Dad in Another World</h2><p>His wife has gone missing. His baby daughter is terminally ill. But as Junhu falls to his death, he wakes up in his wife’s unfinished dark fantasy novel--a world infested with vile demons. Armed with knowledge of the story, he allies with powerful demon hunters to avert the tragedies to come. Yet every action rewrites the story in unpredictable ways, and Junhu must seek answers if he hopes to keep</p></div></a></div><div><a class="_6VDUTG_trendItem" href="/manga/yard-for-two-tsij4vrw"><div class="_6VDUTG_trendArt"><div class="_6VDUTG_cover"><noscript><img alt="Yard for Two" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289663023390280_f4d38c163135193d.webp&amp;we&amp;il&amp;w=200&amp;output=webp&amp;q=70"/></noscript></div></div><div class="_6VDUTG_trendTitle"><div class="_6VDUTG_rankNum">1</div><div><div class="_6VDUTG_t">Yard for Two</div><div class="_6VDUTG_g">Drama, Josei, Psychological, Romance, Tragedy</div></div></div></a><a class="_6VDUTG_trendItem" href="/manga/the-epitome-of-a-male-lead-188hv02j"><div class="_6VDUTG_trendArt"><div class="_6VDUTG_cover"><noscript><img alt="The Epitome of a Male Lead" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289622474126271_b72a7b1b66e59271.webp&amp;we&amp;il&amp;w=200&amp;output=webp&amp;q=70"/></noscript></div></div><div class="_6VDUTG_trendTitle"><div class="_6VDUTG_rankNum">2</div><div><div class="_6VDUTG_t">The Epitome of a Male Lead</div><div class="_6VDUTG_g">Romance, School Life, Shoujo</div></div></div></a></div><div><a class="pop-item" href="/manga/yard-for-two-tsij4vrw"><div class="art-box glass"><div class="art"><noscript><img alt="" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289663023390280_f4d38c163135193d.webp&amp;we&amp;il&amp;w=360&amp;output=webp&amp;q=70"/></noscript></div><div class="num">1</div></div><div class="cap" title="Yard for Two">Yard for Two</div><div class="genre">Drama, Josei, Psychological, Romance, Tragedy</div></a><a class="pop-item" href="/manga/the-epitome-of-a-male-lead-188hv02j"><div class="art-box glass"><div class="art"><noscript><img alt="" src="https://images.weserv.nl/?url=storage.renascans.net/uploads/covers/1790289622474126271_b72a7b1b66e59271.webp&amp;we&amp;il&amp;w=360&amp;output=webp&amp;q=70"/></noscript></div><div class="num">2</div></div><div class="cap" title="The Epitome of a Male Lead">The Epitome of a Male Lead</div><div class="genre">Romance, School Life, Shoujo</div></a></div></body></html>"##;
