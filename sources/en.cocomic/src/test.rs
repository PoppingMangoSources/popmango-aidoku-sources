#![expect(clippy::unwrap_used)]

use super::{
	Cocomic,
	helpers::{
		BASE_URL, abs_url, is_valid_genre, listing, listing_date, parse_manga_chapter_path,
		swimlane_latest, swimlane_manga, trending,
	},
};
use aidoku::{
	DeepLinkHandler, FilterValue, Home, HomeComponentValue, ListingProvider, Manga, MangaStatus,
	PageContent, Source,
	alloc::{String, Vec, format, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		html::Html,
	},
};
use aidoku_test::aidoku_test;
use madara::{Impl, Madara};

#[aidoku_test]
fn review_date_genre_chapter_and_locked_helpers() {
	assert!(listing_date("NEW").is_none());
	assert!(listing_date("5m ago").is_some());
	assert!(listing_date("2 days ago").is_some());
	assert!(is_valid_genre("Romance"));
	assert!(!is_valid_genre("Ch.133"));
	assert!(!is_valid_genre("Ch 134"));
	assert!(!is_valid_genre("Chapter 135"));
	assert!(!is_valid_genre("Publication: Ongoing"));
	assert!(!is_valid_genre("Bato Status: Complete"));
	assert_eq!(
		abs_url("/www/wwwroot/work_1/chap_1.webp").as_deref(),
		Some("https://cdn2.cocomic.co/work_1/chap_1.webp")
	);
	assert_eq!(
		parse_manga_chapter_path("https://cocomic.co/manga/foo/ep-2/"),
		Some((
			String::from("/manga/foo/"),
			Some(String::from("/manga/foo/ep-2/"))
		))
	);

	let home_fixture = Html::parse_with_url(
		r#"
		<script>var ccTrendingList=[{"rank":"Top 1","title":"The Cheat Batter Takes All","tags":["Comedy","Adult","Ch.12"],"status":"On-going","desc":"MENG-HO is a college baseball player.","cover":"https:\/\/cocomic.co\/wp-content\/uploads\/cheat.jpeg","url":"https:\/\/cocomic.co\/manga\/the-cheat-batter-takes-all\/","id":59528},{"title":"No Link","url":"https:\/\/cocomic.co\/"}];</script>
		<div class="mobile-swimlane-section">
			<h3 class="swimlane-heading">Popular Manga</h3>
			<div class="swimlane-scroll-container" data-popular-period="week"><div class="mobile-swimlane-card">
				<a href="https://cocomic.co/manga/weekly/" class="swimlane-title">Weekly</a>
			</div></div>
			<div class="swimlane-scroll-container" data-popular-period="month"><div class="mobile-swimlane-card">
				<a href="https://cocomic.co/manga/monthly/" class="swimlane-title">Monthly</a>
			</div></div>
		</div>
		<div class="mobile-swimlane-section">
			<h3 class="swimlane-heading">Latest Updates</h3>
			<div class="mobile-swimlane-card">
				<a href="https://cocomic.co/manga/repeat-student-m/" class="swimlane-title">Repeat Student M</a>
				<a href="https://cocomic.co/manga/repeat-student-m/" class="swimlane-chap">Ch. 1</a>
			</div>
			<div class="mobile-swimlane-card">
				<a href="https://cocomic.co/manga/shin-black-jack/" class="swimlane-poster-wrap"><img src="https://cocomic.co/c1.jpg"></a>
				<a href="https://cocomic.co/manga/shin-black-jack/" class="swimlane-title">Shin Black Jack</a>
				<a href="https://cocomic.co/manga/shin-black-jack/chapter-57/" class="chapter-row"><span class="chapter-num">Ch. 57</span><span class="chapter-time">Just now</span></a>
				<a href="https://cocomic.co/manga/shin-black-jack/chapter-56/" class="chapter-row"><span class="chapter-num">Ch. 56</span><span class="chapter-time">5mo ago</span></a>
			</div>
		</div>
		"#,
		BASE_URL,
	)
	.unwrap();
	let latest = swimlane_latest(&home_fixture, "Latest Updates");
	assert_eq!(latest.len(), 1);
	assert_eq!(latest[0].chapter.key, "/manga/shin-black-jack/chapter-57/");
	assert_eq!(latest[0].chapter.chapter_number, Some(57.0));
	assert_eq!(latest[0].chapter.title, None);
	assert!(latest[0].chapter.date_uploaded.is_some());

	let popular: Vec<_> = swimlane_manga(&home_fixture, "Popular Manga")
		.into_iter()
		.map(|manga| manga.key)
		.collect();
	assert_eq!(popular, ["/manga/weekly/"]);

	let impl_src = Cocomic::new();
	let status = |text: &str| impl_src.get_manga_status(text);
	let hero = trending(&home_fixture, status);
	assert_eq!(hero.len(), 1);
	assert_eq!(hero[0].key, "/manga/the-cheat-batter-takes-all/");
	assert_eq!(hero[0].title, "The Cheat Batter Takes All");
	assert_eq!(hero[0].status, MangaStatus::Ongoing);
	assert_eq!(
		hero[0].tags,
		Some(vec![String::from("Adult"), String::from("Comedy")])
	);
	assert!(hero[0].cover.is_some() && hero[0].description.is_some());

	// The site's cache can serve the same script base64-encoded.
	let encoded = Html::parse_with_url(
		r#"<script src="data:text/javascript;base64,dmFyIGNjVHJlbmRpbmdMaXN0PVt7InRpdGxlIjoiRG9nIGFuZCBCaXJkIiwidXJsIjoiaHR0cHM6XC9cL2NvY29taWMuY29cL21hbmdhXC9kb2ctYW5kLWJpcmRcLyIsInN0YXR1cyI6IkNvbXBsZXRlZCIsInRhZ3MiOlsiWWFvaSJdfV07c3dpdGNoVHJlbmRpbmcoMCk7"></script>"#,
		BASE_URL,
	)
	.unwrap();
	let hero = trending(&encoded, status);
	assert_eq!(hero.len(), 1);
	assert_eq!(hero[0].key, "/manga/dog-and-bird/");
	assert_eq!(hero[0].status, MangaStatus::Completed);

	// The template's own chapter parser reads Cocomic's rows, coins included.
	let params = impl_src.params();
	let ch_doc = Html::parse_with_url(
		r#"
		<ul>
			<li class="wp-manga-chapter premium">
				<span class="coin">15</span>
				<a href="https://cocomic.co/manga/foo/chapter-10/"> Chapter 10 </a>
				<span class="chapter-release-date"><i>May 26, 2026</i></span>
			</li>
			<li class="wp-manga-chapter free-chap">
				<span class="coin free">Free</span>
				<a href="https://cocomic.co/manga/foo/chapter-9/"> Chapter 9 - The Duel </a>
			</li>
		</ul>
		"#,
		BASE_URL,
	)
	.unwrap();
	let parsed: Vec<_> = ch_doc
		.select(&params.chapter_selector)
		.unwrap()
		.filter_map(|el| impl_src.parse_chapter_element(&params, el))
		.collect();
	assert_eq!(parsed.len(), 2);
	assert!(parsed[0].locked);
	assert!(!parsed[1].locked);
	assert_eq!(parsed[0].key, "/manga/foo/chapter-10/");
	assert_eq!(parsed[0].title, None);
	assert!(parsed[0].date_uploaded.is_some());
	assert_eq!(parsed[1].title.as_deref(), Some("The Duel"));
}

