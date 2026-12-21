use super::*;
use serde_json as json;
type Target = Iken<AroeScans>;
const GENRE_EXCLUSION_SUPPORTED: bool = false;
const SORT_COUNT: usize = 5;
const SERIES_SLUG: &str = "widow-ellens-happy-life-its-too-late-to-say-you-love-me";
const LATEST_TITLE: &str = "Latest Releases";
const FILTERS_JSON: &str = include_str!("../res/filters.json");
include!("../../../templates/iken/src/source_test.rs");
