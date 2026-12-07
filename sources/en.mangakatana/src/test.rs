#![expect(clippy::unwrap_used)]

use super::{
	MangaKatana,
	helpers::{
		BASE_URL, manga_key, normalize_tag, page_urls, parse_chapter_label, parse_date_label,
		search_url,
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
		<div id="hot_update">
			<div class="item"><h3 class="title"><a href="/manga/first.1">First</a></h3><img src="/first.jpg"></div>
			<div class="item"><h3 class="title"><a href="/manga/first.1">First</a></h3><img src="/first.jpg"></div>
		</div>
		<div id="book_list">
			<div class="item">
				<div class="media"><div class="wrap_img"><img src="/second.jpg"></div><div class="status ongoing">Ongoing</div></div>
				<div class="text">
					<h3 class="title"><a href="/manga/second.2">Second</a><span> - Update chapter 2</span></h3>
					<div class="date">4 minutes ago</div>
					<div class="chapter"><a href="/manga/second.2/c2">Chapter 2: Arrival</a></div>
					<div class="update_time">Dec-01-2026</div>
				</div>
			</div>
		</div>
		"#,
		BASE_URL,
	)
	.unwrap();
	let new_page = Html::parse_with_url(
		r#"<div id="book_list"><div class="item"><div class="text"><h3><a href="/manga/third.3">Third</a></h3></div><img src="/third.jpg"></div></div>"#,
		BASE_URL,
	)
	.unwrap();
	let built = home::layout(Some(&homepage), Some(&new_page));
	let rows: Vec<_> = built
		.components
		.iter()
		.map(|component| {
			let kind = match &component.value {
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(3),
					entries,
					listing,
				} if entries.len() == 1 => {
					assert!(listing.is_none());
					assert!(entries.iter().all(|e| e.subtitle.is_none()));
					"ranked-3-deduped"
				}
				HomeComponentValue::Scroller { entries, .. } => {
					assert!(entries.iter().all(|e| e.subtitle.is_none()));
					"scroller"
				}
				HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries,
					..
				} => {
					assert_eq!(entries[0].manga.status, MangaStatus::Ongoing);
					assert_eq!(entries[0].chapter.chapter_number, Some(2.0));
					assert_eq!(entries[0].chapter.title.as_deref(), Some("Arrival"));
					assert_eq!(entries[0].chapter.url, None);
					assert!(entries[0].chapter.date_uploaded.is_some());
					"latest-5"
				}
				_ => "other",
			};
			(component.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		rows,
		vec![
			("Hot Updates", "ranked-3-deduped"),
			("New Manga", "scroller"),
			("Latest Updates", "latest-5"),
		]
	);
}

#[aidoku_test]
fn review_search_url_uses_single_status_and_author_tap() {
	assert_eq!(
		search_url(
			Some("one piece"),
			2,
			&[FilterValue::Select {
				id: "search_by".into(),
				value: "author".into(),
			}],
		),
		format!("{BASE_URL}/page/2?search=one%20piece&search_by=author")
	);
	assert_eq!(
		search_url(
			None,
			1,
			&[FilterValue::Text {
				id: "author".into(),
				value: "Hirakawa Aya".into(),
			}],
		),
		format!("{BASE_URL}/page/1?search=Hirakawa%20Aya&search_by=author")
	);
	let url = search_url(
		None,
		3,
		&[
			FilterValue::Sort {
				id: "order".into(),
				index: 3,
				ascending: false,
			},
			FilterValue::MultiSelect {
				id: "genre".into(),
				included: vec!["action".into(), "comedy".into()],
				excluded: vec!["adult".into()],
			},
			FilterValue::Select {
				id: "include_mode".into(),
				value: "or".into(),
			},
			FilterValue::Select {
				id: "status".into(),
				value: "1".into(),
			},
			FilterValue::Select {
				id: "chapters".into(),
				value: "10".into(),
			},
		],
	);
	assert_eq!(
		url,
		format!(
			"{BASE_URL}/manga/page/3?filter=1&order=numc&include=action_comedy&exclude=adult&include_mode=or&status=1&chapters=10"
		)
	);
}

