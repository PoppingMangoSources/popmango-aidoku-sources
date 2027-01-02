#![no_std]
use aidoku::{Source, prelude::*};
use lightnovel::{Impl, LightNovel, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://panda-translations.com";

struct PandaTranslations;

impl Impl for PandaTranslations {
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
	LightNovel<PandaTranslations>,
	ListingProvider,
	Home,
	DeepLinkHandler
);
