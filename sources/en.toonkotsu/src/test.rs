use crate::{
	SORTS, Toonkotsu,
	api::{BrowseParams, CDN_URL},
	filters::{detailed_tag_ids, shows_rated},
	home::{Layout, ROTATING_GENRES, ROTATING_PUBLISHERS, SECTIONS, title},
	keys_from_url,
	models::{Card, ChapterList, Shown, group_key},
	reader::{is_svg, page_url, retry},
	rsc::Flight,
	settings::content_ratings,
};
use aidoku::{
	ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Manga, MangaStatus, PageContent,
	Source, Viewer,
	alloc::{String, Vec, format, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		net::Request,
	},
};
use aidoku_test::aidoku_test;
use serde_json::Value;

const CARD: &str = r#"{
	"id": "w1kotsu",
	"title": "The Tower Climber",
	"cover": "cover.webp",
	"status": "completed",
	"authors": ["Author One"],
	"artists": ["Author One", "Artist Two"],
	"originalLanguage": "ko",
	"publisher": "Tapas",
	"tagNames": ["fantasy", "Action", "Longstrip"],
	"adult": "$undefined",
	"suggestive": true,
	"native": "탑 등반가",
	"editions": "$5:props:editions"
}"#;

fn card(json: &str) -> Card {
	serde_json::from_str(json).expect("card")
}

fn strings(values: &[&str]) -> Vec<String> {
	values.iter().map(|value| String::from(*value)).collect()
}

fn chapters(json: &str, deduplicate: bool) -> Vec<String> {
	blocked_chapters(json, &[], deduplicate)
}

fn blocked_chapters(json: &str, blocked: &[&str], deduplicate: bool) -> Vec<String> {
	let blocked: Vec<String> = blocked.iter().map(|name| group_key(name)).collect();
	serde_json::from_str::<ChapterList>(json)
		.expect("chapter list")
		.into_chapters(&blocked, deduplicate)
		.into_iter()
		.map(|chapter| chapter.key)
		.collect()
}

fn shown(ratings: &[&str]) -> Shown {
	Shown {
		ratings: strings(ratings),
		origins: strings(&["ja", "ko", "zh", "en"]),
		tags: Vec::new(),
		publishers: Vec::new(),
	}
}

fn settings() -> Vec<Value> {
	serde_json::from_str(include_str!("../res/settings.json")).expect("settings.json")
}

fn filters() -> Vec<Value> {
	serde_json::from_str(include_str!("../res/filters.json")).expect("filters.json")
}

fn source_json() -> Value {
	serde_json::from_str(include_str!("../res/source.json")).expect("source.json")
}

fn setting(key: &str) -> Value {
	settings()
		.into_iter()
		.flat_map(|group| group["items"].as_array().cloned().unwrap_or_default())
		.find(|item| item["key"] == key)
		.expect("setting")
}

#[aidoku_test]
fn test_only_typed_values_are_encoded() {
	let url = BrowseParams {
		tags: strings(&["Slice of Life"]),
		statuses: strings(&["ongoing", "completed"]),
		ratings: strings(&["safe", "suggestive"]),
		origins: strings(&["ko"]),
		..Default::default()
	}
	.url();
	assert!(url.contains("status=ongoing,completed"), "{url}");
	assert!(url.contains("rating=safe,suggestive"), "{url}");
	assert!(!url.contains("Slice of Life"), "{url}");
	assert!(url.contains("tags=Slice"), "{url}");
}

// Best Match leads so a typed search defaults to relevance, as the site's search does.
#[aidoku_test]
fn review_sorts_follow_the_site() {
	let sort = filters()
		.into_iter()
		.find(|filter| filter["type"] == "sort")
		.expect("sort filter");
	let names: Vec<&str> = sort["options"]
		.as_array()
		.expect("sort options")
		.iter()
		.filter_map(Value::as_str)
		.collect();
	let pairs: Vec<(&str, &str)> = names.into_iter().zip(SORTS).collect();
	assert_eq!(
		pairs,
		vec![
			("Best Match", "relevance"),
			("Most Read", "follows"),
			("Top Rated", "rating"),
			("Latest Chapter", "updated"),
			("Recently Added", "added"),
			("Title", "title"),
			("Year", "year"),
		]
	);
	assert_eq!(sort["canAscend"], true);
}

