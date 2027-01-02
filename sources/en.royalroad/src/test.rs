use super::*;
use aidoku::{
	ContentRating, HomeComponentValue, MangaStatus,
	alloc::string::ToString,
	imports::{
		defaults::{DefaultValue, defaults_set},
		html::{Document, Html},
	},
};
use aidoku_test::aidoku_test;

// The site answers this test runner with a Cloudflare challenge, so these pages are cut down from
// what it serves. The runner can't remove elements or parse the site's dates, so neither is checked.
const LIST: &str = r#"<div class="fiction-list">
<div class="fiction-list-item row"><figure><a href="/fiction/181303/gifted"><picture>
<source srcset="/covers-full/a.webp"><img src="https://www.royalroadcdn.com/public/covers-large/a.webp?time=1"></picture></a></figure>
<div><h2 class="fiction-title"><a href="/fiction/181303/gifted">Gifted</a></h2>
<span class="label label-sm">Original</span> <span class="label label-sm"> ONGOING </span>
<span class="tags"><a class="label fiction-tag" href="/fictions/search?tagsAdd=litrpg">LitRPG</a>
<a class="label fiction-tag" href="/fictions/search?tagsAdd=cozy">Cozy</a></span>
<ul><li class="list-item"><a href="/fiction/181303/gifted/chapter/4637532/the-silent-arrival"><span>Chapter 7: The Silent Arrival</span>
<span><time datetime="2027-01-02T13:13:35.0000000Z">16 seconds </time> ago</span></a></li></ul>
<div id="description-181303" style="display: none"><p>Most people don't remember [being] born.</p><p> </p><p>Sebastian does.</p></div></div></div>
<div class="row fiction-list-item"><figure><a href="/fiction/5/b"><img src="/dist/img/nocover.png"></a></figure>
<h2 class="fiction-title"><a href="/fiction/5/b">Second</a></h2><span class="label">Fan Fiction</span><span class="label">STUB</span></div>
<div class="row fiction-list-item"><h2 class="fiction-title"><a href="/profile/5">Not a story</a></h2></div></div>"#;

const STORY: &str = r#"<div class="fic-header"><img class="thumbnail" data-type="cover" src="/covers-full/a.webp">
<div class="fic-title"><h1>The Runesmith</h1><h4>by <a href="/profile/1">Kuropon</a></h4></div></div>
<div class="fiction-info"><span class="label">Original</span><span class="label">HIATUS</span>
<span class="tags"><a class="label fiction-tag">LitRPG</a></span>
<div class="text-center"><strong>Warning</strong><ul class="list-inline"><li>Profanity</li><li>Sexual Content</li></ul></div>
<div class="description"><input><div class="hidden-content"><p>A <strong>rune</strong> smith.</p><hr><p>1/day</p></div><label></label></div></div>
<script>window.fictionId = 1;</script><script>
	window.fictionSlug = "a";
	window.chapters = [{"id":1,"volumeId":null,"title":"Glossary; of [terms]","date":"2018-10-28T21:34:43Z","order":0,"isUnlocked":true,"url":"/fiction/1/a/chapter/1/a"},{"id":2,"volumeId":null,"title":"Chapter 1 \u2013 So it begins","date":"2018-10-29T21:34:43Z","order":1,"isUnlocked":true,"url":"/"},{"id":3,"volumeId":null,"title":"Chapter 2","date":"2018-10-30T21:34:43Z","order":2,"isUnlocked":false,"url":"/"}];
	window.volumes = [];
</script>"#;

const CHAPTER: &str = r#"<html><head><style>.other { display: none; }</style><style>
	.cjE3MTA4{
		display: none;
		speak: never;
	}
</style></head><body>
<div class="author-note-portlet"><div><span class="caption-subject">A note from Ro_bit</span></div><div class="author-note"><p>Ten today.</p><p>Then daily.</p></div></div>
<div class="chapter-inner chapter-content"><p class="cnM1">Alice <em>ran </em>home.</p>
<table><tbody><tr><td><p>Strength</p></td><td>10 | 12</td></tr><tr><td>Agility</td></tr></tbody></table>
<table><tbody><tr><td><p><strong>Level up!</strong></p><p>You are level 2.</p></td></tr></tbody></table>
<p>End.</p><img src="https://i.imgur.com/a.png"></div>
<div class="author-note-portlet"><div><span class="caption-subject">A note from Ro_bit</span></div><div class="author-note"><p>Bye.</p></div></div>
</body></html>"#;

fn page(html: &str) -> Document {
	Html::parse_with_url(html, BASE_URL).expect("page")
}

fn set(key: &str, value: bool) {
	defaults_set(key, DefaultValue::Bool(value));
}

#[aidoku_test]
fn review_cards_are_compact() {
	let result = helpers::browse_page(&page(LIST));
	assert_eq!(result.entries.len(), 2);
	assert!(!result.has_next_page);
	let first = &result.entries[0];
	assert_eq!(
		(first.key.as_str(), first.title.as_str()),
		("181303", "Gifted")
	);
	assert_eq!(
		first.cover.as_deref(),
		Some("https://www.royalroadcdn.com/public/covers-large/a.webp?time=1")
	);
	assert!(first.tags.is_none() && first.description.is_none());
	assert_eq!(
		result.entries[1].cover.as_deref(),
		Some("https://www.royalroad.com/dist/img/nocover.png")
	);
}

