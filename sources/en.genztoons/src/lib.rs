#![no_std]
use aidoku::{Source, prelude::*};
use keyoapp::{ImplV2, KeyoappV2, Params};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://genztoons.net";

struct GenzToon;

impl ImplV2 for GenzToon {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			hidden_rows: &["Discounted Series"],
			..Default::default()
		}
	}
}

register_source!(KeyoappV2<GenzToon>, Home, DeepLinkHandler);