#[aidoku_test]
fn review_listings_follow_their_sort() {
	let source = Madara::<Cocomic>::new();
	let mut firsts = Vec::new();
	for (id, name) in [
		("trending", "Trending Now"),
		("latest", "Latest Updates"),
		("views", "Popular Manga"),
		("new-manga", "New Comics"),
	] {
		let page = source.get_manga_list(listing(id, name), 1).unwrap();
		assert!(page.has_next_page, "{id}");
		let second = source.get_manga_list(listing(id, name), 2).unwrap();
		assert_ne!(page.entries[0].key, second.entries[0].key, "{id}");
		firsts.push(page.entries[0].key.clone());
	}
	firsts.sort_unstable();
	firsts.dedup();
	assert!(firsts.len() > 1, "every listing opened the same list");
	assert!(
		source
			.get_manga_list(listing("unknown", "Unknown"), 1)
			.is_err()
	);
}

#[aidoku_test]
fn home_listings_search_details_and_pages() {
	defaults_set("showLocked", DefaultValue::Bool(false));
	let source = Madara::<Cocomic>::new();

	let home = source.get_home().unwrap();
	let titles: Vec<_> = home
		.components
		.iter()
		.filter_map(|c| c.title.as_deref())
		.collect();
	assert_eq!(
		titles,
		[
			"Trending",
			"Popular Manga (Week)",
			"Trending Now",
			"New Comics",
			"Latest Updates",
			"Smut",
			"Manhwa",
			"Manhua",
			"Action",
			"Manga",
			"Yaoi / BL",
		]
	);
	let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
		panic!("Trending is not a big scroller");
	};
	assert!(
		entries.len() > 1,
		"only the rendered trending series loaded"
	);
	let HomeComponentValue::MangaList {
		ranking: true,
		page_size: Some(4),
		..
	} = &home.components[1].value
	else {
		panic!("Popular Manga (Week) is not a ranked list of four");
	};
	let HomeComponentValue::MangaChapterList { entries, .. } = &home.components[4].value else {
		panic!("Latest Updates is not a chapter list");
	};
	assert!(!entries.is_empty());
	assert!(entries.iter().all(|e| e.chapter.url.is_none()));
	for component in &home.components[2..] {
		if !matches!(component.value, HomeComponentValue::MangaChapterList { .. }) {
			assert!(matches!(
				component.value,
				HomeComponentValue::Scroller { .. }
			));
		}
	}

	let list_page = source
		.get_manga_list(listing("latest", "Latest Updates"), 1)
		.unwrap();
	assert!(!list_page.entries.is_empty());
	assert!(list_page.has_next_page);

	let search = source
		.get_search_manga_list(Some("jinx".into()), 1, vec![])
		.unwrap();
	assert!(!search.entries.is_empty());

	// Genres are static in filters.json; one of them still narrows the site's search.
	let genre = source
		.get_search_manga_list(
			None,
			1,
			vec![FilterValue::MultiSelect {
				id: "genre[]".into(),
				included: vec!["action".into()],
				excluded: vec![],
			}],
		)
		.unwrap();
	assert!(!genre.entries.is_empty());

	let trainer = Manga {
		key: "/manga/genius-martial-arts-trainer/".into(),
		title: String::new(),
		..Default::default()
	};
	let details = source.get_manga_update(trainer, true, true).unwrap();
	assert!(!details.title.is_empty());
	assert!(details.cover.is_some());
	let tags = details.tags.as_ref().unwrap();
	assert!(!tags.is_empty());
	assert!(
		tags.iter().all(|t| !t.starts_with("Ch.")),
		"chapter tags leaked into details: {tags:?}"
	);
	let chapters = details.chapters.as_ref().unwrap();
	assert!(!chapters.is_empty());
	assert!(chapters.iter().all(|c| !c.locked));
	assert!(
		chapters.iter().take(5).all(|c| {
			c.title
				.as_deref()
				.is_none_or(|t| !t.to_ascii_lowercase().starts_with("chapter "))
		}),
		"chapter title repeated chapter number"
	);

	let pages = source
		.get_page_list(details.clone(), chapters[0].clone())
		.unwrap();
	assert!(!pages.is_empty());
	// Every page is a real image url, not a lazy placeholder.
	for page in &pages {
		let PageContent::Url(url, _) = &page.content else {
			panic!("page is not a url");
		};
		assert!(url.starts_with("https://"), "{url}");
		assert!(!url.contains("data:image"), "{url}");
	}

	let deep = source
		.handle_deep_link(format!("{BASE_URL}/manga/genius-martial-arts-trainer/"))
		.unwrap();
	assert!(deep.is_some());
}

#[aidoku_test]
fn artist_search_finds_each_credited_artist() {
	let source = Madara::<Cocomic>::new();
	// Its Artist chip reads "Puddy, 퍼디", which the template splits; the site's artist search
	// takes one name. The runner rejects the chip's `:contains` selector, so the split is checked
	// in the app.
	let key = "/manga/how-to-protect-the-young-master-of-the-monster-mansion-astralis/";
	let found = source
		.get_search_manga_list(
			None,
			1,
			vec![FilterValue::Text {
				id: "artist".into(),
				value: "Puddy".into(),
			}],
		)
		.unwrap();
	assert!(found.entries.iter().any(|m| m.key == key));
}
