use super::*;
use crate::{
	helpers::cards,
	home::{Feeds, finished},
	models::{Card, ChapterItem, PageData},
	reader::{decrypt, drop_banners, encrypted_size},
};
use aidoku::{ContentRating, MangaStatus, Viewer};
use aidoku::{
	Home, HomeComponentValue, HomeLayout, LinkValue,
	alloc::vec,
	imports::defaults::{DefaultValue, defaults_set},
};
use aidoku_test::aidoku_test;
use base64::{Engine, prelude::BASE64_STANDARD};

fn titles(layout: &HomeLayout) -> Vec<&str> {
	layout
		.components
		.iter()
		.filter_map(|component| component.title.as_deref())
		.collect()
}

fn card(slug: &str) -> Vec<Card> {
	serde_json::from_str(&format!(
		r#"[{{"slug":"{slug}","title":"{slug}","coverImageUrl":"/api/media/a.jpg?token=1","latestChapterNumber":"16.3","latestChapterAt":"2026-12-28T00:29:01.975Z","earlyAccessCount":1}}]"#
	))
	.unwrap()
}

fn pages(urls: &[&str]) -> Vec<PageData> {
	urls.iter()
		.enumerate()
		.map(|(position, url)| PageData {
			position: position as i32,
			url: (*url).into(),
		})
		.collect()
}

fn search(filters: Vec<FilterValue>, page: i32) -> MangaPageResult {
	PhiliaScans::new()
		.get_search_manga_list(None, page, filters)
		.unwrap()
}

fn multi(id: &str, included: &[&str], excluded: &[&str]) -> FilterValue {
	let list = |values: &[&str]| values.iter().map(|value| (*value).into()).collect();
	FilterValue::MultiSelect {
		id: id.into(),
		included: list(included),
		excluded: list(excluded),
	}
}

#[aidoku_test]
fn review_home_keeps_the_requested_order() {
	let layout = home::layout(Feeds {
		hot: card("hot"),
		free: card("free"),
		updated: card("updated"),
		opened: card("opened"),
		finished: card("finished"),
		near: card("near"),
	});
	assert_eq!(
		titles(&layout),
		[
			"Hot This Week",
			"Most Free",
			"Just Updated",
			"Opened Today",
			"Finished and Loved",
			"Near You"
		]
	);
	let HomeComponentValue::MangaChapterList { entries, .. } = &layout.components[2].value else {
		panic!("Just Updated is not a chapter list");
	};
	assert_eq!(entries[0].chapter.key, "chapter-16-3");
	assert_eq!(entries[0].chapter.chapter_number, Some(16.3));
	assert!(entries[0].chapter.locked);
	let HomeComponentValue::MangaList {
		ranking,
		page_size,
		entries,
		..
	} = &layout.components[5].value
	else {
		panic!("Near You is not a list");
	};
	assert!(*ranking);
	assert_eq!(*page_size, Some(4));
	let Some(LinkValue::Manga(manga)) = &entries[0].value else {
		panic!("not a series link");
	};
	assert_eq!(manga.key, "near");
	assert_eq!(
		manga.cover.as_deref(),
		Some("https://philiascans.org/api/media/a.jpg?token=1")
	);
}

