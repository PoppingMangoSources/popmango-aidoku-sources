#![expect(clippy::unwrap_used)]

use super::{BASE_URL, GourmetScans};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, DynamicFilters, FilterValue, Home, HomeComponentValue, Manga,
	MangaPageResult, Source,
	alloc::{String, Vec, format, vec},
	imports::html::Html,
	prelude::*,
};
use aidoku_test::aidoku_test;
use madara::{Impl, Madara};

#[aidoku_test]
fn review_home_preserves_independent_sections_and_errors() {
	let params = GourmetScans.params();
	let homepage = || {
		Html::parse_with_url(
		r#"<div class="widget-manga-popular-slider"><div class="widget-heading"><h5 class="heading">Popular</h5></div><div class="slider__item"><div class="post-title"><a href="/project/title/">Title</a></div></div></div>
		<div class="page-listing-item"><div class="page-item-detail"><div class="post-title"><a href="/project/title/">Title</a></div><div class="chapter-item"><span class="chapter"><a href="/project/title/chapter-1/">Chapter 1</a></span></div></div></div>
		<div class="widget-manga-recent"><div class="widget-heading"><h5 class="heading">Daily</h5></div><div class="popular-item-wrap"><h5 class="widget-title"><a href="/project/other/">Other</a></h5></div></div>"#,
		BASE_URL,
	).unwrap()
	};
	let completed = || MangaPageResult {
		entries: vec![Manga {
			key: "/project/completed/".into(),
			title: "Completed title".into(),
			..Default::default()
		}],
		has_next_page: false,
	};
	let layout = super::home::parse(&params, Err(error!("HTTP 503")), Ok(completed())).unwrap();
	assert_eq!(layout.components.len(), 1);
	assert_eq!(layout.components[0].title.as_deref(), Some("Completed"));
	let layout = super::home::parse(&params, Ok(homepage()), Err(error!("HTTP 429"))).unwrap();
	assert_eq!(layout.components.len(), 3);
	let layout = super::home::parse(&params, Ok(homepage()), Ok(completed())).unwrap();
	assert_eq!(
		layout
			.components
			.iter()
			.map(|c| c.title.as_deref())
			.collect::<Vec<_>>(),
		vec![
			Some("Popular"),
			Some("Latest Updates"),
			Some("Completed"),
			Some("Daily")
		]
	);
	let error =
		super::home::parse(&params, Err(error!("HTTP 503")), Err(error!("HTTP 429"))).unwrap_err();
	assert!(format!("{error:?}").contains("429"));
	let error = super::home::parse(
		&params,
		Err(error!("HTTP 503")),
		Ok(MangaPageResult {
			entries: Vec::new(),
			has_next_page: false,
		}),
	)
	.unwrap_err();
	assert!(format!("{error:?}").contains("503"));
}

#[aidoku_test]
fn fundraiser_redirect_says_so() {
	let source = Madara::<GourmetScans>::new();
	// While the site redirects to its Ko-fi, every request names that instead of parsing nothing.
	let results = [
		source.get_home().map(|_| ()),
		source.get_search_manga_list(None, 1, vec![]).map(|_| ()),
		source.get_dynamic_filters().map(|_| ()),
	];
	let redirected = results
		.iter()
		.filter(|result| {
			result
				.as_ref()
				.is_err_and(|e| format!("{e:?}").contains("Ko-fi"))
		})
		.count();
	assert!(redirected == 0 || redirected == results.len());
	if redirected == 0 {
		assert!(results.iter().all(Result::is_ok));
	}
}

#[aidoku_test]
fn live_site_round_trip() {
	let source = Madara::<GourmetScans>::new();

	// The site's own headings and order, with the row kinds the owner chose for each.
	let home = source.get_home().unwrap();
	let layout: Vec<_> = home
		.components
		.iter()
		.map(|c| {
			let kind = match c.value {
				HomeComponentValue::Scroller { .. } => "scroller",
				HomeComponentValue::MangaChapterList { .. } => "chapters",
				HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(3),
					..
				} => "ranked",
				_ => "other",
			};
			(c.title.as_deref().unwrap_or_default(), kind)
		})
		.collect();
	assert_eq!(
		layout,
		[
			("MOST POPULAR", "scroller"),
			("LATEST UPDATES", "chapters"),
			("Completed", "scroller")
		]
	);

	let first = source.get_search_manga_list(None, 1, vec![]).unwrap();
	assert!(!first.entries.is_empty());
	assert!(first.has_next_page);
	let second = source.get_search_manga_list(None, 2, vec![]).unwrap();
	assert!(!second.entries.is_empty());
	assert!(
		second
			.entries
			.iter()
			.all(|m| first.entries.iter().all(|f| f.key != m.key))
	);
	assert!(!source.get_dynamic_filters().unwrap().is_empty());
	for index in [0, 1, 2, 3, 4, 5, 6] {
		let sorted = source
			.get_search_manga_list(
				None,
				1,
				vec![FilterValue::Sort {
					id: "m_orderby".into(),
					index,
					ascending: false,
				}],
			)
			.unwrap();
		assert!(!sorted.entries.is_empty(), "sort {index} is empty");
	}

	let manga = first.entries.into_iter().next().unwrap();
	let query = String::from(manga.title.trim_end_matches(" (Novel)"));
	let found = source
		.get_search_manga_list(Some(query), 1, vec![])
		.unwrap();
	assert!(found.entries.iter().any(|m| m.key == manga.key));

	let key = manga.key.clone();
	assert_eq!(
		source.handle_deep_link(format!("{BASE_URL}{key}")).unwrap(),
		Some(DeepLinkResult::Manga { key: key.clone() })
	);
	let manga = source.get_manga_update(manga, true, true).unwrap();
	assert!(!manga.title.is_empty());
	assert!(manga.cover.is_some());
	let chapter = manga.chapters.as_ref().unwrap().last().unwrap().clone();
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}{}", chapter.key))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key,
			key: chapter.key.clone(),
		})
	);
	assert!(!source.get_page_list(manga, chapter).unwrap().is_empty());
}
