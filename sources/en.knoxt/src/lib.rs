#![no_std]
use aidoku::{Source, prelude::*};
use lightnovel::{Impl, LightNovel, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://knoxt.space";

struct KnoxT;

impl Impl for KnoxT {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL,
			novel_path: "/",
			latest_from_list: true,
		}
	}
}

register_source!(LightNovel<KnoxT>, ListingProvider, Home, DeepLinkHandler);
