#![no_std]
use aidoku::{Source, prelude::*};
use iken::{IkenV2, ImplV2, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://renascans.net";

struct Renascans;

impl ImplV2 for Renascans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			..Default::default()
		}
	}
}

register_source!(
	IkenV2<Renascans>,
	Home,
	ListingProvider,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
