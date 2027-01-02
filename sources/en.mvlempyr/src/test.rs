use crate::{
	BASE_URL, Mvlempyr, PAGE_SIZE,
	helpers::{chapter_title, escape_markdown, name_to_key},
	home,
	models::{Novel, NovelDetails, Post},
	search::{Search, sort_novels},
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Listing, ListingProvider, Manga, MangaStatus, PageContent, Source,
	alloc::{String, Vec, string::ToString, vec},
	imports::{html::Html, net::Request},
	prelude::*,
};
use aidoku_test::aidoku_test;

fn listing(id: &str) -> Listing {
	Listing {
		id: id.into(),
		..Default::default()
	}
}

fn keys(entries: &[Manga]) -> Vec<String> {
	entries.iter().map(|manga| manga.key.clone()).collect()
}

fn genres(included: &[&str], excluded: &[&str]) -> FilterValue {
	FilterValue::MultiSelect {
		id: "genres".into(),
		included: included.iter().map(|genre| genre.to_string()).collect(),
		excluded: excluded.iter().map(|genre| genre.to_string()).collect(),
	}
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

#[aidoku_test]
fn review_chapter_titles() {
	for (name, number, title) in [
		("Chapter 701: Dungeon", 701, Some("Dungeon")),
		("Chapter 871 No Escape", 871, Some("No Escape")),
		("Chapter 302 - Ghost Town", 302, Some("Ghost Town")),
		("Chapter 128 (Fixed)", 128, Some("(Fixed)")),
		("Chapter 335", 335, None),
		// Side chapters shift the site's count away from the book's
		("Chapter 319", 320, Some("Chapter 319")),
		("Chapter 320", 32, Some("Chapter 320")),
	] {
		assert_eq!(chapter_title(name, number).as_deref(), title, "{name}");
	}
}

#[aidoku_test]
fn review_update_keys() {
	for (name, key) in [
		(
			"My Three Wives Are Beautiful Vampires.",
			"my-three-wives-are-beautiful-vampires",
		),
		("Class...But I am Secretly", "class-but-i-am-secretly"),
		(
			"I Can Hear Pokémon’s Thoughts",
			"i-can-hear-pokemons-thoughts",
		),
		("The Extra's Advent", "the-extra-s-advent"),
	] {
		assert_eq!(name_to_key(name), key);
	}
}

#[aidoku_test]
fn review_reader_text_stays_plain() {
	assert_eq!(escape_markdown("[Level up] *5"), "\\[Level up\\] \\*5");
	assert_eq!(escape_markdown("- Yes - no"), "\\- Yes - no");
}

#[aidoku_test]
fn review_details() {
	let details: NovelDetails = serde_json::from_str(
		r#"{"name":"A","slug":"a","novel-code":7,"author-name":"One, Two","associated-names":"",
		"genre":["Romance","Action"],"tags":["R-18"],"status":"Completed","language":"English",
		"year":"","total-chapters":3,"average-review":4,"total-reviews":1,"rank":1,
		"monthly-rank":2,"weekly-rank":3,"synopsis":"<p id=\"\">First</p><p>Second</p>"}"#,
	)
	.unwrap();
	assert_eq!(details.novel.year, None);
	let manga = Manga::from(details);
	assert_eq!(manga.description.as_deref(), Some("First\n\nSecond"));
	assert_eq!(manga.authors, Some(vec!["One, Two".into()]));
	assert_eq!(
		manga.tags,
		Some(vec!["Action".into(), "R-18".into(), "Romance".into()])
	);
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
}

#[aidoku_test]
fn review_site_search_rules() {
	let novel = |slug: &str, author: &str, average: f32, reviews: u32| -> Novel {
		serde_json::from_str(&format!(
			r#"{{"name":"A","slug":"{slug}","novel-code":7,"author-name":"{author}","associated-names":"",
			"genre":[],"tags":[],"status":"Ongoing","language":"English","year":2020,"total-chapters":3,
			"average-review":{average},"total-reviews":{reviews},"rank":1,"monthly-rank":2,"weekly-rank":3}}"#
		))
		.unwrap()
	};
	let novels = [
		novel("one-review", "Gu Zhen Ren", 5.0, 1),
		novel("unrated", "Norah", 0.0, 0),
		novel("well-reviewed", "Guiltythree", 4.8, 100),
	];
	let mut sorted: Vec<&Novel> = novels.iter().collect();
	sort_novels(&mut sorted, "top_rated");
	let slugs: Vec<&str> = sorted.iter().map(|novel| novel.slug.as_str()).collect();
	assert_eq!(slugs, ["well-reviewed", "one-review", "unrated"]);

	let found = |id: &str, value: &str| -> Vec<&str> {
		let filter = FilterValue::Text {
			id: id.into(),
			value: value.into(),
		};
		let search = Search::new(None, vec![filter]);
		novels
			.iter()
			.filter(|novel| search.matches(novel))
			.map(|novel| novel.slug.as_str())
			.collect()
	};
	assert_eq!(
		found("author", "norah, GUILTY"),
		["unrated", "well-reviewed"]
	);
	assert_eq!(found("author_exclude", "norah, GUILTY"), ["one-review"]);
	assert_eq!(found("author", " , ").len(), 3);
}

