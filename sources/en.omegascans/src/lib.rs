#![no_std]
use aidoku::{ContentRating, Source, prelude::*};
use heancms::{Feed, HeanCms, Impl, Layout, Params};

#[cfg(test)]
mod test;

struct OmegaScans;

impl Impl for OmegaScans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: "https://omegascans.org",
			api_url: "https://api.omegascans.org",
			sorts: &[
				("latest", "desc"),
				("created_at", "desc"),
				("total_views", "desc"),
				("rating", "desc"),
				("title", "desc"),
			],
			// The site leaves its partners' series out of these rows
			home_rows: &[
				(None, Layout::Banners, Feed::Api("/banners", None)),
				(
					Some("New Series"),
					Layout::Scroller(None),
					Feed::Api(
						"/query?perPage=20&orderBy=created_at&order=desc&partner=false",
						Some("/data"),
					),
				),
				(
					Some("Latest Comic Updates"),
					Layout::Updates("Comic"),
					Feed::Api(
						"/query?series_type=Comic&perPage=20&orderBy=latest&order=desc&partner=false",
						Some("/data"),
					),
				),
				(
					Some("Trending This Week"),
					Layout::Scroller(None),
					Feed::Api("/trending?type=weekly", None),
				),
				(
					Some("Latest Novel Updates"),
					Layout::Updates("Novel"),
					Feed::Api(
						"/query?series_type=Novel&perPage=20&orderBy=latest&order=desc",
						Some("/data"),
					),
				),
			],
			resize_covers: true,
			content_rating: Some(ContentRating::NSFW),
			..Default::default()
		}
	}
}

register_source!(HeanCms<OmegaScans>, Home, ListingProvider, DeepLinkHandler);
