use crate::{baka::KINDS, filters::TAG_GROUPS};
use aidoku::{
	alloc::{String, Vec, format},
	imports::defaults::defaults_get,
};

const DEFAULT_RATINGS: [&str; 2] = ["safe", "suggestive"];
const ORIGINS: [&str; 4] = ["ja", "ko", "zh", "en"];

fn stored_list(key: &str, default: &[&str]) -> Vec<String> {
	defaults_get::<Vec<String>>(key)
		.unwrap_or_else(|| default.iter().map(|value| (*value).into()).collect())
}

pub fn content_ratings() -> Vec<String> {
	stored_list("contentRatings", &DEFAULT_RATINGS)
}

pub fn origins() -> Vec<String> {
	stored_list("origins", &ORIGINS)
}

pub fn native_titles() -> bool {
	defaults_get::<String>("titleLanguage").as_deref() == Some("native")
}

pub fn original_covers() -> bool {
	defaults_get::<String>("coverEdition").as_deref() == Some("original")
}

pub fn show_spoiler_tags() -> bool {
	defaults_get::<bool>("showSpoilerTags").unwrap_or_default()
}

pub fn deduplicate_chapters() -> bool {
	defaults_get::<bool>("deduplicateChapters").unwrap_or_default()
}

pub fn popular_period() -> String {
	defaults_get::<String>("popularPeriod").unwrap_or_else(|| "week".into())
}

/// `None` rotates through the day's pick.
pub fn genre_spotlight() -> Option<String> {
	defaults_get::<String>("genreSpotlight").filter(|genre| genre != "rotate")
}

pub fn publisher_spotlight() -> Option<String> {
	defaults_get::<String>("publisherSpotlight").filter(|publisher| publisher != "rotate")
}

pub fn best_of_year() -> String {
	defaults_get::<String>("bestOfYear").unwrap_or_else(|| "this".into())
}

pub fn most_read_period() -> String {
	defaults_get::<String>("mostReadPeriod").unwrap_or_else(|| "all".into())
}

pub fn home_sections() -> Option<Vec<String>> {
	defaults_get::<Vec<String>>("homeSections")
}

pub fn blocked_tags_key(group: &str) -> String {
	format!("blockedTags.{group}")
}

pub fn blocked_tags() -> Vec<String> {
	TAG_GROUPS
		.iter()
		.filter_map(|(group, _)| defaults_get::<Vec<String>>(&blocked_tags_key(group)))
		.flatten()
		.collect()
}

pub fn blocked_detailed_tags_key(kind: u16) -> String {
	format!("blockedDetailedTags.{kind}")
}

pub fn blocked_detailed_tags() -> Vec<String> {
	KINDS
		.iter()
		.filter_map(|kind| defaults_get::<Vec<String>>(&blocked_detailed_tags_key(kind.id)))
		.flatten()
		.collect()
}

pub fn blocked_publishers() -> Vec<String> {
	defaults_get::<Vec<String>>("blockedPublishers").unwrap_or_default()
}

/// Group names aren't case-sensitive.
pub fn blocked_groups() -> Vec<String> {
	defaults_get::<Vec<String>>("blockedGroups")
		.unwrap_or_default()
		.iter()
		.map(|name| name.trim().to_lowercase())
		.filter(|name| !name.is_empty())
		.collect()
}
