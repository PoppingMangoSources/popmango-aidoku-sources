#![no_std]
use aidoku::{Source, prelude::*};
use lightnovel::{Impl, LightNovel, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://lazygirltranslations.com";

struct LazyGirlTranslations;

impl Impl for LazyGirlTranslations {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL,
			latest_from_list: true,
			..Default::default()
		}
	}
}

register_source!(
	LightNovel<LazyGirlTranslations>,
	ListingProvider,
	Home,
	DeepLinkHandler
);
