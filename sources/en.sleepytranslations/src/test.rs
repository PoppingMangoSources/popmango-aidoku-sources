use crate::{BASE_URL, SleepyTranslations};
use aidoku::{DeepLinkHandler, DeepLinkResult, Source, alloc::format};
use aidoku_test::aidoku_test;
use madara::Madara;

const NOVEL: &str = "/series/retired-villainess-transmigrates-into-a-cannon-fodder/";

#[aidoku_test]
fn review_links() {
	let link = |path: &str| {
		Madara::<SleepyTranslations>::new()
			.handle_deep_link(format!("{BASE_URL}{NOVEL}{path}"))
			.unwrap()
	};
	assert!(matches!(link(""), Some(DeepLinkResult::Manga { key }) if key == NOVEL));
	assert!(matches!(
		link("chapter-949/"),
		Some(DeepLinkResult::Chapter { manga_key, .. }) if manga_key == NOVEL
	));
}
