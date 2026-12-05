#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue,
	Manga, MangaPageResult, MangaStatus, PageContent, Viewer,
	alloc::{String, Vec, format, vec},
	imports::{
		defaults::{DefaultValue, defaults_set},
		std::current_date,
	},
};
use aidoku_test::aidoku_test;

// A genre id from res/filters.json that narrows the catalogue
const GENRE: &str = "28";
// A series with its credits as the site lists them
const CREDITED: &str = "/series/30e35c69-4789-4974-8896-1c16940d0d1e";
const AUTHORS: Option<&[&str]> = Some(&["Gibachan"]);
const ARTISTS: Option<&[&str]> = Some(&["Ayasaka Kyō"]);
// A series with coin chapters and a series with free chapters to read and link to
const LOCKED: &str = "/series/74ce51f6-e81d-4132-8a17-3f5a3243db0c";
const COMIC: &str = "/series/30e35c69-4789-4974-8896-1c16940d0d1e";
// The home sections the owner asked for, in order, with their layout
const HOME: &[(&str, &str)] = &[
	("Featured", "row"),
	("Popular", "ranked 3"),
	("Trending Free", "row"),
	("New", "row"),
	("Latest Chapters", "latest"),
	("One-Shot", "row"),
	("Complete", "row"),
	("Adult", "row"),
	("The Best", "ranked 5"),
];
// The sections the live home shows with its settings off
const LIVE_HOME: &[&str] = &[
	"Featured",
	"Popular",
	"Trending Free",
	"New",
	"Latest Chapters",
	"One-Shot",
	"Complete",
	"The Best",
];

fn source() -> KeyoappLivewire<ArtLapsa> {
	KeyoappLivewire::new()
}

fn search_page(query: Option<&str>, page: i32, filters: Vec<FilterValue>) -> MangaPageResult {
	source()
		.get_search_manga_list(query.map(String::from), page, filters)
		.unwrap()
}

fn search(query: Option<&str>, filters: Vec<FilterValue>) -> MangaPageResult {
	search_page(query, 1, filters)
}

fn select(id: &str, value: &str) -> FilterValue {
	FilterValue::Select {
		id: id.into(),
		value: value.into(),
	}
}

fn sort(index: i32) -> FilterValue {
	FilterValue::Sort {
		id: "sort".into(),
		index,
		ascending: false,
	}
}

fn series(key: &str) -> Manga {
	Manga {
		key: key.into(),
		..Default::default()
	}
}

fn details(manga: Manga) -> Manga {
	source().get_manga_update(manga, true, false).unwrap()
}

fn chapters(key: &str) -> Vec<Chapter> {
	source()
		.get_manga_update(series(key), false, true)
		.unwrap()
		.chapters
		.unwrap()
}

fn keys(result: &MangaPageResult) -> Vec<&str> {
	result
		.entries
		.iter()
		.map(|manga| manga.key.as_str())
		.collect()
}

fn names(names: Option<&Vec<String>>) -> Option<Vec<&str>> {
	names.map(|names| names.iter().map(String::as_str).collect())
}

fn read(manga: &str, chapter: &str) -> aidoku::Result<Vec<PageContent>> {
	Ok(source()
		.get_page_list(
			series(manga),
			Chapter {
				key: chapter.into(),
				..Default::default()
			},
		)?
		.into_iter()
		.map(|page| page.content)
		.collect())
}

#[aidoku_test]
fn review_filters_match_the_search_form() {
	let filters = include_str!("../res/filters.json");
	assert!(filters.contains("\"isGenre\": true"));
	assert!(!filters.contains("multi-select"));
	assert!(filters.find("\"type\": \"sort\"") < filters.find("\"type\": \"select\""));
}

#[aidoku_test]
fn review_locked_chapters_are_off_by_default() {
	let settings = include_str!("../res/settings.json");
	assert!(settings.contains("\"key\": \"showLocked\""));
	assert!(settings.contains("\"default\": false"));
}

#[aidoku_test]
fn search_pages_through_the_catalogue() {
	let first = search(None, vec![]);
	assert!(first.has_next_page);
	assert_eq!(first.entries.len(), 20);
	assert!(first.entries.iter().all(|manga| {
		manga.key.starts_with("/series/")
			&& !manga.title.is_empty()
			&& manga
				.cover
				.as_deref()
				.is_some_and(|cover| cover.starts_with("https://"))
			&& manga.description.is_none()
	}));
	let second = search_page(None, 2, vec![]);
	assert!(!second.entries.is_empty());
	assert!(keys(&second).iter().all(|key| !keys(&first).contains(key)));
	let past_the_end = search_page(None, 1000, vec![]);
	assert!(past_the_end.entries.is_empty() && !past_the_end.has_next_page);
}