#[aidoku_test]
fn review_next_page() {
	let next = |pages: &str| {
		let html = format!("<ul class=\"pagination\">{pages}</ul>");
		helpers::browse_page(&page(&html)).has_next_page
	};
	assert!(next(
		r#"<li class="page-active"><a>1</a></li><li><a>2</a></li>"#
	));
	assert!(!next(
		r#"<li><a>1</a></li><li class="page-active"><a>2</a></li>"#
	));
}

#[aidoku_test]
fn review_home_rows() {
	let html = page(LIST);
	let rows = home::ROWS.map(|(id, title)| home::row(id, title, &html).expect("row"));
	let titles = rows
		.each_ref()
		.map(|row| row.title.as_deref().expect("title"));
	assert_eq!(
		titles,
		[
			"Popular This Week",
			"Rising Stars",
			"Best Completed",
			"Latest Updates",
			"Best Ongoing"
		]
	);
	let [popular, rising, completed, latest, ongoing] = rows.map(|row| row.value);
	let HomeComponentValue::BigScroller { entries, .. } = popular else {
		panic!("popular")
	};
	assert_eq!(
		entries[0].description.as_deref(),
		Some("Most people don't remember [being] born.\n\nSebastian does.")
	);
	assert_eq!(
		entries[0].tags.as_deref().expect("tags"),
		["LitRPG", "Cozy"]
	);
	assert_eq!(entries[0].status, MangaStatus::Ongoing);
	assert_eq!(entries[1].status, MangaStatus::Unknown);
	assert!(matches!(
		rising,
		HomeComponentValue::MangaList {
			ranking: true,
			page_size: Some(3),
			listing: Some(_),
			..
		}
	));
	assert!(matches!(completed, HomeComponentValue::Scroller { .. }));
	assert!(matches!(ongoing, HomeComponentValue::Scroller { .. }));
	let HomeComponentValue::MangaChapterList {
		entries, page_size, ..
	} = latest
	else {
		panic!("latest")
	};
	// The second card names no chapter
	assert_eq!((entries.len(), page_size), (1, Some(5)));
	let chapter = &entries[0].chapter;
	assert_eq!(chapter.key, "4637532");
	assert_eq!(chapter.chapter_number, Some(7.0));
	assert_eq!(chapter.title.as_deref(), Some("The Silent Arrival"));
	assert!(home::row("complete", "Best Completed", &page("<p></p>")).is_none());
}

#[aidoku_test]
fn review_search_query() {
	let text = |id: &str, value: &str| FilterValue::Text {
		id: id.into(),
		value: value.into(),
	};
	let multi = |id: &str, included: &[&str], excluded: &[&str]| FilterValue::MultiSelect {
		id: id.into(),
		included: included.iter().map(|id| id.to_string()).collect(),
		excluded: excluded.iter().map(|id| id.to_string()).collect(),
	};
	let sort = |index, ascending| FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending,
	};
	let query = |query: Option<&str>, filters: Vec<FilterValue>| {
		helpers::search_query(query, 2, &filters).to_string()
	};
	assert_eq!(query(None, Vec::new()), "page=2");
	assert_eq!(
		query(
			Some("the dragon"),
			vec![
				sort(5, true),
				text("keyword", "fire"),
				text("author", "nobody103"),
				multi("status", &["COMPLETED", "ONGOING"], &[]),
				FilterValue::Select {
					id: "type".into(),
					value: "original".into(),
				},
				multi("genres", &["comedy"], &["horror"]),
				multi("tags", &["litrpg"], &[]),
				multi("warnings", &[], &["sexuality"]),
				FilterValue::Range {
					id: "minPages,maxPages".into(),
					from: Some(200.0),
					to: None,
				},
				FilterValue::Range {
					id: "minRating,maxRating".into(),
					from: Some(4.5),
					to: Some(5.0),
				},
			]
		),
		"title=the%20dragon&orderBy=followers&dir=asc&keyword=fire&author=nobody103\
		 &status=COMPLETED&status=ONGOING&type=original&tagsAdd=comedy&tagsRemove=horror\
		 &tagsAdd=litrpg&tagsRemove=sexuality&minPages=200&minRating=4.5&maxRating=5&page=2"
	);
	assert_eq!(
		query(
			None,
			vec![
				sort(0, false),
				FilterValue::Select {
					id: "type".into(),
					value: "".into(),
				}
			]
		),
		"orderBy=relevance&dir=desc&page=2"
	);
}

