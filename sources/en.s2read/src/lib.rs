#![no_std]
use aidoku::{Source, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://s2read.com";

struct S2Read;

impl Impl for S2Read {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			ranked_charts: true,
			use_load_more_request: LoadMoreStrategy::Never,
			..Default::default()
		}
	}
}

register_source!(
	Madara<S2Read>,
	ListingProvider,
	Home,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