#[aidoku_test]
fn search_finds_a_title() {
	let first = search(None, vec![]).entries.remove(0);
	let word = first
		.title
		.split(|c: char| !c.is_alphanumeric())
		.max_by_key(|word| word.len())
		.unwrap()
		.to_lowercase();
	assert!(
		search(Some(&word), vec![])
			.entries
			.iter()
			.any(|manga| manga.key == first.key)
	);
	let nothing = search(Some("zzqxwv"), vec![]);
	assert!(nothing.entries.is_empty() && !nothing.has_next_page);
	let pasted = search(Some(&format!("{BASE_URL}{}?ref=share", first.key)), vec![]);
	assert_eq!(keys(&pasted), [first.key.as_str()]);
	assert_eq!(pasted.entries[0].title, first.title);
}

#[aidoku_test]
fn sorts_change_the_order() {
	assert_ne!(
		keys(&search(None, vec![sort(1)])),
		keys(&search(None, vec![sort(2)]))
	);
	assert_ne!(
		keys(&search(None, vec![sort(3)])),
		keys(&search(None, vec![sort(0)]))
	);
}

#[aidoku_test]
fn filters_narrow_results() {
	let all = search(None, vec![]);
	let tagged = search(None, vec![select("genre", GENRE)]);
	assert!(!tagged.entries.is_empty());
	assert_ne!(keys(&tagged), keys(&all));
	let manga = search(None, vec![select("type", "manga")]).entries;
	assert!(!manga.is_empty());
	assert_eq!(details(manga[0].clone()).viewer, Viewer::RightToLeft);
	let ongoing = search(None, vec![select("status", "ongoing")]).entries;
	assert!(!ongoing.is_empty());
	assert_eq!(details(ongoing[0].clone()).status, MangaStatus::Ongoing);
	assert_ne!(
		keys(&search(None, vec![select("main_genres", "romance")])),
		keys(&all)
	);
	assert_eq!(keys(&search(None, vec![select("type", "")])), keys(&all));
}

#[aidoku_test]
fn details_read_the_facts() {
	let manga = details(series(CREDITED));
	assert!(!manga.title.is_empty());
	assert!(
		manga
			.cover
			.is_some_and(|cover| cover.starts_with("https://"))
	);
	assert!(manga.description.is_some_and(|text| !text.is_empty()));
	assert_eq!(names(manga.authors.as_ref()), AUTHORS.map(<[&str]>::to_vec));
	assert_eq!(names(manga.artists.as_ref()), ARTISTS.map(<[&str]>::to_vec));
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.viewer, Viewer::RightToLeft);
	assert_eq!(manga.url, Some(format!("{BASE_URL}{CREDITED}")));
	// Tags match the genre filter's options, so tapping one searches it
	let filters = include_str!("../res/filters.json");
	let tags = manga.tags.unwrap();
	assert!(!tags.is_empty());
	for tag in tags {
		assert!(filters.contains(&format!("\t\t\t\"{tag}\",")), "{tag}");
	}
}

#[aidoku_test]
fn locked_chapters_follow_the_setting() {
	defaults_set("showLocked", DefaultValue::Bool(true));
	let all = chapters(LOCKED);
	defaults_set("showLocked", DefaultValue::Bool(false));
	let free = chapters(LOCKED);
	assert!(all.iter().any(|chapter| chapter.locked));
	assert!(free.iter().all(|chapter| !chapter.locked));
	assert_eq!(
		free.len(),
		all.iter().filter(|chapter| !chapter.locked).count()
	);
	assert!(all.iter().all(|chapter| {
		chapter.key.starts_with("/read/")
			&& chapter.chapter_number.is_some()
			&& chapter
				.date_uploaded
				.is_none_or(|date| date <= current_date())
	}));
	assert!(
		all.iter()
			.filter(|chapter| chapter.date_uploaded.is_some())
			.count() * 2
			> all.len()
	);
	let locked = all.iter().find(|chapter| chapter.locked).unwrap();
	assert!(read(LOCKED, &locked.key).is_err());
}

#[aidoku_test]
fn chapters_read_with_only_their_keys() {
	let free = chapters(COMIC);
	assert!(!free.is_empty());
	for chapter in [free.first(), free.last()].into_iter().flatten() {
		let pages = read(COMIC, &chapter.key).unwrap();
		assert!(!pages.is_empty());
		assert!(
			pages.iter().all(
				|page| matches!(page, PageContent::Url(url, _) if url.starts_with("https://") && !url.contains('\\'))
			)
		);
	}
}

fn shape(value: &HomeComponentValue) -> String {
	match value {
		HomeComponentValue::Scroller { .. } => "row".into(),
		HomeComponentValue::MangaList {
			ranking: true,
			page_size: Some(size),
			..
		} => format!("ranked {size}"),
		HomeComponentValue::MangaChapterList { .. } => "latest".into(),
		_ => "other".into(),
	}
}

fn live_home() -> Vec<(String, String)> {
	source()
		.get_home()
		.unwrap()
		.components
		.iter()
		.map(|component| (component.title.clone().unwrap(), shape(&component.value)))
		.collect()
}

