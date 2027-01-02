use crate::LuaComic;
use aidoku_test::aidoku_test;
use heancms::{Impl, Layout};
use serde_json::Value;

// The owner's order and layouts. The site blocks the test runner, so the template's tests read a
// page shaped like its own instead of a live one.
#[aidoku_test]
fn review_home_order() {
	let params = LuaComic.params();
	let rows: [(Option<&str>, &str); 9] = core::array::from_fn(|index| {
		let (title, layout, _) = params.home_rows[index];
		let kind = match layout {
			Layout::Banners => "banners",
			Layout::BigScroller => "big scroller",
			Layout::Scroller(_) => "scroller",
			Layout::Updates(_) => "chapters",
			Layout::Ranking => "ranking",
		};
		(title, kind)
	});
	assert_eq!(params.home_rows.len(), rows.len());
	assert_eq!(
		rows,
		[
			(None, "banners"),
			(Some("Featured"), "big scroller"),
			(Some("Popular Today"), "scroller"),
			(Some("Most Followers"), "scroller"),
			(Some("Latest Updates"), "chapters"),
			(Some("New Series"), "scroller"),
			(Some("Editor's Choice"), "big scroller"),
			(Some("Recently Completed"), "scroller"),
			(Some("Trending This Week"), "scroller"),
		]
	);
}

#[aidoku_test]
fn review_settings() {
	let settings: Value = serde_json::from_str(include_str!("../res/settings.json")).unwrap();
	let default = |key: &str| {
		settings
			.as_array()?
			.iter()
			.flat_map(|group| group["items"].as_array())
			.flatten()
			.find(|item| item["key"] == key)?["default"]
			.as_bool()
	};
	assert_eq!(default("labelNovels"), Some(true));
	assert_eq!(default("showAdult"), Some(false));
	assert_eq!(default("showLocked"), Some(false));
}

#[aidoku_test]
fn review_filters() {
	let filters: Value = serde_json::from_str(include_str!("../res/filters.json")).unwrap();
	let filter = |id: &str| {
		filters
			.as_array()
			.and_then(|filters| filters.iter().find(|filter| filter["id"] == id))
			.unwrap()
	};
	let params = LuaComic.params();
	assert_eq!(
		filter("sort")["options"].as_array().unwrap().len(),
		params.sorts.len()
	);
	// Each id the adult setting hides can still be searched for
	let ids = filter("genres")["ids"].as_array().unwrap();
	let adult: [&str; 3] = ["341", "342", "352"];
	assert_eq!(params.adult_tags, Some(adult.join(",").as_str()));
	for id in adult {
		let tagged = filter("tags")["ids"].as_array().unwrap();
		assert!(ids.iter().chain(tagged).any(|known| known == id), "{id}");
	}
}
