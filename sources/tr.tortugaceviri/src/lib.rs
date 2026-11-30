#![no_std]
use aidoku::{Source, Viewer, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params};

const BASE_URL: &str = "https://tortugaceviri.com";

struct TortugaCeviri;

impl Impl for TortugaCeviri {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			use_load_more_request: LoadMoreStrategy::Never,
			default_viewer: Viewer::RightToLeft,
			datetime_format: "d MMMM yyyy".into(),
			datetime_locale: "tr_TR".into(),
			details_status_selector: "div.post-content_item:contains(Durumu) div.summary-content"
				.into(),
			details_type_selector: "div.post-content_item:contains(Tür) div.summary-content".into(),
			..Default::default()
		}
	}

	fn get_manga_viewer(&self, str: &str, default: Viewer) -> Viewer {
		let trimmed = str.trim();
		match trimmed.to_ascii_lowercase().as_str() {
			"manga" => Viewer::RightToLeft,
			"manhwa" | "manhua" | "webtoon" => Viewer::Webtoon,
			_ if trimmed == "Çizgi Roman" => Viewer::LeftToRight,
			_ => default,
		}
	}
}

register_source!(
	Madara<TortugaCeviri>,
	Home,
	DeepLinkHandler,
	MigrationHandler,
	ImageRequestProvider
);
