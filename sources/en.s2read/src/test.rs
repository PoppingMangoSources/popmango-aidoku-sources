#![expect(clippy::unwrap_used)]

use super::{BASE_URL, S2Read};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Source,
	alloc::{String, Vec, format, vec},
};
use aidoku_test::aidoku_test;
use madara::Madara;

#[aidoku_test]
fn live_site_round_trip() {
	let source = Madara::<S2Read>::new();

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
			("Scan by S2read", "scroller"),
			("HOT NEW MANGA", "scroller"),
			("Latest Updates", "chapters"),
			("POPULAR MANGA", "ranked")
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
	for index in [0, 1, 2, 3, 5, 6] {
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
	// The live synopsis stops before the site's own footer.
	let description = source.get_manga_update(
		aidoku::Manga {
			key: "/manga/the-villainess-s-nursery-official/".into(),
			..Default::default()
		},
		true,
		false,
	);
	let description = description.unwrap().description.unwrap();
	assert!(description.contains("Fiora"), "{description}");
	assert!(!description.contains("S2manga"), "{description}");
}

#[aidoku_test]
fn review_description_leaves_out_the_site_footer() {
	use aidoku::imports::html::Html;
	use madara::Impl;
	let html = Html::parse_fragment_with_url(
		r#"<div class="summary__content"><h1><a href="/manga/x/">X</a></h1>
		<p><strong>Read X / 엑스</strong></p>
		<p>Yerin is <em>reincarnated</em> as Fiora.</p>
		<p><a href="https://s2read.com/manga/?m_orderby=views"><strong><u>Search for series of same genre(s)</u></strong></a></p>
		<p>Welcome to <strong><a href="https://s2read.com/manga-tag/s2manga/">S2manga</a></strong> site, just read and feel</p></div>"#,
		BASE_URL,
	)
	.unwrap();
	let container = html.select_first(".summary__content").unwrap();
	let params = S2Read.params();
	assert_eq!(
		madara::helpers::description(&container, &params.details_description_paragraph_selector)
			.as_deref(),
		Some("**Read X / 엑스**\n\nYerin is *reincarnated* as Fiora.")
	);
}
