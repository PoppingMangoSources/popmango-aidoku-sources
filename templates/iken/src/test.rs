#![expect(clippy::unwrap_used)]

use crate::{
	DeepLinkHandler, IkenV2, ImplV2, Params, Source,
	v2::{
		V2Manga, V2MangaDetails, clean_chapter_title, cover_url, is_expired_signature, manga_slug,
		upload_url,
	},
};
use aidoku::{
	ContentRating, DeepLinkResult, ImageRequestProvider, Link, MangaStatus, Viewer,
	alloc::{Vec, vec},
};
use aidoku_test::aidoku_test;

struct TestV2;

impl ImplV2 for TestV2 {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: "https://example.org".into(),
			..Default::default()
		}
	}
}

#[aidoku_test]
fn review_v2_cover_and_upload_urls_unwrap_proxy_and_encode_spaces() {
	assert_eq!(
		upload_url("https://example.org", "chapters/page 01.webp").as_deref(),
		Some("https://example.org/uploads/chapters/page%2001.webp")
	);
	assert_eq!(
		upload_url("https://example.org", "/uploads/01.webp").as_deref(),
		Some("https://example.org/uploads/01.webp")
	);
	assert_eq!(
		cover_url(
			"https://example.org",
			"https://images.weserv.nl/?url=ssl%3Acdn.example.org%2Fcovers%2Fhero.webp&w=400"
		)
		.as_deref(),
		Some("https://cdn.example.org/covers/hero.webp")
	);
	assert_eq!(
		cover_url(
			"https://example.org",
			"https://images.weserv.nl/?url=https%3A%2F%2Fcdn.example.org%2Fcovers%2Ftwo.webp"
		)
		.as_deref(),
		Some("https://cdn.example.org/covers/two.webp")
	);
	assert_eq!(cover_url("https://example.org", "   "), None);
}

#[aidoku_test]
fn review_v2_slug_normalization_and_series_deep_links() {
	assert_eq!(manga_slug("iron-blade").as_deref(), Some("iron-blade"));
	assert_eq!(
		manga_slug("/manga/iron-blade/").as_deref(),
		Some("iron-blade")
	);
	assert_eq!(
		manga_slug("/series/iron-blade?ref=home#42").as_deref(),
		Some("iron-blade")
	);
	assert_eq!(manga_slug("/manga/iron-blade/chapter-1"), None);

	let source = IkenV2::<TestV2>::new();
	assert_eq!(
		source
			.handle_deep_link("https://example.org/manga/iron-blade".into())
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "iron-blade".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://example.org/series/iron-blade?utm=share".into())
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "iron-blade".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://example.org/series".into())
			.unwrap(),
		None
	);
	assert_eq!(
		source
			.handle_deep_link("https://other.invalid/manga/iron-blade".into())
			.unwrap(),
		None
	);
}

#[aidoku_test]
fn review_v2_chapter_titles_and_signed_page_expiry() {
	assert_eq!(clean_chapter_title("Chapter 12", 12.0), None);
	assert_eq!(clean_chapter_title("🔒 Chapter 12.5", 12.5), None);
	assert_eq!(clean_chapter_title("Chapter 46 46", 46.0), None);
	assert_eq!(
		clean_chapter_title("100 Years Later", 100.0).as_deref(),
		Some("100 Years Later")
	);
	assert_eq!(
		clean_chapter_title("The Awakening", 1.0).as_deref(),
		Some("The Awakening")
	);

	let now = 1_800_000_000;
	assert!(!is_expired_signature(
		"https://example.org/uploads/01.webp",
		now
	));
	assert!(!is_expired_signature(
		"https://example.org/uploads/01.webp?exp=1800001800&sig=ok#99",
		now
	));
	assert!(is_expired_signature(
		"https://example.org/uploads/01.webp?exp=1800000005&sig=stale#99",
		now
	));

	let source = IkenV2::<TestV2>::new();
	let req = source
		.get_image_request(
			"https://example.org/uploads/01.webp?exp=4102444800&sig=valid#99".into(),
			None,
		)
		.unwrap();
	assert_eq!(
		req.url().unwrap().as_str(),
		"https://example.org/uploads/01.webp?exp=4102444800&sig=valid"
	);
}