#[aidoku_test]
fn review_home_rows_come_from_their_own_sections() {
	let home = r#"{"items":[1]},"freeToday":[{"slug":"a","title":"A","cover_url":null}],{"items":[{"slug":"x","title":"X"}]},{"id":"completed_series","data":{"items":[{"slug":"b","title":"B"}]}}"#;
	let mut opened = cards(home, r#""freeToday":"#).unwrap();
	assert_eq!(Manga::from(opened.remove(0)).key, "a");
	assert_eq!(Manga::from(finished(home).unwrap().remove(0)).key, "b");
}

#[aidoku_test]
fn review_a_changed_page_is_an_error() {
	assert!(cards("{}", r#""freeToday":"#).is_err());
	assert!(finished("{}").is_err());
	assert!(finished(r#"{"id":"completed_series"}"#).is_err());
	// A row the site has nothing for is empty, not broken
	assert!(
		cards(r#"{"freeToday":[]}"#, r#""freeToday":"#)
			.unwrap()
			.is_empty()
	);
}

#[aidoku_test]
fn review_only_chapters_to_buy_are_locked() {
	let locked = |price: i32, purchased: bool| {
		serde_json::from_str::<ChapterItem>(&format!(
			r#"{{"slug":"chapter-1","number":"1","effectiveCoinPrice":{price},"purchased":{purchased}}}"#
		))
		.unwrap()
		.locked()
	};
	assert!(locked(5, false));
	assert!(!locked(5, true));
	assert!(!locked(0, false));
}

#[aidoku_test]
fn review_only_banner_pages_are_dropped() {
	const E: &str = "story_s.webp";
	const PLAIN: &str = "plain.webp";
	const PROMO: &str = "/api/media/promo/1/c.webp";
	let kept = |urls: &[&str], sizes: &[(i32, (u32, u32))]| {
		let mut list = pages(urls);
		drop_banners(&mut list, &sizes.iter().copied().collect());
		list.iter().map(|page| page.position).collect::<Vec<_>>()
	};
	// One or two plain banners around encrypted story pages
	assert_eq!(kept(&[PLAIN, E, E, E, PLAIN], &[]), [1, 2, 3]);
	assert_eq!(kept(&[PLAIN, PLAIN, E, E, PLAIN, PLAIN], &[]), [2, 3]);
	assert_eq!(kept(&[E, PLAIN, E, E, PLAIN, E], &[]), [0, 2, 3, 5]);
	// Story pages the site didn't encrypt stay, at an end and in the middle
	assert_eq!(kept(&[PLAIN; 5], &[]), [0, 1, 2, 3, 4]);
	assert_eq!(kept(&[E, E, E, PLAIN, PLAIN, PLAIN], &[]).len(), 6);
	assert_eq!(kept(&[E, E, PLAIN, E, E], &[]).len(), 5);
	assert_eq!(kept(&[PLAIN, PLAIN, PLAIN, PROMO], &[]), [0, 1, 2]);
	assert_eq!(kept(&[E], &[]), [0]);
	// Encrypted banners go by size, at any scale the site uses
	let sizes = [
		(0, (5040, 2160)),
		(1, (1440, 2048)),
		(4, (619, 347)),
		(5, (526, 833)),
	];
	assert_eq!(kept(&[E; 6], &sizes), [1, 2, 3]);
	let sizes = [
		(0, (1600, 1728)),
		(1, (800, 1266)),
		(4, (800, 1000)),
		(5, (1350, 1920)),
	];
	assert_eq!(kept(&[E; 6], &sizes), [2, 3, 4, 5]);
	assert_eq!(
		encrypted_size(&[0xff, 0x04, 0x04, 0x28, 0x06, 0x94]),
		Some((1064, 1684))
	);
	assert_eq!(encrypted_size(b"RIFF0000"), None);
}

#[aidoku_test]
fn review_banner_pages_stay_until_the_setting_is_on() {
	assert!(!settings::hide_watermark());
	defaults_set("hideWatermark", DefaultValue::Bool(true));
	assert!(settings::hide_watermark());
	defaults_set("hideWatermark", DefaultValue::Null);
}

// Encrypted by openssl with an invented key
#[aidoku_test]
fn review_pages_decrypt_and_plain_ones_pass_through() {
	let data = BASE64_STANDARD
		.decode("/wQC0AQA9ZVtiIjNvIY2tH5j5Swc2U+2Tj2rxZdvAAX6ePtH6bGHQOfIg5adz9RDUpHJfq5dtBKKVo8HHKBCQx86Iw8RY8/ze4mrNoB7ezRbUWxVHQbteBvtPwFi0fwzj0V6IUWSqPHEuti9nYc0XIrqTk7+kCOpOpu0n3JlkARqnyaSp/undjGomxKkscIUKOqkf42OwSuH8V6OV6kbA1ucPzzbfcahb1DZzGfF4/BbagbQI3DIdXGnEeSFnNbrzg06nK2iXecDXcuDP3p+jXJ5iIoVxH7WOJmiEa2YpojxYQfUK6MWjhA3qSh4QL0gTw31EreKl+ER0+bS9KQwE/vc/QItGpDh1pFujpKkzn3F4Sn2htIvT+gxCMGVN6wCALt7Jv3yYmbeu55Od076ITW5")
		.unwrap();
	let expected: Vec<u8> = (0..300u32).map(|i| (i * 7 + 3) as u8).collect();
	let key = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
	assert_eq!(decrypt(&data, key, "12"), Some(expected));
	assert_ne!(decrypt(&data, key, "11"), decrypt(&data, key, "12"));
	assert_eq!(decrypt(b"RIFF0000WEBP", key, "12"), None);
	assert_eq!(decrypt(&[], key, "12"), None);
}

#[aidoku_test]
fn review_listings_send_the_sort_menu_values() {
	let source: serde_json::Value =
		serde_json::from_str(include_str!("../res/source.json")).unwrap();
	for listing in source["listings"].as_array().unwrap() {
		assert!(
			SORTS.contains(&listing["id"].as_str().unwrap()),
			"{listing}"
		);
	}
}

#[aidoku_test]
fn filters_and_sorts_reach_the_site() {
	let first = search(vec![], 1);
	assert!(first.has_next_page);
	assert_ne!(first.entries[0].key, search(vec![], 2).entries[0].key);
	let count = |filters: Vec<FilterValue>| {
		let mut page = 1;
		let mut count = 0;
		loop {
			let result = search(filters.clone(), page);
			count += result.entries.len();
			if !result.has_next_page {
				return count;
			}
			page += 1;
		}
	};
	let any = multi("filter_genre", &["horror", "war"], &[]);
	let every = FilterValue::Check {
		id: "filter_genre_match_all".into(),
		value: 1,
	};
	let each = count(vec![multi("filter_genre", &["horror"], &[])])
		+ count(vec![multi("filter_genre", &["war"], &[])]);
	let both = count(vec![any.clone(), every]);
	assert_eq!(count(vec![any]) + both, each);
	assert_eq!(count(vec![multi("filter_type", &["manhwa"], &[])]), 0);
	assert!((1..24).contains(&count(vec![multi("filter_type", &["manhua"], &[])])));
	assert!((1..24).contains(&count(vec![multi("filter_rating", &["erotica"], &[])])));
	assert_eq!(count(vec![multi("filter_rating", &["mature"], &[])]), 0);
	let year = |from, to| FilterValue::Range {
		id: "chapters".into(),
		from,
		to,
	};
	assert!((1..24).contains(&count(vec![year(Some(100.0), None)])));
	for index in 1..SORTS.len() as i32 {
		let sort = FilterValue::Sort {
			id: "sort".into(),
			index,
			ascending: false,
		};
		assert_ne!(search(vec![sort], 1).entries[0].key, first.entries[0].key);
	}
}

#[aidoku_test]
fn live_home_has_every_section() {
	assert_eq!(PhiliaScans::new().get_home().unwrap().components.len(), 6);
}

#[aidoku_test]
fn details_chapters_and_links() {
	let source = PhiliaScans::new();
	let key = "limitless-ascension-strength-amid-adversity";
	let open = |hide, details| {
		defaults_set("hideLocked", DefaultValue::Bool(hide));
		let manga = Manga {
			key: key.into(),
			..Default::default()
		};
		source.get_manga_update(manga, details, true).unwrap()
	};
	let manga = open(false, true);
	assert_eq!(manga.status, MangaStatus::Cancelled);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	assert_eq!(manga.content_rating, ContentRating::Safe);
	assert_eq!(manga.authors.unwrap().len(), 1);
	assert!(manga.chapters.unwrap().len() > 100);

	let locked = search(vec![], 1).entries.remove(0);
	defaults_set("hideLocked", DefaultValue::Bool(false));
	let all = source
		.get_manga_update(locked.clone(), false, true)
		.unwrap()
		.chapters
		.unwrap();
	defaults_set("hideLocked", DefaultValue::Bool(true));
	let free = source
		.get_manga_update(locked.clone(), false, true)
		.unwrap()
		.chapters
		.unwrap();
	assert!(free.len() < all.len());
	assert!(free.iter().all(|chapter| !chapter.locked));
	let paid = all.into_iter().find(|chapter| chapter.locked).unwrap();
	let error = source.get_page_list(locked, paid).unwrap_err();
	assert!(format!("{error:?}").contains("locked"));

	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/series/{key}/chapter-1?x=1"))
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: key.into(),
			key: "chapter-1".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link(format!("{BASE_URL}/series/{key}"))
			.unwrap(),
		Some(DeepLinkResult::Manga { key: key.into() })
	);
	let missing = Manga {
		key: "no-such-series".into(),
		..Default::default()
	};
	let error = source.get_manga_update(missing, true, false).unwrap_err();
	assert!(format!("{error:?}").contains("no longer"));
}