#[aidoku_test]
fn review_official_groups_are_ticked() {
	let scanlators: Vec<Vec<String>> = serde_json::from_str::<ChapterList>(
		r#"{"chapters": [
			{"id": "w1~ch1", "number": "1", "groups": [" Asura Scans ", ""]},
			{"id": "w1~ch2", "number": "2", "groups": ["Webtoon (Official)"]}
		]}"#,
	)
	.expect("chapter list")
	.into_chapters(&[], false)
	.into_iter()
	.map(|chapter| chapter.scanlators.unwrap_or_default())
	.collect();
	assert_eq!(
		scanlators,
		vec![strings(&["Webtoon ✓"]), strings(&["Asura Scans"])]
	);
}

#[aidoku_test]
fn review_home_rows_follow_the_requested_order_and_layouts() {
	let rows: Vec<(String, Layout)> = SECTIONS
		.iter()
		.map(|(id, layout)| (title(id), *layout))
		.collect();
	let genre = rows[2].0.clone();
	let publisher = rows[3].0.clone();
	let best = rows[4].0.clone();
	assert!(genre.starts_with("Most Popular "), "{genre}");
	assert!(publisher.starts_with("Most Popular on "), "{publisher}");
	assert!(best.starts_with("The Best of 20"), "{best}");
	assert_eq!(
		rows,
		vec![
			("Most Popular This Week".into(), Layout::Featured),
			("Top Rated of All Time".into(), Layout::Ranked(3)),
			(genre, Layout::Row),
			(publisher, Layout::Row),
			(best, Layout::Row),
			("Latest Titles".into(), Layout::Chapters),
			("Recently Added".into(), Layout::Row),
			("New and Popular Right Now".into(), Layout::Row),
			("Most Read of All Time".into(), Layout::Featured),
			("Finished and Loved".into(), Layout::Row),
			("Short Reads".into(), Layout::Row),
			("Long and Finished".into(), Layout::Featured),
			("Most Viewed in 90 Days".into(), Layout::Ranked(4)),
			("Updated This Week".into(), Layout::Row),
			("Little Known, Well Rated".into(), Layout::Row),
		]
	);
}

#[aidoku_test]
fn review_home_setting_lists_every_row_in_order() {
	let values: Vec<String> = setting("homeSections")["values"]
		.as_array()
		.expect("values")
		.iter()
		.filter_map(|value| value.as_str().map(String::from))
		.collect();
	let ids: Vec<String> = SECTIONS.iter().map(|(id, _)| String::from(*id)).collect();
	assert_eq!(values, ids);
	assert_eq!(setting("homeSections")["default"], Value::from(values));
}

#[aidoku_test]
fn review_publisher_rotation_adds_the_requested_five() {
	assert_eq!(
		ROTATING_PUBLISHERS[15..],
		[
			"Yen Press",
			"Tappytoon",
			"TOKYOPOP",
			"K MANGA",
			"J-Novel Club"
		]
	);
	let values = setting("publisherSpotlight")["values"].clone();
	for publisher in ROTATING_PUBLISHERS {
		assert!(
			values
				.as_array()
				.expect("values")
				.contains(&Value::from(publisher)),
			"{publisher} is not a publisherSpotlight value"
		);
	}
}

#[aidoku_test]
fn review_genre_rotation_adds_the_requested_three() {
	assert_eq!(
		ROTATING_GENRES[15..],
		["Psychological", "Villainess", "Historical"]
	);
	let values = setting("genreSpotlight")["values"].clone();
	for genre in ROTATING_GENRES {
		assert!(
			values
				.as_array()
				.expect("values")
				.contains(&Value::from(genre)),
			"{genre} is not a genreSpotlight value"
		);
	}
}

#[aidoku_test]
fn review_adult_ratings_are_opt_in() {
	assert_eq!(
		setting("contentRatings")["default"],
		serde_json::json!(["safe", "suggestive"])
	);
	assert_eq!(
		setting("contentRatings")["titles"],
		serde_json::json!(["Safe", "Suggestive", "Adult (Erotica & Pornographic)"])
	);
	defaults_set(
		"contentRatings",
		DefaultValue::StringArray(vec!["safe".into(), "adult".into()]),
	);
	assert_eq!(content_ratings(), ["safe", "erotica", "pornographic"]);
	defaults_set(
		"contentRatings",
		DefaultValue::StringArray(vec!["safe".into(), "erotica".into()]),
	);
	assert_eq!(content_ratings(), ["safe"]);
	assert_eq!(setting("popularPeriod")["default"], "week");
}

