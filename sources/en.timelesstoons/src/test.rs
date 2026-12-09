#![expect(clippy::unwrap_used)]

use super::*;
use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Home, HomeComponentValue, Manga,
	MangaPageResult, MangaStatus, PageContent, Viewer,
	alloc::{String, Vec, format, vec},
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;

// A genre, a type and a status from res/filters.json that each narrow the catalogue
const GENRE: &str = "action";
const GENRE_NAME: &str = "Action";
const TYPE: &str = "manhwa";
const STATUS: &str = "completed";
// A series in the layout that lists credits beside their roles, with coin chapters
const CREDITED: &str = "/that-s-not-love";
const LOCKED: &str = CREDITED;
const COMIC: &str = CREDITED;
// The home sections the owner asked for, in order, with their layout
const HOME: &[(&str, &str)] = &[
	("Featured Series", "big"),
	("Trending Now", "row"),
	("Recently Updated", "latest"),
	("Editor's Choice", "row"),
	("Newly Added Series", "big"),
];
// Featured cards name the type before the genres
const TYPES: &[&str] = &["Manga", "Manhwa", "Manhua", "Mangatoon", "Novel"];

fn source() -> KeyoappV2<TimelessToons> {
	KeyoappV2::new()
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

fn genres(included: &[&str]) -> FilterValue {
	FilterValue::MultiSelect {
		id: "genre".into(),
		included: included.iter().map(|value| (*value).into()).collect(),
		excluded: Vec::new(),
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

fn read(manga: &str, chapter: &str) -> Vec<PageContent> {
	source()
		.get_page_list(
			series(manga),
			Chapter {
				key: chapter.into(),
				..Default::default()
			},
		)
		.unwrap()
		.into_iter()
		.map(|page| page.content)
		.collect()
}

#[aidoku_test]
fn review_filters_are_include_only() {
	let filters = include_str!("../res/filters.json");
	assert_eq!(filters.matches("\"canExclude\": false").count(), 1);
	assert!(!filters.contains("\"canExclude\": true"));
	assert!(filters.contains("\"isGenre\": true"));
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
	assert!(first.entries.len() > 10);
	assert!(first.entries.iter().all(|manga| {
		manga.key.starts_with('/') && manga.cover.is_some() && manga.description.is_none()
	}));
	let second = search_page(None, 2, vec![]);
	assert!(!second.entries.is_empty());
	assert!(keys(&second).iter().all(|key| !keys(&first).contains(key)));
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
	let pasted = search(Some(&format!("{BASE_URL}{}", first.key)), vec![]);
	assert_eq!(keys(&pasted), [first.key.as_str()]);
}

#[aidoku_test]
fn sorts_change_the_order() {
	assert_ne!(
		keys(&search(None, vec![sort(5)])),
		keys(&search(None, vec![sort(6)]))
	);
	assert_ne!(
		keys(&search(None, vec![sort(4)])),
		keys(&search(None, vec![]))
	);
}

#[aidoku_test]
fn filters_narrow_results() {
	let all = search(None, vec![]);
	let tagged = search(None, vec![genres(&[GENRE])]);
	assert!(!tagged.entries.is_empty());
	assert_ne!(keys(&tagged), keys(&all));
	// A tapped tag sends its name, which finds the same series
	assert_eq!(
		keys(&search(None, vec![select("genre", GENRE_NAME)])),
		keys(&tagged)
	);
	let typed = search(None, vec![select("type", TYPE)]).entries;
	assert!(!typed.is_empty());
	assert_eq!(details(typed[0].clone()).viewer, Viewer::Webtoon);
	let by_status = search(None, vec![select("status", STATUS)]).entries;
	assert!(!by_status.is_empty());
	assert_eq!(details(by_status[0].clone()).status, MangaStatus::Completed);
	assert_eq!(keys(&search(None, vec![select("type", "")])), keys(&all));
}

#[aidoku_test]
fn details_read_credits_and_facts_beside_their_roles() {
	let manga = details(series(CREDITED));
	assert_eq!(manga.title, "That's Not Love");
	assert!(manga.cover.is_some() && manga.description.is_some());
	assert_eq!(manga.authors.as_deref(), Some(&["Min Wonbaeg".into()][..]));
	assert_eq!(manga.artists.as_deref(), Some(&["Min Wonbaeg".into()][..]));
	assert_eq!(manga.status, MangaStatus::Ongoing);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert!(manga.tags.is_some_and(|tags| !tags.is_empty()));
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
	// Every row carries an exact upload time
	assert!(all.iter().all(|chapter| chapter.date_uploaded.is_some()));
	assert!(all.iter().all(|chapter| chapter.key.starts_with(LOCKED)));
}

#[aidoku_test]
fn chapters_read_with_only_their_keys() {
	let free = chapters(COMIC);
	for chapter in [free.first(), free.last()].into_iter().flatten() {
		let pages = read(COMIC, &chapter.key);
		assert!(!pages.is_empty());
		assert!(
			pages.iter().all(
				|page| matches!(page, PageContent::Url(url, _) if url.starts_with("https://"))
			)
		);
	}
}

#[aidoku_test]
fn novel_chapters_load() {
	let (manga, chapter) = search(None, vec![select("type", "novel")])
		.entries
		.into_iter()
		.find_map(|manga| {
			let chapter = chapters(&manga.key).pop()?;
			Some((manga, chapter))
		})
		.unwrap();
	assert_eq!(details(manga.clone()).viewer, Viewer::Unknown);
	let pages = read(&manga.key, &chapter.key);
	assert!(!pages.is_empty());
	assert!(pages.iter().all(|page| match page {
		PageContent::Url(url, _) => url.starts_with("https://"),
		PageContent::Text(text) => !text.is_empty() && !text.contains("</"),
		_ => false,
	}));
}

fn shape(value: &HomeComponentValue) -> &'static str {
	match value {
		HomeComponentValue::BigScroller { .. } => "big",
		HomeComponentValue::Scroller { .. } => "row",
		HomeComponentValue::MangaChapterList { .. } => "latest",
		_ => "other",
	}
}

fn recent_locks() -> Vec<bool> {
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

#[aidoku_test]
fn review_home_layout() {
	let sections: Vec<(&str, &str)> = TimelessToons::new()
		.params()
		.home_rows
		.iter()
		.map(|(title, _, layout)| {
			let layout = match layout {
				Layout::Row => "row",
				Layout::Big => "big",
				Layout::Ranked(_) => "ranked",
				Layout::Chapters => "latest",
			};
			(*title, layout)
		})
		.collect();
	assert_eq!(sections, HOME);
}

#[aidoku_test]
fn home_follows_the_order_asked_for() {
	defaults_set("showLocked", DefaultValue::Bool(false));
	let home = source().get_home().unwrap();
	let sections: Vec<(&str, &str)> = home
		.components
		.iter()
		.map(|component| (component.title.as_deref().unwrap(), shape(&component.value)))
		.collect();
	assert_eq!(sections, HOME);
	for component in home.components {
		let title = component.title.unwrap();
		match component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert!(entries.len() > 1, "{title}");
				for manga in &entries {
					assert!(
						manga.cover.is_some() && manga.description.is_some(),
						"{title}"
					);
					// Some cards list no genres at all
					let tags = manga.tags.as_deref().unwrap_or_default();
					assert!(
						tags.iter()
							.all(|tag| tag.chars().next().is_some_and(|c| !c.is_lowercase())),
						"{tags:?}"
					);
				}
				assert!(
					entries.iter().filter(|manga| manga.tags.is_some()).count() * 2 > entries.len(),
					"{title}"
				);
				if title == "Featured Series" {
					assert!(entries.iter().all(|manga| {
						manga
							.tags
							.as_ref()
							.is_some_and(|tags| TYPES.contains(&tags[0].as_str()))
					}));
				} else {
					assert!(entries.iter().any(|manga| manga.authors.is_some()));
				}
			}
			HomeComponentValue::Scroller { entries, .. } => assert!(!entries.is_empty(), "{title}"),
			HomeComponentValue::MangaChapterList { entries, .. } => {
				assert!(!entries.is_empty(), "{title}");
				// The runner cannot parse the ISO `datetime`, so dates are checked in the app
				assert!(entries.iter().all(|entry| {
					entry.chapter.url.is_none() && entry.chapter.key.starts_with(&entry.manga.key)
				}));
			}
			_ => panic!("{title}"),
		}
	}
}

#[aidoku_test]
fn home_recent_chapters_follow_the_setting() {
	defaults_set("showLocked", DefaultValue::Bool(true));
	let all = recent_locks();
	defaults_set("showLocked", DefaultValue::Bool(false));
	let free = recent_locks();
	// Most recent rows are coin chapters on this site
	assert!(all.iter().any(|locked| *locked), "{all:?}");
	assert!(free.iter().all(|locked| !locked), "{free:?}");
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
			.handle_deep_link(format!("{BASE_URL}{}", chapter.key))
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
			.get_manga_update(series("/zzqxwv-no-such-series"), true, true)
			.is_err()
	);
}
