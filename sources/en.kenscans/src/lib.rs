#![no_std]
use aidoku::{Source, prelude::*};
use obsidian::{Impl, Obsidian, Params, Row, Slides};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://kencomics.com";

struct KenScans;

impl Impl for KenScans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL,
			home_rows: &[
				(
					"",
					Row::Featured(Slides {
						item: "section.hero3 a.h3slide",
						title: "h2",
						description: "",
						genres: ".h3gen",
						badges: ".chip",
					}),
				),
				(
					"Popular Today",
					Row::Scroller {
						item: "#s-trend article.tile",
						title: "",
					},
				),
				("Latest Releases", Row::Latest),
				(
					"Top Rated",
					Row::Scroller {
						item: "#s-top article.tile",
						title: "",
					},
				),
				(
					"Recently Added",
					Row::Scroller {
						item: "#s-new article.tile",
						title: "",
					},
				),
				("Editor's Choice", Row::Picks(r#""picks":"#)),
				(
					"Completed Series",
					Row::Scroller {
						item: "#s-done article.tile",
						title: "",
					},
				),
			],
		}
	}
}

register_source!(
	Obsidian<KenScans>,
	Home,
	ListingProvider,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