#[aidoku_test]
fn test_links() {
	assert_eq!(
		keys_from_url("https://toonkotsu.com/manga/w1kotsu?tab=chapters"),
		Some(("w1kotsu".into(), None))
	);
	assert_eq!(
		keys_from_url("https://toonkotsu.com/read/w1kotsu~x~group~ch0012"),
		Some(("w1kotsu".into(), Some("w1kotsu~x~group~ch0012".into())))
	);
	assert_eq!(keys_from_url("https://toonkotsu.com/manga/"), None);
	assert_eq!(
		keys_from_url("https://toonkotsu.com/read/no-separator"),
		None
	);
	assert_eq!(keys_from_url("https://toonkotsu.com/latest"), None);
}

#[aidoku_test]
fn test_card_is_compact() {
	let manga = Manga::from(card(CARD));
	assert_eq!(manga.key, "w1kotsu");
	assert_eq!(manga.title, "The Tower Climber");
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://img.toonkotsu.com/api/cover/w1kotsu/cover.webp?s=512")
	);
	assert_eq!(manga.content_rating, ContentRating::Suggestive);
	assert!(manga.authors.is_none() && manga.tags.is_none() && manga.description.is_none());
}

#[aidoku_test]
fn test_full_card() {
	let manga = card(CARD).into_full_manga(None, strings(&["Tower", "action"]));
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(manga.authors, Some(strings(&["Author One"])));
	assert_eq!(manga.artists, Some(strings(&["Artist Two"])));
	assert_eq!(
		manga.tags,
		Some(strings(&["Action", "fantasy", "Longstrip", "Tower"]))
	);
}

#[aidoku_test]
fn test_edition_cover() {
	let editions = serde_json::from_str(r#"{"e": "2", "o": "1"}"#).expect("editions");
	let manga = card(CARD).into_full_manga(Some(&editions), Vec::new());
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://img.toonkotsu.com/api/cover/w1kotsu/ed-e-2.webp?s=512")
	);
}

#[aidoku_test]
fn test_viewer_follows_origin() {
	let viewer = |origin: &str| {
		card(
			&CARD
				.replace("\"ko\"", origin)
				.replace(", \"Longstrip\"", ""),
		)
		.into_full_manga(None, Vec::new())
		.viewer
	};
	assert_eq!(viewer("\"ja\""), Viewer::RightToLeft);
	assert_eq!(viewer("\"en\""), Viewer::LeftToRight);
	assert_eq!(viewer("\"zh\""), Viewer::Webtoon);
	assert_eq!(viewer("null"), Viewer::Unknown);
}

#[aidoku_test]
fn test_ratings_hide_cards() {
	let safe = card(&CARD.replace("\"suggestive\": true", "\"suggestive\": false"));
	let suggestive = card(CARD);
	let adult = card(&CARD.replace("\"adult\": \"$undefined\"", "\"adult\": true"));
	for (ratings, expected) in [
		(&["safe"][..], [true, false, false]),
		(&["suggestive"][..], [false, true, false]),
		(&["erotica"][..], [false, false, true]),
		(&["pornographic"][..], [false, false, true]),
		(&[][..], [false, false, false]),
	] {
		let shown = shown(ratings);
		assert_eq!(
			[
				shown.allows(&safe),
				shown.allows(&suggestive),
				shown.allows(&adult)
			],
			expected,
			"{ratings:?}"
		);
	}
	assert_eq!(Manga::from(adult).content_rating, ContentRating::NSFW);
}

#[aidoku_test]
fn test_settings_hide_cards() {
	let card = card(CARD);
	let mut shown = shown(&["safe", "suggestive"]);
	assert!(shown.allows(&card));
	shown.origins = strings(&["ja"]);
	assert!(!shown.allows(&card));
	shown.origins = strings(&["ko"]);
	shown.tags = strings(&["Action"]);
	assert!(!shown.allows(&card));
	shown.tags.clear();
	shown.publishers = strings(&["Tapas"]);
	assert!(!shown.allows(&card));
}