#[aidoku_test]
fn review_home_rows_in_order() {
	let card = |class: &str| {
		format!(
			r#"<section class="{class}-section"><div role="listitem"><a title="" href="/novel/a">
			<img src="https://a/300/7.webp" alt="A"></a></div></section>"#
		)
	};
	let slide = r#"<section class="random-find-section"><div role="listitem" class="slide_item">
		<a href="/novel/b"><img src="https://a/600/8.webp" alt="B">
		<div class="novelstatustextmedium">Ongoing</div><div class="mini-rating-text">4.5</div></a>
		<div role="listitem"><a href="/genre/romance">Romance</a></div>
		<div role="listitem"><a href="/genre/action">Action</a></div>
		<p class="novelsynopsis">Text</p></div></section>"#;
	let rows: String = [
		"new-arrivals",
		"popular",
		"trending",
		"completed",
		"recommended",
		"romance",
		"r18",
	]
	.into_iter()
	.map(card)
	.collect();
	let post = |chapter: u32| {
		format!(
			r#"{{"date_gmt":"2027-01-01T13:41:49","acf":{{"novel_code":7,"novel_name":"A",
			"chapter_number":{chapter},"ch_name":"Chapter {chapter}: Name"}}}}"#
		)
	};
	let posts: Vec<Post> = serde_json::from_str(&format!("[{},{}]", post(2), post(1))).unwrap();
	let layout = home::layout(
		&Html::parse_with_url(format!("{rows}{slide}"), BASE_URL).unwrap(),
		posts,
	);
	let titles: Vec<&str> = layout
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect();
	assert_eq!(
		titles,
		[
			"Random Find",
			"Popular",
			"Trending",
			"Recommended",
			"New Updates",
			"New Arrivals",
			"Completed",
			"Romance"
		]
	);
	for component in layout.components {
		match component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				let featured = &entries[0];
				assert_eq!(featured.key, "b");
				assert_eq!(featured.status, MangaStatus::Ongoing);
				assert_eq!(featured.description.as_deref(), Some("Text"));
				assert_eq!(
					featured.tags,
					Some(vec!["★ 4.5".into(), "Action".into(), "Romance".into()])
				);
			}
			HomeComponentValue::Scroller { entries, .. } => {
				assert_eq!(entries.len(), 1);
				assert_eq!(entries[0].subtitle, None);
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert_eq!(entries.len(), 1);
				assert_eq!(entries[0].chapter.key, "7-2");
			}
			_ => panic!("unexpected row"),
		}
	}
}

#[aidoku_test]
fn live_home() {
	let source = Mvlempyr::new();
	let layout = source.get_home().unwrap();
	assert_eq!(layout.components.len(), 8);
	for component in layout.components {
		let title = component.title.unwrap();
		let count = match component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert!(entries.iter().all(|manga| {
					manga.cover.is_some()
						&& manga.description.is_some()
						&& manga.status != MangaStatus::Unknown
						&& manga.tags.as_ref().is_some_and(|tags| tags.len() > 1)
				}));
				entries.len()
			}
			HomeComponentValue::Scroller { entries, listing } => {
				assert!(
					entries
						.iter()
						.all(|entry| !entry.title.is_empty() && entry.image_url.is_some())
				);
				if listing.is_some_and(|listing| listing.id == "new_arrivals") {
					let page = source
						.get_manga_list(self::listing("new_arrivals"), 1)
						.unwrap();
					assert_eq!(page.entries.len(), PAGE_SIZE);
				}
				entries.len()
			}
			HomeComponentValue::MangaChapterList { entries, .. } => entries.len(),
			_ => panic!("unexpected row"),
		};
		println!("{title}: {count}");
		assert!(count >= 9, "{title}: {count}");
	}
}

