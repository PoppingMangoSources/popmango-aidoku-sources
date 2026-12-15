#![no_std]
use aidoku::{Source, Viewer, prelude::*};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://3asq.online";

struct Manga3asq;

impl Impl for Manga3asq {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			use_new_chapter_endpoint: true,
			default_viewer: Viewer::RightToLeft,
			details_status_selector: ".summary-heading:contains(الحالة) + div".into(),
			details_type_selector: ".summary-heading:contains(النوع) + div".into(),
			chapter_date_selector: ".chapter-release-date .timediff".into(),
			datetime_format: "d MMM\u{060c} yyy".into(),
			datetime_locale: "ar".into(),
			..Default::default()
		}
	}
}

register_source!(
	Madara<Manga3asq>,
	ListingProvider,
	Home,
	DeepLinkHandler,
	MigrationHandler,
	ImageRequestProvider
);

#[cfg(test)]
mod test;