#[aidoku_test]
fn test_rated_tags_follow_the_site() {
	let ratings = |values: &[&str]| strings(values);
	assert!(shows_rated(0, &ratings(&["safe"])));
	assert!(!shows_rated(1, &ratings(&["safe"])));
	assert!(shows_rated(1, &ratings(&["safe", "suggestive"])));
	assert!(!shows_rated(2, &ratings(&["safe", "suggestive"])));
	assert!(!shows_rated(2, &ratings(&["erotica"])));
	assert!(shows_rated(2, &ratings(&["suggestive", "pornographic"])));
}

#[aidoku_test]
fn test_typed_detailed_tags() {
	assert_eq!(
		detailed_tag_ids(" abortion, Not a tag ,,ABUSE"),
		strings(&["1063", "1079"])
	);
	assert!(detailed_tag_ids("").is_empty());
}

#[aidoku_test]
fn test_search_overrides_blocked_tags() {
	let params = BrowseParams {
		tags: strings(&["action"]),
		without: strings(&["Action", "Horror"]),
		detailed_tags: strings(&["1063"]),
		detailed_without: strings(&["1063", "1079"]),
		origins: strings(&["ja", "ko", "zh", "en"]),
		ratings: strings(&["safe"]),
		..Default::default()
	};
	let url = params.url();
	assert!(url.contains("without=Horror&"), "{url}");
	assert!(url.contains("bwithout=1079&"), "{url}");
	assert!(!url.contains("origin="), "{url}");
	assert!(url.contains("rating=safe"), "{url}");
}

#[aidoku_test]
fn test_cleared_setting_matches_nothing() {
	let params = BrowseParams {
		ratings: Vec::new(),
		..BrowseParams::new(1)
	};
	assert!(params.matches_nothing());
	assert!(params.search().expect("empty page").entries.is_empty());
}

// Slugs from the site's own author links.
#[aidoku_test]
fn test_author_search_sends_the_site_slug() {
	for (name, slug) in [
		("Eiichirou Oda", "by=eiichirou-oda"),
		("Man☆Gatarou", "by=mangatarou"),
		("Sleepy-C", "by=sleepy-c"),
		("Dong-Wook  Lee", "by=dong-wook-lee"),
	] {
		let params = BrowseParams {
			author: Some(name.into()),
			..BrowseParams::new(1)
		};
		let url = params.url();
		assert!(url.contains(slug), "{name}: {url}");
		assert!(!params.matches_nothing(), "{name}");
	}
	// The site ignores an empty `by` and lists everything, so a name without a slug finds nothing.
	let params = BrowseParams {
		author: Some("尾田栄一郎".into()),
		..BrowseParams::new(1)
	};
	assert!(params.matches_nothing());
	assert!(!params.url().contains("by="));
}

#[aidoku_test]
fn review_author_and_artist_search() {
	assert!(filters().iter().any(|filter| filter["id"] == "author"));
	assert_eq!(
		source_json()["config"]["supportsArtistSearch"],
		Value::Bool(true)
	);
}

const CHAPTERS: &str = r#"{
	"chapters": [
		{"id": "m~x~a~ch0001", "number": "1", "pages": 10, "groups": ["Alpha"]},
		{"id": "m~x~b~ch0001", "number": "1", "pages": 10, "groups": ["Beta"], "alt": true},
		{"id": "m~x~b~ch0002", "number": "2", "pages": 10, "groups": ["Beta"], "alt": true},
		{"id": "m~x~a~ch0002", "number": "2", "pages": 10, "groups": ["Alpha"]},
		{"id": "m~x~a~extra", "number": null, "pages": 2, "groups": ["Alpha"]},
		{"id": "m~x~b~extra", "number": null, "pages": 2, "groups": ["Beta"]}
	],
	"numbersReset": false
}"#;

#[aidoku_test]
fn review_blocked_groups_setting() {
	let item = setting("blockedGroups");
	assert_eq!(item["type"], "editable-list");
	assert_eq!(item["title"], "Blocked Scanlation Groups");
	let chapters_group = settings()
		.into_iter()
		.find(|group| group["title"] == "Chapters")
		.expect("Chapters group");
	assert_eq!(chapters_group["items"][0]["key"], "blockedGroups");
}