#[aidoku_test]
fn live_browse() {
	let source = Mvlempyr::new();
	let browse = |page, query: Option<&str>, filters| {
		source
			.get_search_manga_list(query.map(Into::into), page, filters)
			.unwrap()
	};
	// The server's pages and the catalogue list the same novels in the same order
	let second = browse(2, None, vec![]);
	assert!(second.has_next_page);
	assert_eq!(
		keys(&second.entries),
		keys(
			&browse(
				2,
				None,
				vec![select("language", ""), genres(&[], &["None"])]
			)
			.entries
		)
	);
	let mut firsts = Vec::new();
	for index in 1..10 {
		let sorted = browse(
			1,
			None,
			vec![FilterValue::Sort {
				id: "sort".into(),
				index,
				ascending: false,
			}],
		);
		assert_eq!(sorted.entries.len(), PAGE_SIZE);
		let first = keys(&sorted.entries);
		assert!(!firsts.contains(&first), "sort {index}");
		firsts.push(first);
	}
	let found = browse(1, Some("beautiful vampires wives"), vec![]);
	assert!(keys(&found.entries).contains(&"my-three-wives-are-beautiful-vampires".into()));
	assert!(!found.has_next_page);
	let count = |filters| {
		let mut page = 1;
		while browse(page, Some("dragon"), vec![]).has_next_page && page < 3 {
			page += 1;
		}
		browse(1, Some("dragon"), filters).entries.len()
	};
	assert_eq!(count(vec![select("status", "Hiatus")]), 0);
	assert_eq!(count(vec![genres(&["Yaoi", "Mecha", "Sports"], &[])]), 0);
	assert!(
		count(vec![
			genres(&["Yaoi", "Mecha", "Sports"], &[]),
			select("genre_match", "any")
		]) > 0
	);
	assert!(
		count(vec![FilterValue::Range {
			id: "year".into(),
			from: Some(2015.0),
			to: Some(2016.0)
		}]) > 0
	);
	assert_eq!(
		count(vec![FilterValue::Range {
			id: "chapters".into(),
			from: Some(90000.0),
			to: None
		}]),
		0
	);
	let author = browse(
		1,
		None,
		vec![FilterValue::Text {
			id: "author".into(),
			value: "Guiltythree".into(),
		}],
	);
	assert!(keys(&author.entries).contains(&"shadow-slave".into()));
}

#[aidoku_test]
fn live_listings() {
	let source = Mvlempyr::new();
	for id in ["latest", "new_arrivals", "completed", "romance"] {
		let first = source.get_manga_list(listing(id), 1).unwrap();
		let second = source.get_manga_list(listing(id), 2).unwrap();
		assert!(first.has_next_page && !second.entries.is_empty(), "{id}");
		assert!(keys(&first.entries) != keys(&second.entries), "{id}");
	}
	let ranking = source
		.get_search_manga_list(
			None,
			1,
			vec![FilterValue::Sort {
				id: "sort".into(),
				index: 9,
				ascending: false,
			}],
		)
		.unwrap();
	assert_eq!(ranking.entries[0].key, "shadow-slave");
}

#[aidoku_test]
fn live_novel() {
	let source = Mvlempyr::new();
	let update = |key: &str, details| {
		source
			.get_manga_update(
				Manga {
					key: key.into(),
					..Default::default()
				},
				details,
				true,
			)
			.unwrap()
	};
	let manga = update("cultivation-chat-group", true);
	assert_eq!(manga.title, "Cultivation Chat Group");
	assert_eq!(manga.status, MangaStatus::Completed);
	assert!(manga.description.unwrap().contains("\n\n"));
	let chapters = manga.chapters.unwrap();
	assert!(chapters.len() > 3000);
	assert!(
		chapters
			.windows(2)
			.all(|pair| pair[0].chapter_number > pair[1].chapter_number)
	);
	let first = chapters.last().unwrap();
	assert_eq!(first.key, "4-1");
	let pages = source
		.get_page_list(Manga::default(), first.clone())
		.unwrap();
	match &pages[0].content {
		PageContent::Text(text) => {
			assert!(text.starts_with("2019, May 20th, Monday.\n\n"));
			assert!(!text.contains('<'));
		}
		_ => panic!("not text"),
	}
	assert!(
		source
			.get_page_list(
				Manga::default(),
				Chapter {
					key: "4-999999".into(),
					..Default::default()
				}
			)
			.is_err()
	);
	// An update row's key that differs from the slug still opens its novel
	let renamed = update("milf-hunting-in-underworld", false);
	assert!(!renamed.chapters.unwrap().is_empty());
	assert!(
		source
			.get_manga_update(
				Manga {
					key: "no-such-novel".into(),
					..Default::default()
				},
				true,
				false
			)
			.is_err()
	);
	let cover = update("shadow-slave", true).cover.unwrap();
	assert_eq!(
		Request::get(cover).unwrap().send().unwrap().status_code(),
		200
	);
}

#[aidoku_test]
fn live_deep_links() {
	let source = Mvlempyr::new();
	let open = |path: &str| {
		source
			.handle_deep_link(format!("{BASE_URL}{path}"))
			.unwrap()
	};
	assert!(
		matches!(open("/novel/shadow-slave?x=1"), Some(DeepLinkResult::Manga { key }) if key == "shadow-slave")
	);
	assert!(matches!(
		open("/chapter/4-900"),
		Some(DeepLinkResult::Chapter { manga_key, key }) if manga_key == "cultivation-chat-group" && key == "4-900"
	));
	assert!(open("/rankings").is_none());
}