#[aidoku_test]
fn review_chapter_labels_tags_scripts_and_deep_links() {
	assert_eq!(
		parse_chapter_label("Vol.5 Ch.12: The Turn"),
		(Some(5.0), Some(12.0), Some(String::from("The Turn")))
	);
	assert_eq!(
		parse_chapter_label("Chapter 228: 12 Days Later"),
		(None, Some(228.0), Some(String::from("12 Days Later")))
	);
	assert_eq!(parse_chapter_label("Chapter 76"), (None, Some(76.0), None));
	assert_eq!(
		parse_chapter_label("Oneshot"),
		(None, None, Some(String::from("Oneshot")))
	);
	assert_eq!(normalize_tag("4 koma"), "4 Koma");
	assert_eq!(normalize_tag("Sci-fi"), "Sci-Fi");
	assert!(parse_date_label("4 minutes ago").is_some());
	assert_eq!(manga_key("https://other.example/manga/foo.1"), None);
	assert_eq!(manga_key("https://mangakatana.com/manga/page/2"), None);

	let script = r#"var ytaw=['about:blank'];initReader('data-src',thzq);var thzq=['https://i1.example/0.jpg','about:blank','https://i1.example/1.jpg',];"#;
	assert_eq!(
		page_urls(script),
		vec![
			String::from("https://i1.example/0.jpg"),
			String::from("https://i1.example/1.jpg"),
		]
	);

	assert_eq!(
		MangaKatana
			.handle_deep_link(format!(
				"{BASE_URL}/manga/mikadono-sanshimai-wa-angai-choroi.26380/c228"
			))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/mikadono-sanshimai-wa-angai-choroi.26380".into(),
			key: "/manga/mikadono-sanshimai-wa-angai-choroi.26380/c228".into(),
		})
	);
}

#[aidoku_test]
fn live_home_listings_search_details_and_pages() {
	let source = MangaKatana::new();

	let home_layout = source.get_home().unwrap();
	let titles: Vec<_> = home_layout
		.components
		.iter()
		.filter_map(|c| c.title.as_deref())
		.collect();
	assert_eq!(titles, vec!["Hot Updates", "New Manga", "Latest Updates"]);

	let new_list = source
		.get_manga_list(
			Listing {
				id: "new".into(),
				name: "New Manga".into(),
				..Default::default()
			},
			1,
		)
		.unwrap();
	assert!(!new_list.entries.is_empty());

	let single_hit = source
		.get_search_manga_list(Some("mikadono sanshimai wa angai".into()), 1, vec![])
		.unwrap();
	assert_eq!(single_hit.entries.len(), 1);
	assert_eq!(
		single_hit.entries[0].key,
		"/manga/mikadono-sanshimai-wa-angai-choroi.26380"
	);
	assert!(single_hit.entries[0].description.is_none());

	let author_results = source
		.get_search_manga_list(
			None,
			1,
			vec![FilterValue::Text {
				id: "author".into(),
				value: "Hirakawa Aya".into(),
			}],
		)
		.unwrap();
	assert!(
		author_results
			.entries
			.iter()
			.any(|m| m.key == "/manga/mikadono-sanshimai-wa-angai-choroi.26380")
	);

	let details = source
		.get_manga_update(
			Manga {
				key: "/manga/mikadono-sanshimai-wa-angai-choroi.26380".into(),
				..Default::default()
			},
			true,
			true,
		)
		.unwrap();
	assert_eq!(details.title, "Mikadono Sanshimai wa Angai, Choroi");
	assert_eq!(details.authors, Some(vec![String::from("Hirakawa Aya")]));
	assert_eq!(details.status, MangaStatus::Ongoing);
	assert_eq!(details.viewer, Viewer::RightToLeft);
	assert_eq!(details.content_rating, ContentRating::Safe);
	assert!(
		details
			.description
			.as_deref()
			.is_some_and(|d| !d.is_empty() && !d.contains("Alt name(s):"))
	);
	let chapters = details.chapters.unwrap();
	assert!(chapters.len() > 200);
	assert!(chapters.iter().all(|c| {
		!c.title
			.as_deref()
			.unwrap_or_default()
			.starts_with("Chapter ")
	}));

	let last_key = chapters.last().unwrap().key.clone();
	let pages = source
		.get_page_list(
			Manga {
				key: details.key,
				..Default::default()
			},
			Chapter {
				key: last_key,
				..Default::default()
			},
		)
		.unwrap();
	assert!(pages.len() > 10);
	assert!(
		pages
			.iter()
			.all(|p| matches!(&p.content, PageContent::Url(u, _) if u.starts_with("https://")))
	);
}