#[aidoku_test]
fn test_blocked_groups_leave_out_their_uploads() {
	assert_eq!(
		blocked_chapters(CHAPTERS, &[" ALPHA "], false),
		strings(&["m~x~b~extra", "m~x~b~ch0002", "m~x~b~ch0001"])
	);
	// The listed upload is blocked, so deduplicating keeps the other group's.
	assert_eq!(
		blocked_chapters(CHAPTERS, &["Alpha"], true),
		strings(&["m~x~b~extra", "m~x~b~ch0002", "m~x~b~ch0001"])
	);
}

#[aidoku_test]
fn test_blocked_groups_match_the_site() {
	let json = r#"{"chapters": [
		{"id": "c1", "number": "1", "groups": ["Alpha & Beta"]},
		{"id": "c2", "number": "2", "groups": ["Alpha", "Gamma"]},
		{"id": "c3", "number": "3", "groups": ["Webtoon (Official)"]},
		{"id": "c4", "number": "4", "groups": []},
		{"id": "c5", "number": "5", "groups": ["Alpha & Gamma"]}
	]}"#;
	assert_eq!(
		blocked_chapters(json, &["alpha", "beta", "Webtoon ✓"], false),
		strings(&["c5", "c4", "c2"])
	);
	assert_eq!(
		blocked_chapters(json, &["Webtoon"], false),
		strings(&["c5", "c4", "c2", "c1"])
	);
}

#[aidoku_test]
fn review_settings_refresh_listings() {
	for key in [
		"contentRatings",
		"origins",
		"popularPeriod",
		"homeSections",
		"blockedGroups",
	] {
		let refreshes = &setting(key)["refreshes"];
		assert!(
			refreshes
				.as_array()
				.is_some_and(|values| values.contains(&"listings".into())),
			"{key}"
		);
	}
}

// Trimmed from a captured title page: its own card points at the full copy for credits.
const TITLE_PAGE: &str = r#"0:{"P":null}
5:"$Sreact.fragment"
9:{"manga":{"id":"wd84ze5xk","title":"Gamecock","authors":"$a:props:manga:authors","artists":"$a:props:manga:artists","tagNames":["Action"],"editions":"$21:2:props:editions"},"collections":[],"groups":[]}
a:["$","div",null,{"manga":{"id":"wd84ze5xk","title":"Gamecock","authors":["Akio Tanaka","Izou Hashimoto"],"artists":["Akio Tanaka"],"tagNames":["Action"],"suggestive":"$undefined","adult":"$undefined"}}]
b:{"manga":{"id":"wgsg26j9k","title":"Glaucos","authors":["Akio Tanaka"],"artists":[]}}"#;

#[aidoku_test]
fn test_title_page_takes_the_card_with_credits() {
	let flight = Flight::from(TITLE_PAGE);
	let manga = Card::on_page(&flight, "wd84ze5xk")
		.expect("the title's card")
		.into_full_manga(None, Vec::new());
	assert_eq!(manga.title, "Gamecock");
	assert_eq!(
		manga.authors,
		Some(strings(&["Akio Tanaka", "Izou Hashimoto"]))
	);
	assert!(Card::on_page(&flight, "w0missing").is_none());
}

#[aidoku_test]
fn test_chapters_newest_first() {
	assert_eq!(
		chapters(CHAPTERS, false),
		strings(&[
			"m~x~b~extra",
			"m~x~a~extra",
			"m~x~a~ch0002",
			"m~x~b~ch0002",
			"m~x~b~ch0001",
			"m~x~a~ch0001",
		])
	);
}

#[aidoku_test]
fn test_deduplicate_keeps_the_listed_upload() {
	assert_eq!(
		chapters(CHAPTERS, true),
		strings(&["m~x~b~extra", "m~x~a~extra", "m~x~a~ch0002", "m~x~a~ch0001"])
	);
}

#[aidoku_test]
fn test_numbers_reset_per_volume() {
	let json = r#"{"chapters": [
		{"id": "m~v1~1", "volume": "1", "number": "1", "groups": []},
		{"id": "m~v2~1", "volume": "2", "number": 1, "groups": []}
	], "numbersReset": true}"#;
	assert_eq!(chapters(json, true), strings(&["m~v2~1", "m~v1~1"]));
	let json = json.replace("true}", "false}");
	assert_eq!(chapters(&json, true), strings(&["m~v1~1"]));
}

