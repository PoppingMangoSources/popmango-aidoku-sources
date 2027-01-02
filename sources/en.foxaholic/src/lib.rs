#![no_std]
use aidoku::{HomeLayout, Result, Source, imports::net::Request, prelude::*};
use madara::{Impl, LoadMoreStrategy, Madara, Params, helpers};

mod home;
#[cfg(test)]
mod test;

const BASE_URL: &str = "https://www.foxaholic.com";

struct Foxaholic;

impl Impl for Foxaholic {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "novel".into(),
			use_new_chapter_endpoint: true,
			use_load_more_request: LoadMoreStrategy::Never,
			details_status_selector: "div.summary-heading:contains(Novel) + div".into(),
			// The site files its translators here
			details_artist_selector: "".into(),
			..Default::default()
		}
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let components = home::sections(params, &helpers::get_html(Request::get(BASE_URL)?)?);
		if components.is_empty() {
			bail!("The home page had no sections");
		}
		Ok(HomeLayout { components })
	}
}

register_source!(
	Madara<Foxaholic>,
	ListingProvider,
	Home,
	DeepLinkHandler,
	ImageRequestProvider
);