#[aidoku_test]
fn review_home_layout() {
	let sections: Vec<(&str, String)> = ArtLapsa::new()
		.params()
		.home_rows
		.iter()
		.map(|(title, _, layout)| {
			let layout = match layout {
				Layout::Row => "row".into(),
				Layout::Big => "big".into(),
				Layout::Ranked(size) => format!("ranked {size}"),
				Layout::Chapters => "latest".into(),
			};
			(*title, layout)
		})
		.collect();
	let expected: Vec<(&str, String)> = HOME
		.iter()
		.map(|(title, layout)| (*title, String::from(*layout)))
		.collect();
	assert_eq!(sections, expected);
}

#[aidoku_test]
fn home_follows_the_site() {
	let expected: Vec<(String, String)> = HOME
		.iter()
		.filter(|(title, _)| LIVE_HOME.contains(title))
		.map(|(title, layout)| (String::from(*title), String::from(*layout)))
		.collect();
	assert_eq!(live_home(), expected);
	for component in source().get_home().unwrap().components {
		match component.value {
			HomeComponentValue::Scroller { entries, .. }
			| HomeComponentValue::MangaList { entries, .. } => {
				assert!(!entries.is_empty());
				// One period's ranking: the weekly one lists nine, all three together more
				if component.title.as_deref() == Some("The Best") {
					assert!(entries.len() <= 10, "The Best mixes periods");
				}
				let mut keys: Vec<String> = entries
					.into_iter()
					.map(|link| match link.value {
						Some(aidoku::LinkValue::Manga(manga)) => {
							assert!(manga.cover.is_some() && manga.description.is_none());
							manga.key
						}
						_ => panic!("not a series"),
					})
					.collect();
				let count = keys.len();
				keys.sort_unstable();
				keys.dedup();
				assert_eq!(keys.len(), count, "a row repeats a series");
			}
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert_eq!(component.title.as_deref(), Some("Latest Chapters"));
				// The free tab fills the row while coin chapters are hidden
				assert!(entries.len() >= 6, "{} entries", entries.len());
				// Coin chapters stay hidden with the setting off
				assert!(entries.iter().all(|entry| {
					entry.manga.key.starts_with("/series/")
						&& entry.chapter.key.starts_with("/read/")
						&& !entry.chapter.locked
				}));
			}
			_ => panic!("unexpected component"),
		}
	}
}

#[aidoku_test]
fn home_latest_chapters_follow_the_setting() {
	fn latest() -> Vec<bool> {
		source()
			.get_home()
			.unwrap()
			.components
			.into_iter()
			.find_map(|component| match component.value {
				HomeComponentValue::MangaChapterList { entries, .. } => Some(
					entries
						.into_iter()
						.map(|entry| entry.chapter.locked)
						.collect(),
				),
				_ => None,
			})
			.unwrap()
	}
	defaults_set("showLocked", DefaultValue::Bool(true));
	let all = latest();
	defaults_set("showLocked", DefaultValue::Bool(false));
	let free = latest();
	// Each poster shows its newest chapter, coin or not; the free tab has its own twelve
	assert_eq!(all.len(), 12);
	assert!(
		free.len() >= 6 && free.iter().all(|locked| !locked),
		"{free:?}"
	);
}

#[aidoku_test]
fn home_adult_section_follows_the_setting() {
	defaults_set("showAdult", DefaultValue::Bool(true));
	let home = source().get_home().unwrap();
	defaults_set("showAdult", DefaultValue::Bool(false));
	let titles: Vec<&str> = home
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect();
	let adult = titles.iter().position(|title| *title == "Adult").unwrap();
	assert_eq!(titles[adult - 1], "Complete");
	assert_eq!(titles[adult + 1], "The Best");
	assert!(home.components.iter().any(|component| {
		component.title.as_deref() == Some("Adult")
			&& matches!(&component.value, HomeComponentValue::Scroller { entries, .. } if !entries.is_empty())
	}));
	assert!(!live_home().iter().any(|(title, _)| title == "Adult"));
}

#[aidoku_test]
fn deep_links_open_series_and_chapters() {
	let chapter = chapters(COMIC).remove(0);
	assert_eq!(
		source()
			.handle_deep_link(format!("{BASE_URL}{COMIC}"))
			.unwrap(),
		Some(DeepLinkResult::Manga { key: COMIC.into() })
	);
	assert_eq!(
		source()
			.handle_deep_link(format!("{BASE_URL}{}?page=2", chapter.key))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: COMIC.into(),
			key: chapter.key
		})
	);
	assert_eq!(
		source().handle_deep_link(format!("{BASE_URL}/")).unwrap(),
		None
	);
}

#[aidoku_test]
fn an_unknown_series_fails() {
	assert!(
		source()
			.get_manga_update(
				series("/series/00000000-0000-0000-0000-000000000000"),
				true,
				true
			)
			.is_err()
	);
}

#[aidoku_test]
fn mature_18_titles_are_nsfw() {
	let manga = search(Some("Bite Marks of a Scumbag"), Vec::new())
		.entries
		.into_iter()
		.find(|manga| manga.title == "Bite Marks of a Scumbag")
		.unwrap();
	let manga = details(manga);
	assert!(manga.tags.unwrap().iter().any(|tag| tag == "Mature (18+)"));
	assert_eq!(manga.content_rating, ContentRating::NSFW);
}
