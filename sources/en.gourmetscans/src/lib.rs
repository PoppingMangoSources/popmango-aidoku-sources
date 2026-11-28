#![no_std]
use aidoku::{Source, Viewer, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://gourmetsupremacy.com";

struct GourmetScans;

impl Impl for GourmetScans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "project".into(),
			use_load_more_request: LoadMoreStrategy::Never,
			default_viewer: Viewer::Webtoon,
			..Default::default()
		}
	}
}

register_source!(
	Madara<GourmetScans>,
	ListingProvider,
	Home,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
