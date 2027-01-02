use crate::{BASE_URL, DivineDaoLibrary, helpers, home};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Listing, ListingProvider, Manga, MangaStatus, PageContent, Source,
	alloc::{String, Vec, format, vec},
	imports::html::Html,
};
use aidoku_test::aidoku_test;

const STORY: &str = "live-dungeon";

fn titles(filters: Vec<FilterValue>) -> Vec<String> {
	DivineDaoLibrary
		.get_search_manga_list(None, 1, filters)
		.unwrap()
		.entries
		.into_iter()
		.map(|story| story.title)
		.collect()
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn genres(included: &[&str], excluded: &[&str]) -> FilterValue {
	let ids = |values: &[&str]| values.iter().map(|value| (*value).into()).collect();
	FilterValue::MultiSelect {
		id: "genres".into(),
		included: ids(included),
		excluded: ids(excluded),
	}
}

// The owner's order and layouts: ongoing, completed, then the latest updates as chapters
#[aidoku_test]
fn live_home_order() {
	let components = DivineDaoLibrary.get_home().unwrap().components;
	let rows: Vec<(&str, &str)> = components
		.iter()
		.map(|component| {
			let kind = match &component.value {
				HomeComponentValue::Scroller {
					entries,
					listing: Some(_),
				} if entries.len() > 4 => "scroller",
				HomeComponentValue::MangaChapterList {
					entries,
					listing: Some(_),
					..
				} if entries.iter().all(|entry| {
					entry.manga.cover.is_some() && entry.chapter.chapter_number.is_some()
				}) =>
				{
					"chapters"
				}
				_ => "other",
			};
			(component.title.as_deref().unwrap(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		[
			("Ongoing Novels", "scroller"),
			("Completed Novels", "scroller"),
			("Latest Updates", "chapters"),
		]
	);
}

#[aidoku_test]
fn review_home_rows() {
	let html = Html::parse_with_url(
		r#"<section class="latest-updates"><ul><li class="card _small">
		<a class="card__image" href="/story/a/"><img src="/c-133x200.jpg"></a>
		<h3 class="card__title"><a href="/story/a/">A</a></h3>
		<ol class="card__link-list"><li><a class="card__link-list-link" href="/story/a/a-chapter-2-b/">Chapter 2, B</a>
		<span class="date">Jan 2</span></li></ol></li></ul></section>"#,
		BASE_URL,
	)
	.unwrap();
	let row = home::row("Latest Updates", "latest", &html).unwrap();
	let HomeComponentValue::MangaChapterList { entries, .. } = row.value else {
		panic!("not chapters");
	};
	assert_eq!(entries[0].manga.cover, Some(format!("{BASE_URL}/c.jpg")));
	assert_eq!(entries[0].manga.key, "a");
	assert_eq!(entries[0].chapter.key, "a-chapter-2-b");
	assert!(home::row("Ongoing Novels", "ongoing", &html).is_none());
}

#[aidoku_test]
fn review_chapter_names() {
	for (text, volume, number, title) in [
		(
			"Chapter 1, The Servant",
			None,
			Some(1.0),
			Some("The Servant"),
		),
		("Chapter 8.2 The Dream", None, Some(8.2), Some("The Dream")),
		(
			"Book 1: Volume 13 Chapter 7, The Tower",
			Some(13.0),
			Some(7.0),
			Some("Book 1: The Tower"),
		),
		(
			"Book 2: Volume 16 Chapter 10",
			Some(16.0),
			Some(10.0),
			Some("Book 2"),
		),
		("Chapter 12", None, Some(12.0), None),
		("Prologue", None, None, Some("Prologue")),
	] {
		let mut chapter = Chapter::default();
		helpers::chapter_name(&mut chapter, text.into());
		assert_eq!(
			(
				chapter.volume_number,
				chapter.chapter_number,
				chapter.title.as_deref()
			),
			(volume, number, title)
		);
	}
	assert_eq!(helpers::volume("Volume 7 (Complete)"), Some(7.0));
	assert_eq!(helpers::volume("Unassigned"), None);
}

#[aidoku_test]
fn live_story_and_chapter() {
	let story = DivineDaoLibrary
		.get_manga_update(
			Manga {
				key: STORY.into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert_eq!(story.title, "Live Dungeon!");
	assert_eq!(story.status, MangaStatus::Ongoing);
	assert_eq!(story.content_rating, ContentRating::Safe);
	assert!(story.authors.as_deref().unwrap()[0].starts_with("dy"));
	assert!(story.description.as_deref().unwrap().starts_with("Tsutomu"));
	assert!(
		story
			.tags
			.as_deref()
			.unwrap()
			.iter()
			.any(|tag| tag == "Dungeon")
	);
	let chapters = story.chapters.clone().unwrap();
	assert!(chapters.len() > 400);
	let first = &chapters[chapters.len() - 1];
	assert_eq!(
		(first.volume_number, first.chapter_number),
		(Some(1.0), Some(1.0))
	);
	assert_eq!(first.date_uploaded, Some(1564104057));
	let pages = DivineDaoLibrary
		.get_page_list(story, first.clone())
		.unwrap();
	assert!(
		matches!(&pages[..], [page] if matches!(&page.content, PageContent::Text(text) if text.len() > 1000))
	);
}

#[aidoku_test]
fn live_sorts_and_listings() {
	let sort = |index, ascending| {
		vec![FilterValue::Sort {
			id: "orderby".into(),
			index,
			ascending,
		}]
	};
	let (az, za) = (titles(sort(3, true)), titles(sort(3, false)));
	assert!(az[0] < za[0]);
	for id in ["ongoing", "latest"] {
		let page = |page| {
			DivineDaoLibrary
				.get_manga_list(
					Listing {
						id: id.into(),
						..Default::default()
					},
					page,
				)
				.unwrap()
		};
		let first = page(1);
		assert!(first.has_next_page);
		assert_ne!(first.entries[0].key, page(2).entries[0].key);
	}
}

#[aidoku_test]
fn live_search() {
	let found = DivineDaoLibrary
		.get_search_manga_list(Some("dungeon".into()), 1, Vec::new())
		.unwrap();
	assert!(found.entries.iter().any(|story| story.key == STORY));
	let none = titles(vec![select("age_rating", "Mature")]);
	assert!(none.is_empty());
}

#[aidoku_test]
fn live_authors() {
	let author = |name: &str| {
		vec![FilterValue::Text {
			id: "author".into(),
			value: name.into(),
		}]
	};
	for name in ["Dy Reitou", "dy冷凍"] {
		assert_eq!(titles(author(name)), ["Live Dungeon!"]);
	}
	let with_query = |query: &str| {
		DivineDaoLibrary
			.get_search_manga_list(Some(query.into()), 1, author("Dy Reitou"))
			.unwrap()
			.entries
			.len()
	};
	assert_eq!((with_query("dungeon"), with_query("dragon")), (1, 0));
}

#[aidoku_test]
fn live_genres() {
	let included = titles(vec![genres(&["7477"], &[])]);
	assert!(included.len() == 2);
	let status = titles(vec![
		genres(&[], &["7477"]),
		select("story_status", "Hiatus"),
	]);
	assert!(!status.is_empty() && !status.iter().any(|title| included.contains(title)));
}

#[aidoku_test]
fn review_links() {
	let link = |path: &str| {
		DivineDaoLibrary
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert!(
		matches!(link("/story/live-dungeon/"), Some(DeepLinkResult::Manga { key }) if key == STORY)
	);
	assert!(matches!(
		link("/story/live-dungeon/chapter-1/?a=b"),
		Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == STORY && key == "chapter-1"
	));
	assert!(link("/genre/action/").is_none());
}
