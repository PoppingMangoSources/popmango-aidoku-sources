#![no_std]
use aidoku::{Source, prelude::*};
use lightnovel::{Impl, LightNovel, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://noodlebrainsquad.org";

struct NoodleBrainSquad;

impl Impl for NoodleBrainSquad {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL,
			..Default::default()
		}
	}
}

register_source!(
	LightNovel<NoodleBrainSquad>,
	ListingProvider,
	Home,
	DeepLinkHandler
);
