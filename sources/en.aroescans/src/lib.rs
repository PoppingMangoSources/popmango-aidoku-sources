#![no_std]
use aidoku::{Source, prelude::*};
use iken::{Iken, Impl, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://aroescans.com";
const API_URL: &str = "https://api.aroescans.com";

struct AroeScans;

impl Impl for AroeScans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			api_url: API_URL.into(),
			..Default::default()
		}
	}
}

register_source!(Iken<AroeScans>, Home, DeepLinkHandler, ImageRequestProvider);
