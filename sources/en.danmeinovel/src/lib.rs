#![no_std]
use aidoku::{
	Chapter, HomeComponentValue, HomeLayout, Result, Source,
	imports::{html::Element, net::Request},
	prelude::*,
};
use madara::{Impl, LoadMoreStrategy, Madara, Params, helpers, home};

mod names;
#[cfg(test)]
mod test;

use names::{chapter_name, title_case};

const BASE_URL: &str = "https://danmeinovel.com";

struct DanmeiNovel;

impl Impl for DanmeiNovel {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			use_new_chapter_endpoint: true,
			use_load_more_request: LoadMoreStrategy::Never,
			..Default::default()
		}
	}

	fn parse_chapter_element(&self, params: &Params, element: Element) -> Option<Chapter> {
		let link = element.select_first(&params.chapter_url_selector)?;
		let url = link.attr("abs:href")?;
		let mut chapter = Chapter {
			key: url.strip_prefix(BASE_URL)?.into(),
			date_uploaded: element
				.select_first(&params.chapter_date_selector)
				.and_then(|date| helpers::element_date(params, &date)),
			url: Some(url),
			..Default::default()
		};
		chapter_name(&mut chapter, &link.text()?);
		Some(chapter)
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let html = helpers::get_html(Request::get(BASE_URL)?)?;
		let mut layout = home::parse(params, &html);
		if layout.components.is_empty() {
			bail!("The home page had no sections");
		}
		for component in &mut layout.components {
			component.title = component.title.as_deref().map(title_case);
			if let HomeComponentValue::MangaChapterList {
				entries, listing, ..
			} = &mut component.value
			{
				if let Some(listing) = listing {
					listing.name = title_case(&listing.name);
				}
				for entry in entries {
					if let Some(text) = entry.chapter.title.take() {
						chapter_name(&mut entry.chapter, &text);
					}
				}
			}
		}
		Ok(layout)
	}
}

register_source!(
	Madara<DanmeiNovel>,
	ListingProvider,
	Home,
	DeepLinkHandler,
	ImageRequestProvider
);
