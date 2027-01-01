use super::*;
use crate::{
	helpers::{has_genre, volume_and_title},
	models::{GraphQLResponse, HomeData, SearchData},
};
use aidoku::{
	ContentRating, HomeComponentValue, LinkValue, MangaStatus, Viewer,
	alloc::vec,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;

// Cloudflare keeps the runner off the live site, so these follow the shape of its responses

fn settings(nsfw: bool, yaoi: bool, excluded: &[&str]) {
	defaults_set("showNsfw", DefaultValue::Bool(nsfw));
	defaults_set("showYaoi", DefaultValue::Bool(yaoi));
	defaults_set(
		"excludedGenres",
		DefaultValue::StringArray(excluded.iter().map(|id| (*id).into()).collect()),
	);
}

#[aidoku_test]
fn review_home_keeps_the_requested_order() {
	let data: HomeData = serde_json::from_str(
		r#"{
			"latestPopular":[{"slug":"red-storm_123","title":"Red Storm","image":"mn/red-storm.jpg"}],
			"new":{"rows":[{"slug":"a","title":"A","image":null}],"count":48000},
			"latest":[
				{"slug":"b","title":"B","image":"b.jpg","chapters":[{"number":72,"title":"Vol.8 - Chapter 72","date":"2026-12-28T02:11:44.000Z"},{"number":71,"title":"","date":null}]},
				{"slug":"c","title":"C","image":"c.jpg","chapters":[]}
			],
			"popular":{"rows":[{"slug":"d","title":"D","image":"d.jpg"},{"slug":null,"title":"E","image":null}],"count":48000}
		}"#,
	)
	.unwrap();
	let rows = home::layout(data).components;
	let titles = rows
		.iter()
		.map(|row| row.title.as_deref().unwrap())
		.collect::<Vec<_>>();
	assert_eq!(
		titles,
		[
			"Popular Manga Updates",
			"New Manga",
			"Latest Manga",
			"Popular Manga"
		]
	);

	for (index, id) in [(0, "POPULAR"), (1, "NEW"), (3, "POPULAR")] {
		let HomeComponentValue::Scroller { entries, listing } = &rows[index].value else {
			panic!("row {index} is not a scroller");
		};
		assert_eq!(entries.len(), 1);
		assert_eq!(entries[0].subtitle, None);
		assert_eq!(listing.as_ref().unwrap().id, id);
	}
	let HomeComponentValue::Scroller { entries, .. } = &rows[0].value else {
		unreachable!()
	};
	let Some(LinkValue::Manga(manga)) = &entries[0].value else {
		panic!("not a series link");
	};
	assert_eq!(manga.key, "red-storm_123");
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://thumb.mghcdn.com/mn/red-storm.jpg")
	);

	let HomeComponentValue::MangaChapterList {
		page_size, entries, ..
	} = &rows[2].value
	else {
		panic!("Latest manga is not a chapter list");
	};
	assert_eq!(*page_size, Some(5));
	assert_eq!(entries.len(), 1);
	assert_eq!(entries[0].chapter.chapter_number, Some(72.0));
	assert_eq!(entries[0].chapter.volume_number, Some(8.0));
	assert_eq!(entries[0].chapter.title, None);
	assert_eq!(entries[0].chapter.url, None);
}

#[aidoku_test]
fn review_adult_and_yaoi_are_hidden_until_switched_on() {
	settings(false, false, &[]);
	assert_eq!(api::hide_arguments(&[]), "hideNSFW:true,hideYaoi:true");
	settings(true, false, &[]);
	assert_eq!(api::hide_arguments(&[]), "hideNSFW:false,hideYaoi:true");
	settings(false, true, &[]);
	assert_eq!(api::hide_arguments(&[]), "hideNSFW:true,hideYaoi:false");

	// Searching for a hidden genre lifts only its own switch
	settings(false, false, &[]);
	assert_eq!(
		api::hide_arguments(&["hentai".into()]),
		"hideNSFW:false,hideYaoi:true"
	);
	assert_eq!(
		api::hide_arguments(&["boys-love".into()]),
		"hideNSFW:true,hideYaoi:false"
	);
}

#[aidoku_test]
fn review_search_sends_the_sites_query() {
	settings(false, false, &[]);
	assert_eq!(
		SearchParams::default().field(1, false),
		r#"search(x:m01,q:"",genre:"all",genreMode:OR,excludeGenre:"",mod:POPULAR,hideNSFW:true,hideYaoi:true,count:true,offset:0){rows{slug,title,image},count}"#
	);

	settings(false, false, &["harem", "isekai"]);
	let search = SearchParams {
		query: r#"solo "x""#.into(),
		sort: SORTS[2],
		genres: vec!["action".into(), "romance".into()],
		genre_mode: "AND".into(),
		..Default::default()
	};
	assert_eq!(
		search.field(3, true),
		r#"search(x:m01,q:"solo \"x\"",alt:true,genre:"action,romance",genreMode:AND,excludeGenre:"harem,isekai",mod:ALPHABET,hideNSFW:true,hideYaoi:true,count:true,offset:60){rows{slug,title,image},count}"#
	);
	settings(false, false, &[]);
}