#[aidoku_test]
fn test_row_after_a_text_row_is_read() {
	// "Ünï" is 5 bytes, so the length counts bytes, and the next row starts on the same line.
	let flight = Flight::from("1:T5,Ünï2:{\"edition\":\"e\"}\n3:{\"edition\":\"o\"}\n");
	let editions: Vec<String> = ["e", "o"]
		.into_iter()
		.filter_map(|edition| {
			flight.find::<Value>(|object| object.get("edition") == Some(&Value::from(edition)))
		})
		.map(|value| value["edition"].as_str().unwrap_or_default().into())
		.collect();
	assert_eq!(editions, strings(&["e", "o"]));
}

#[aidoku_test]
fn test_chapter_thumbnails_use_the_site_url() {
	let json = r#"{"chapters": [
		{"id": "w6m366f8w~x~psvqpqjzvizw~ch0000", "number": "0", "groups": [],
			"thumb": "x:fea8f609c98fdac84140761648b4c0d28f06b0e7"},
		{"id": "w6m366f8w~x~dfnqw3h7i6qy~ch0001", "number": "1", "groups": []}
	]}"#;
	let thumbnails: Vec<Option<String>> = serde_json::from_str::<ChapterList>(json)
		.expect("chapter list")
		.into_chapters(&[], false)
		.into_iter()
		.map(|chapter| chapter.thumbnail)
		.collect();
	// The `v` value is the site's own hash of the thumb, computed by its code.
	assert_eq!(
		thumbnails,
		vec![
			None,
			Some(
				"https://toonkotsu.com/api/chapter-thumb/w6m366f8w~x~psvqpqjzvizw~ch0000?w=160&v=1th9z4k"
					.into()
			),
		]
	);
}

// Live: these read toonkotsu.com and fail where it blocks the network.

