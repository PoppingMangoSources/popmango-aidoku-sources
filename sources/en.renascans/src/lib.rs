#![no_std]
use aidoku::{Source, prelude::*};
use obsidian::{Impl, Obsidian, Params, Row, Slides};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://renascans.net";

struct Renascans;

impl Impl for Renascans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL,
			// The page's style classes carry a build hash, so rows match on the class name's end.
			home_rows: &[
				(
					"",
					Row::Featured(Slides {
						item: "a[class*=_slide][href]",
						title: "h2",
						description: "p",
						genres: "",
						badges: "[class$=_badge], [class$=_status]",
					}),
				),
				(
					"Trending",
					Row::Scroller {
						item: "a[class*=_trendItem]",
						title: "[class$=_t]",
					},
				),
				("Latest Releases", Row::Latest),
				(
					"Most Popular",
					Row::Scroller {
						item: "a.pop-item",
						title: ".cap",
					},
				),
			],
		}
	}
}

register_source!(
	Obsidian<Renascans>,
	Home,
	ListingProvider,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