#[aidoku_test]
fn review_excluded_genres_match_names_in_the_update_feeds() {
	let excluded = ["boys-love".into(), "emperor-s-daughte".into()];
	assert!(has_genre(Some("Drama, Boys' Love"), &excluded));
	assert!(has_genre(Some("Emperor's daughte"), &excluded));
	assert!(!has_genre(Some("Drama,Romance"), &excluded));
	assert!(!has_genre(Some("Boys' Love"), &[]));
	assert!(!has_genre(None, &excluded));

	// The site lists both spellings as separate genres
	let excluded = ["super-power".into()];
	assert!(has_genre(Some("Drama, Super Power"), &excluded));
	assert!(!has_genre(Some("Drama, superpower"), &excluded));
}

#[aidoku_test]
fn review_chapter_titles_drop_the_repeated_number() {
	for (title, number, volume, name) in [
		("Chapter 68", 68.0, None, None),
		("chapter 68", 68.0, None, None),
		("Chapter68", 68.0, None, None),
		("Ch.68", 68.0, None, None),
		("Chapter 1:", 1.0, None, None),
		("", 5.0, None, None),
		("Vol.1 - Chapter 3", 3.0, Some(1.0), None),
		("Chapter 200.5", 200.5, None, None),
		("Chapter 12: Case 4", 12.0, None, Some("Case 4".to_string())),
		(
			"Chapter 2: 24 Hours",
			2.0,
			None,
			Some("24 Hours".to_string()),
		),
		("24 Hours", 24.0, None, Some("24 Hours".to_string())),
		("Chapter 9", 8.0, None, Some("Chapter 9".to_string())),
	] {
		assert_eq!(volume_and_title(title, number), (volume, name), "{title}");
	}
}

#[aidoku_test]
fn review_details_read_the_sites_fields() {
	let data: MangaData = serde_json::from_str(
		r#"{"manga":{"slug":"solo-leveling_105","title":"Solo Leveling","image":"md/solo-leveling.jpg","status":"completed","author":"Chugong; h-goon; Chugong","artist":"","genres":"Suggestive, Action,Long strip","description":"A gate opened."}}"#,
	)
	.unwrap();
	let manga = data.manga.unwrap().into_details().unwrap();
	assert_eq!(
		manga.url.as_deref(),
		Some("https://mangahub.io/manga/solo-leveling_105")
	);
	assert_eq!(
		manga.authors,
		Some(vec!["Chugong".to_string(), "h-goon".to_string()])
	);
	assert_eq!(manga.artists, None);
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_eq!(manga.tags.unwrap(), ["Action", "Long strip", "Suggestive"]);

	let missing: GraphQLResponse<MangaData> =
		serde_json::from_str(r#"{"data":{"manga":null}}"#).unwrap();
	assert!(missing.data.unwrap().manga.is_none());
}

#[aidoku_test]
fn review_reads_errors_results_and_pages() {
	let failed: GraphQLResponse<SearchData> = serde_json::from_str(
		r#"{"errors":[{"message":"API rate limit excessed","locations":[]}],"data":null}"#,
	)
	.unwrap();
	assert_eq!(failed.errors.unwrap()[0].message, "API rate limit excessed");

	let data: ChapterData = serde_json::from_str(
		r#"{"chapter":{"pages":"{\"p\":\"tales-of-demons-and-gods/543.1/\",\"i\":[\"1.webp\"]}"}}"#,
	)
	.unwrap();
	let pages: PageNames = serde_json::from_str(&data.chapter.unwrap().pages).unwrap();
	assert_eq!(pages.prefix, "tales-of-demons-and-gods/543.1/");
	assert_eq!(pages.names, ["1.webp"]);
}

#[aidoku_test]
fn review_deep_links_match_the_keys() {
	let source = MangaHub::new();
	let link = |path: &str| {
		source
			.handle_deep_link(format!("https://mangahub.io{path}"))
			.unwrap()
	};
	assert_eq!(
		link("/manga/one-piece_142"),
		Some(DeepLinkResult::Manga {
			key: "one-piece_142".into()
		})
	);
	assert_eq!(
		link("/chapter/solo-leveling_105/chapter-200.5?reloadKey=1"),
		Some(DeepLinkResult::Chapter {
			manga_key: "solo-leveling_105".into(),
			key: 200.5_f32.to_string()
		})
	);
	assert_eq!(link("/genre/action"), None);
	assert_eq!(link("/"), None);
}