fn search(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> Vec<Manga> {
	Toonkotsu::new()
		.get_search_manga_list(query.map(String::from), page, filters)
		.expect("search")
		.entries
}

// Man☆Gatarou only drew Slaughter! Heartful Company, so the slug covers artists too.
#[aidoku_test]
fn test_artist_search() {
	let found = search(
		None,
		1,
		vec![FilterValue::Text {
			id: "artist".into(),
			value: "Man☆Gatarou".into(),
		}],
	);
	assert!(found.iter().any(|manga| manga.key == "wy0m4a8pw"));
	assert!(found.iter().any(|manga| manga.key == "w16a1n2qm"));
	assert!(found.len() < 36);
}

#[aidoku_test]
fn test_browse_pages() {
	let first = search(None, 1, Vec::new());
	let second = search(None, 2, Vec::new());
	assert_eq!(first.len(), 36);
	assert!(
		second
			.iter()
			.all(|manga| first.iter().all(|seen| seen.key != manga.key))
	);
}

#[aidoku_test]
fn test_each_rating_on_its_own() {
	for rating in ["safe", "suggestive", "erotica", "pornographic"] {
		let filter = FilterValue::MultiSelect {
			id: "rating".into(),
			included: vec![rating.into()],
			excluded: Vec::new(),
		};
		let expected = match rating {
			"safe" => ContentRating::Safe,
			"suggestive" => ContentRating::Suggestive,
			_ => ContentRating::NSFW,
		};
		let results = search(None, 1, vec![filter]);
		assert!(!results.is_empty(), "{rating}");
		assert!(
			results.iter().all(|manga| manga.content_rating == expected),
			"{rating}"
		);
	}
}

#[aidoku_test]
fn test_details_and_chapters() {
	let source = Toonkotsu::new();
	let manga = search(Some("solo leveling"), 1, Vec::new())
		.into_iter()
		.next()
		.expect("a result");
	let manga = source.get_manga_update(manga, true, true).expect("details");
	assert!(
		manga
			.authors
			.as_ref()
			.is_some_and(|authors| !authors.is_empty())
	);
	assert!(manga.description.is_some());
	assert!(manga.tags.as_ref().is_some_and(|tags| !tags.is_empty()));
	let chapter = manga
		.chapters
		.as_ref()
		.and_then(|chapters| chapters.first())
		.expect("a chapter")
		.clone();
	let pages = source.get_page_list(manga, chapter).expect("pages");
	assert!(!pages.is_empty());
}

fn slice_formats(url: &str, accept: &str) -> Option<Vec<String>> {
	let response = Request::get(url)
		.expect("request")
		.header("Referer", "https://toonkotsu.com/")
		.header("Accept", accept)
		.send()
		.expect("page");
	if !response
		.get_header("content-type")
		.is_some_and(|kind| kind.contains("svg"))
	{
		return None;
	}
	let svg = response.get_string().expect("svg");
	let mut formats: Vec<String> = svg
		.split("data:image/")
		.skip(1)
		.filter_map(|rest| rest.split(';').next().map(String::from))
		.collect();
	formats.sort_unstable();
	formats.dedup();
	Some(formats)
}

// Slices are AVIF whatever the request accepts, so the canvas has to decode AVIF.
#[aidoku_test]
fn test_slices_are_avif_for_any_accept() {
	let source = Toonkotsu::new();
	let manga = search(Some("overgeared"), 1, Vec::new())
		.into_iter()
		.next()
		.expect("a result");
	let manga = source
		.get_manga_update(manga, false, true)
		.expect("chapters");
	let chapters = manga.chapters.clone().expect("chapters");
	let url = chapters
		.into_iter()
		.filter(|chapter| chapter.chapter_number == Some(150.0))
		.flat_map(|chapter| {
			source
				.get_page_list(manga.clone(), chapter)
				.unwrap_or_default()
		})
		.filter_map(|page| match page.content {
			PageContent::Url(url, _) => Some(url),
			_ => None,
		})
		.find(|url| slice_formats(url, "image/avif,image/webp,*/*").is_some())
		.expect("a sliced page in chapter 150");
	let formats: Vec<_> = [
		"image/avif,image/webp,*/*",
		"image/webp,image/*",
		"image/jpeg,image/png",
		"*/*",
	]
	.into_iter()
	.map(|accept| (accept, slice_formats(&url, accept)))
	.collect();
	assert!(
		formats
			.iter()
			.all(|(_, kinds)| kinds.as_deref() == Some(&[String::from("avif")][..])),
		"{url}: {formats:?}"
	);
}

// A page from the app's disk cache comes without headers, so a tall one is told by its bytes.
#[aidoku_test]
fn test_tall_pages_are_told_by_their_bytes() {
	assert!(is_svg(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"));
	assert!(is_svg(b"\n  <?xml version=\"1.0\"?><svg></svg>"));
	assert!(!is_svg(b"RIFF\x00\x00\x00\x00WEBPVP8 "));
	assert!(!is_svg(b""));
}

// The site's reader asks again with `r` when its CDN fails; the site then serves the page itself.
#[aidoku_test]
fn test_retry_skips_the_cdn() {
	let source = Toonkotsu::new();
	let manga = search(Some("overgeared"), 1, Vec::new())
		.into_iter()
		.next()
		.expect("a result");
	let manga = source
		.get_manga_update(manga, false, true)
		.expect("chapters");
	let chapter = manga.chapters.clone().expect("chapters")[0].clone();
	let url = source
		.get_page_list(manga, chapter)
		.expect("pages")
		.into_iter()
		.find_map(|page| match page.content {
			PageContent::Url(url, _) => Some(url),
			_ => None,
		})
		.expect("a page");
	let plain = Request::get(&url).expect("request").data().expect("page");
	if !is_svg(&plain) {
		assert!(retry(&url).expect("page").width() > 0.0, "{url}");
	}
	let missing = url.rsplit_once('/').expect("index").0;
	assert!(retry(&format!("{missing}/99999")).is_err());
	// A retry that reached the site sends later pages there, but never covers.
	let _ = retry(&url);
	assert!(page_url(url.clone()).ends_with("r=1"), "{url}");
	let cover = format!("{CDN_URL}/api/cover/x/cover.webp?s=512");
	assert_eq!(page_url(cover.clone()), cover);
}

#[aidoku_test]
fn test_unknown_title() {
	let manga = Manga {
		key: "w0missing".into(),
		..Default::default()
	};
	assert!(
		Toonkotsu::new()
			.get_manga_update(manga, true, false)
			.is_err()
	);
}

#[aidoku_test]
fn test_pasted_link() {
	let manga = search(None, 1, Vec::new())
		.into_iter()
		.next()
		.expect("a title");
	let url = manga.url.clone().expect("url");
	assert_eq!(search(Some(&url), 1, Vec::new())[0].key, manga.key);
	assert!(matches!(
		Toonkotsu::new().handle_deep_link(url),
		Ok(Some(DeepLinkResult::Manga { key })) if key == manga.key
	));
}
