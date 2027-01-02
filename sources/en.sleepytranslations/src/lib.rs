#![no_std]
use aidoku::{Source, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://sleepytranslations.com";

struct SleepyTranslations;

impl Impl for SleepyTranslations {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "series".into(),
			use_new_chapter_endpoint: true,
			use_load_more_request: LoadMoreStrategy::Never,
			// Every series is a novel, which only the details would label
			details_type_selector: "".into(),
			..Default::default()
		}
	}
}

register_source!(
	Madara<SleepyTranslations>,
	ListingProvider,
	Home,
	DeepLinkHandler,
	ImageRequestProvider
);
