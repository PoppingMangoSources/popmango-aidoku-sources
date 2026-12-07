#![expect(clippy::unwrap_used)]

use super::{
	MangaPill,
	helpers::{
		BASE_URL, chapter_manga_key, description_text, manga_key, parse_chapter_label, search_url,
	},
	home,
};
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Listing, ListingProvider, Manga, MangaStatus, PageContent, Source, Viewer,
	alloc::{String, Vec, format, vec},
	imports::html::Html,
};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_home_matches_requested_order_and_layout() {
	let homepage = Html::parse_with_url(
		r#"
		<div class="featured-grid">
			<div class="rounded">
				<a href="/chapters/7529-10142000/kagurabachi-chapter-142"><img data-src="/7529.jpg"></a>
				<div><a href="/chapters/7529-10142000/kagurabachi-chapter-142"><div>#142</div></a>
				<a href="/manga/7529/kagurabachi"><div class="line-clamp-2">Kagurabachi</div></a></div>
			</div>
		</div>
		<div>
			<h4>New Chapters</h4>
			<div class="grid">
				<div>
					<a href="/chapters/10494-10012000/hair-chapter-12"><figure><img data-src="/10494.jpg"></figure></a>
					<div>
						<a href="/chapters/10494-10012000/hair-chapter-12"><div>#12</div></a>
						<a href="/manga/10494/hair">
							<div class="line-clamp-2 font-bold">Primary Title</div>
							<div class="line-clamp-2 text-xs">Alternate Subtitle</div>
						</a>
						<div><time-ago datetime="2026-12-07T08:07:36Z">2026-12-07</time-ago></div>
					</div>
				</div>
			</div>
		</div>
		<div class="my-4">
			<div class="flex items-center justify-between">
				<h4>Trending Mangas</h4>
				<a href="/mangas/random">Surprise Me!</a>
			</div>
			<div class="my-3 grid">
				<div><a href="/manga/1/berserk"><figure><img data-src="/1.jpg"></figure></a><div><a href="/manga/1/berserk"><div class="line-clamp-2">Berserk</div></a></div></div>
			</div>
		</div>
		"#,
		BASE_URL,
	)
	.unwrap();
	let new_page = Html::parse_with_url(
		r#"<div class="grid"><div><a href="/manga/3/third"><img data-src="/3.jpg"></a><div class="line-clamp-2">Third</div></div></div>"#,
		BASE_URL,
	)
	.unwrap();
	let built = home::layout(Some(&homepage), Some(&new_page));
	let rows: Vec<_> = built
		.components
		.iter()
		.map(|component| {
			let kind = match &component.value {
				HomeComponentValue::Scroller { entries, listing } => {
					assert!(entries.iter().all(|e| e.subtitle.is_none()));
					if component.title.as_deref() == Some("Recently Added Mangas") {
						assert_eq!(
							listing.as_ref().map(|l| l.name.as_str()),
							Some("New Mangas")
						);
					} else {
						assert!(listing.is_none());
					}
					"scroller"
				}
				HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries,
					listing,
				} => {
					assert_eq!(entries[0].manga.title, "Primary Title");
					assert_eq!(entries[0].chapter.chapter_number, Some(12.0));
					assert_eq!(entries[0].chapter.title, None);
					assert_eq!(entries[0].chapter.url, None);
					assert_eq!(
						listing.as_ref().map(|l| l.name.as_str()),
						Some("Recent Chapters")
					);
					"latest-5"
				}
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(5),
					entries,
					listing,
				} => {
					assert!(listing.is_none());
					assert!(entries.iter().all(|e| e.subtitle.is_none()));
					"ranked-5"
				}
				_ => "other",
			};
			(component.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		vec![
			("Featured Chapters", "scroller"),
			("New Chapters", "latest-5"),
			("Recently Added Mangas", "scroller"),
			("Trending Mangas", "ranked-5"),
		]
	);
}

#[aidoku_test]
fn review_search_url_combines_query_and_filters() {
	let filters = vec![
		FilterValue::Select {
			id: "type".into(),
			value: "manhua".into(),
		},
		FilterValue::Select {
			id: "status".into(),
			value: "finished".into(),
		},
		FilterValue::MultiSelect {
			id: "genre".into(),
			included: vec!["Action".into(), "Tragedy".into()],
			excluded: vec![],
		},
	];
	assert_eq!(
		search_url(Some("one"), 2, &filters),
		format!(
			"{BASE_URL}/search?page=2&q=one&type=manhua&status=finished&genre=Action&genre=Tragedy"
		)
	);
}