#[aidoku_test]
fn review_v2_models_keep_cards_compact_and_parse_details_and_chapters() {
	let raw_list = r#"[
		{
			"title": "Iron Blade",
			"slug": "iron-blade",
			"cover": "covers/iron.webp",
			"status": "Ongoing",
			"type": "manhwa",
			"genres": ["fantasy", "Action", "mature"]
		},
		{
			"title": "   ",
			"slug": "blank-title"
		}
	]"#;
	let parsed: Vec<V2Manga> = serde_json::from_str(raw_list).unwrap();
	let cards: Vec<_> = parsed
		.into_iter()
		.filter_map(|item| item.into_basic_manga("https://example.org").ok())
		.collect();
	assert_eq!(cards.len(), 1);
	assert_eq!(cards[0].key, "iron-blade");
	assert_eq!(cards[0].title, "Iron Blade");
	assert_eq!(
		cards[0].cover.as_deref(),
		Some("https://example.org/uploads/covers/iron.webp")
	);
	assert_eq!(cards[0].status, MangaStatus::Ongoing);
	assert_eq!(cards[0].content_rating, ContentRating::Suggestive);
	assert!(cards[0].tags.is_none());
	assert!(cards[0].description.is_none());
	assert!(cards[0].authors.is_none());
	let link = Link::from(cards[0].clone());
	assert!(link.subtitle.is_none());

	let raw_details = r#"{
		"title": "Iron Blade",
		"slug": "iron-blade",
		"cover": "https://images.weserv.nl/?url=ssl%3Acdn.example.org%2Firon.webp",
		"description": "<p>First <strong>bold</strong> &amp; <em>sharp</em> line.</p><p>Second paragraph.</p>",
		"author": "Studio One, Writer Two & Studio One",
		"artist": "Artist A",
		"status": "completed",
		"type": "manhwa",
		"genres": ["fantasy", "Action", "ACTION"],
		"chapters": [
			{
				"id": 101,
				"chapter_number": 1,
				"is_locked": false,
				"released_at": "2026-11-01T12:00:00Z"
			},
			{
				"id": 102,
				"chapter_number": "1.5",
				"title": "100 Years Later",
				"is_locked": true,
				"created_at": "2026-11-02T15:30:00.500"
			}
		]
	}"#;
	let details: V2MangaDetails = serde_json::from_str(raw_details).unwrap();
	let full = details.to_details("https://example.org").unwrap();
	assert_eq!(full.key, "iron-blade");
	assert_eq!(
		full.cover.as_deref(),
		Some("https://cdn.example.org/iron.webp")
	);
	assert_eq!(
		full.authors,
		Some(vec!["Studio One".into(), "Writer Two".into()])
	);
	assert_eq!(full.artists, Some(vec!["Artist A".into()]));
	assert_eq!(
		full.description.as_deref(),
		Some("First **bold** \\& *sharp* line.\n\nSecond paragraph.")
	);
	assert_eq!(
		full.tags,
		Some(vec!["Action".into(), "Fantasy".into(), "Manhwa".into()])
	);
	assert_eq!(full.status, MangaStatus::Completed);
	assert_eq!(full.viewer, Viewer::Webtoon);
	assert_eq!(
		full.url.as_deref(),
		Some("https://example.org/manga/iron-blade")
	);

	let basic_from_details = details
		.chapters
		.into_iter()
		.rev()
		.filter(|chapter| !chapter.is_locked)
		.map(|chapter| chapter.into_chapter("https://example.org", "iron-blade"))
		.collect::<aidoku::Result<Vec<_>>>()
		.unwrap();
	assert_eq!(basic_from_details.len(), 1);
	assert_eq!(basic_from_details[0].key, "101");
	assert_eq!(basic_from_details[0].chapter_number, Some(1.0));
	assert_eq!(basic_from_details[0].title, None);
	assert_eq!(
		basic_from_details[0].url.as_deref(),
		Some("https://example.org/manga/iron-blade/chapter-1")
	);
	assert!(basic_from_details[0].date_uploaded.is_some());
}
