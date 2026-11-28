#![no_std]
use aidoku::{Source, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://s2read.com";

struct S2Manga;

impl Impl for S2Manga {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			use_load_more_request: LoadMoreStrategy::Never,
			..Default::default()
		}
	}
}

register_source!(
	Madara<S2Manga>,
	ListingProvider,
	Home,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