#[aidoku_test]
fn review_details() {
	let manga = helpers::details(&page(STORY), "33844".into()).expect("details");
	assert_eq!(manga.title, "The Runesmith");
	assert_eq!(manga.authors.expect("authors"), ["Kuropon"]);
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://www.royalroad.com/covers-full/a.webp")
	);
	assert_eq!(
		manga.description.as_deref(),
		Some("A **rune** smith.\n\n---\n\n1/day")
	);
	assert_eq!(manga.status, MangaStatus::Hiatus);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert_eq!(
		manga.url.as_deref(),
		Some("https://www.royalroad.com/fiction/33844")
	);
	assert!(helpers::details(&page("<p></p>"), "1".into()).is_err());
}

#[aidoku_test]
fn review_chapters() {
	let html = page(STORY);
	set("showLocked", false);
	let chapters = helpers::chapters(&html, "33844").expect("chapters");
	let keys: Vec<&str> = chapters
		.iter()
		.map(|chapter| chapter.key.as_str())
		.collect();
	assert_eq!(keys, ["2", "1"]);
	assert_eq!(chapters[0].chapter_number, Some(1.0));
	assert_eq!(chapters[0].title.as_deref(), Some("So it begins"));
	assert_eq!(
		chapters[0].url.as_deref(),
		Some("https://www.royalroad.com/fiction/33844/chapter/2")
	);
	assert_eq!(chapters[1].title.as_deref(), Some("Glossary; of [terms]"));
	assert!(chapters[1].chapter_number.is_none());
	set("showLocked", true);
	let chapters = helpers::chapters(&html, "33844").expect("chapters");
	assert!(chapters.len() == 3 && chapters[0].locked && !chapters[1].locked);
	set("showLocked", false);
	assert!(helpers::chapters(&page("<p></p>"), "1").is_err());
}

#[aidoku_test]
fn review_chapter_names() {
	for (name, number, title) in [
		(
			"1. Good Morning Brother",
			Some(1.0),
			Some("Good Morning Brother"),
		),
		(
			"Chapter 39 \u{2013} Into the sewers.",
			Some(39.0),
			Some("Into the sewers."),
		),
		(
			"Chapter 319\u{2013} Back Home.",
			Some(319.0),
			Some("Back Home."),
		),
		("CHAPTER 2.5: Interlude", Some(2.5), Some("Interlude")),
		("Chapter 12", Some(12.0), None),
		("Chapter 12 The Road", Some(12.0), Some("The Road")),
		("12", Some(12.0), None),
		(
			"Chapter Two: First Day",
			None,
			Some("Chapter Two: First Day"),
		),
		("v5c15: Interlude", None, Some("v5c15: Interlude")),
		("100 Years Later", None, Some("100 Years Later")),
		("Chapter 5a - Split", None, Some("Chapter 5a - Split")),
		("Chapters of a Life", None, Some("Chapters of a Life")),
		(
			"11th of March: Chapter 1",
			None,
			Some("11th of March: Chapter 1"),
		),
		("\u{6765}\u{8fc7}CAME", None, Some("\u{6765}\u{8fc7}CAME")),
	] {
		assert_eq!(
			helpers::parse_chapter_name(name),
			(number, title.map(Into::into)),
			"{name}"
		);
	}
}

#[aidoku_test]
fn review_chapter_text() {
	set("showAuthorNotes", true);
	let text = helpers::chapter_text(&page(CHAPTER)).expect("text");
	assert_eq!(
		text,
		"> **A note from Ro\\_bit**\n> \n> Ten today.\n> \n> Then daily.\n\n\
		 Alice *ran* home.\n\n\
		 | Strength | 10 \\| 12 |\n| --- | --- |\n| Agility |  |\n\n\
		 > **Level up!**\n> \n> You are level 2.\n\n\
		 End.\n\n![](https://i.imgur.com/a.png)\n\n\
		 > **A note from Ro\\_bit**\n> \n> Bye."
	);
	set("showAuthorNotes", false);
	let text = helpers::chapter_text(&page(CHAPTER)).expect("text");
	assert!(text.starts_with("Alice") && text.ends_with("a.png)"));
	set("showAuthorNotes", true);
	assert!(helpers::chapter_text(&page(r#"<div class="chapter-content"> </div>"#)).is_err());
}

#[aidoku_test]
fn review_hidden_line() {
	assert_eq!(
		helpers::hidden_class(&page(CHAPTER)).as_deref(),
		Some("cjE3MTA4")
	);
	assert!(helpers::hidden_class(&page(STORY)).is_none());
}

#[aidoku_test]
fn review_deep_links() {
	let source = RoyalRoad::new();
	let link = |path: &str| {
		source
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.expect("link")
	};
	let story = || {
		Some(DeepLinkResult::Manga {
			key: "21220".into(),
		})
	};
	assert_eq!(link("/fiction/21220/mother-of-learning"), story());
	assert_eq!(link("/fiction/21220?utm_source=home"), story());
	assert_eq!(
		link("/fiction/21220/mother-of-learning/chapter/301778/1-good-morning-brother"),
		Some(DeepLinkResult::Chapter {
			manga_key: "21220".into(),
			key: "301778".into(),
		})
	);
	assert_eq!(link("/profile/100374"), None);
	assert_eq!(link("/fictions/search?title=a"), None);
}
