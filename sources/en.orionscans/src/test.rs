use super::*;
use serde_json as json;
type Target = Iken<OrionScans>;
const GENRE_EXCLUSION_SUPPORTED: bool = false;
const SORT_COUNT: usize = 5;
const SERIES_SLUG: &str = "koutas-otherworld-food";
const LATEST_TITLE: &str = "Latest Releases";
const FILTERS_JSON: &str = include_str!("../res/filters.json");
include!("../../../templates/iken/src/source_test.rs");