#[aidoku_test]
fn review_chapter_labels_and_keys() {
	assert_eq!(
		parse_chapter_label("Group 2 Chapter 386"),
		(Some(386.0), None, Some(vec![String::from("Group 2")]))
	);
	assert_eq!(
		parse_chapter_label("Chapter 142"),
		(Some(142.0), None, None)
	);
	assert_eq!(parse_chapter_label("#12.5"), (Some(12.5), None, None));
	assert_eq!(
		parse_chapter_label("Chapter 12: 12 Days Later"),
		(Some(12.0), Some(String::from("12 Days Later")), None)
	);
	assert_eq!(manga_key("https://other.example/manga/1/berserk"), None);

	let key = "/chapters/7529-10138000/kagurabachi-chapter-138";
	assert_eq!(
		chapter_manga_key(key).as_deref(),
		Some("/manga/7529/kagurabachi")
	);
	assert_eq!(
		MangaPill
			.handle_deep_link(format!("{BASE_URL}{key}"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/7529/kagurabachi".into(),
			key: key.into(),
		})
	);
	assert_eq!(
		description_text("First.<br/><br/><b>Included:</b><br/>Prototype"),
		Some(String::from("First.\n\n**Included:**  \nPrototype"))
	);
}

#[aidoku_test]
fn live_home_listings_search_details_and_pages() {
	let source = MangaPill;

	let home_layout = source.get_home().unwrap();
	let titles: Vec<_> = home_layout
		.components
		.iter()
		.filter_map(|c| c.title.as_deref())
		.collect();
	assert_eq!(
		titles,
		vec![
			"Featured Chapters",
			"New Chapters",
			"Recently Added Mangas",
			"Trending Mangas",
		]
	);

	let new_list = source
		.get_manga_list(
			Listing {
				id: "new".into(),
				name: "New Mangas".into(),
				..Default::default()
			},
			1,
		)
		.unwrap();
	assert!(!new_list.entries.is_empty());
	assert!(!new_list.has_next_page);

	let page1 = source
		.get_search_manga_list(Some("one".into()), 1, vec![])
		.unwrap();
	assert!(!page1.entries.is_empty());
	assert!(page1.has_next_page);
	let page2 = source
		.get_search_manga_list(Some("one".into()), 2, vec![])
		.unwrap();
	assert!(!page2.entries.is_empty());
	assert_ne!(page1.entries[0].key, page2.entries[0].key);

	let combined = source
		.get_search_manga_list(
			Some("one".into()),
			1,
			vec![FilterValue::Select {
				id: "type".into(),
				value: "manhua".into(),
			}],
		)
		.unwrap();
	assert!(combined.entries.len() < page1.entries.len());

	let pasted = source
		.get_search_manga_list(Some(format!("{BASE_URL}/manga/1/berserk")), 1, vec![])
		.unwrap();
	assert_eq!(pasted.entries.len(), 1);
	assert_eq!(pasted.entries[0].key, "/manga/1/berserk");
	assert!(pasted.entries[0].description.is_none());

	let details = source
		.get_manga_update(
			Manga {
				key: "/manga/1/berserk".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert_eq!(details.title, "Berserk");
	assert_eq!(details.status, MangaStatus::Ongoing);
	assert_eq!(details.viewer, Viewer::RightToLeft);
	assert_eq!(details.content_rating, ContentRating::Safe);
	assert!(
		details
			.description
			.as_deref()
			.is_some_and(|d| d.contains('\n'))
	);
	let chapters = details.chapters.unwrap();
	assert!(chapters.len() > 350);
	assert!(chapters[0].chapter_number.is_some_and(|n| n > 300.0));

	let manhua = source
		.get_manga_update(
			Manga {
				key: "/manga/25/1-2-prince".into(),
				..Default::default()
			},
			true,
			false,
		)
		.unwrap();
	assert_eq!(manhua.viewer, Viewer::Webtoon);
	assert_eq!(manhua.status, MangaStatus::Completed);

	let pages = source
		.get_page_list(
			Manga {
				key: "/manga/2/one-piece".into(),
				..Default::default()
			},
			Chapter {
				key: "/chapters/2-10001000/one-piece-chapter-1".into(),
				..Default::default()
			},
		)
		.unwrap();
	assert!(pages.len() > 40);
	assert!(
		pages
			.iter()
			.all(|p| matches!(&p.content, PageContent::Url(u, _) if u.starts_with("https://")))
	);

	assert!(
		source
			.get_manga_update(
				Manga {
					key: "/manga/999999999/nonexistent-series".into(),
					..Default::default()
				},
				true,
				true,
			)
			.is_err()
	);
}
