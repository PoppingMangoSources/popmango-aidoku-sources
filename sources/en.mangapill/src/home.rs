use aidoku::{
	Chapter, Home, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, Manga,
	MangaWithChapter, Result,
	alloc::{Vec, format},
	imports::{html::Document, net::Request, std::parse_date},
	prelude::*,
};

use crate::{
	BASE_URL,
	helpers::{attr, parse_card, parse_number, path_key},
};

fn listing(id: &str, name: &str) -> Listing {
	Listing {
		id: id.into(),
		name: name.into(),
		..Default::default()
	}
}

fn cards(document: &Document, selector: &str) -> Vec<Manga> {
	document
		.select(selector)
		.map(|elements| {
			elements
				.filter_map(|element| parse_card(&element))
				.collect()
		})
		.unwrap_or_default()
}

fn new_chapters(document: &Document) -> Vec<MangaWithChapter> {
	document
		.select("h4:contains(New Chapters) + div > div:not([class])")
		.map(|elements| {
			elements
				.filter_map(|element| {
					let manga = parse_card(&element)?;
					let link = element.select_first("a[href^='/chapters/']")?;
					let key = attr(&link, "href")?;
					let label = element
						.select_first("a[href^='/chapters/'] div")
						.and_then(|element| element.text());
					let date_uploaded = element
						.select_first("time-ago")
						.and_then(|element| attr(&element, "datetime"))
						.and_then(|date| parse_date(&date, "%+"));
					Some(MangaWithChapter {
						manga,
						chapter: Chapter {
							key: path_key(&key),
							title: label.clone(),
							chapter_number: label.as_deref().and_then(parse_number),
							date_uploaded,
							..Default::default()
						},
					})
				})
				.collect()
		})
		.unwrap_or_default()
}

impl Home for crate::MangaPill {
	fn get_home(&self) -> Result<HomeLayout> {
		let requests = [
			Request::get(BASE_URL)?,
			Request::get(format!("{BASE_URL}/mangas/new"))?,
		];
		let mut responses = Request::send_all(requests).into_iter();
		let homepage = responses
			.next()
			.and_then(|result| result.ok())
			.and_then(|response| response.get_html().ok());
		let new_page = responses
			.next()
			.and_then(|result| result.ok())
			.and_then(|response| response.get_html().ok());
		parse(homepage.as_ref(), new_page.as_ref())
	}
}

pub(crate) fn parse(
	homepage: Option<&Document>,
	new_page: Option<&Document>,
) -> Result<HomeLayout> {
	let mut components = Vec::new();

	if let Some(document) = homepage {
		let featured: Vec<Link> = cards(document, ".featured-grid > div")
			.into_iter()
			.map(Into::into)
			.collect();
		if !featured.is_empty() {
			components.push(HomeComponent {
				title: Some("Featured Chapters".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries: featured,
					listing: None,
				},
			});
		}

		let latest = new_chapters(document);
		if !latest.is_empty() {
			components.push(HomeComponent {
				title: Some("New Chapters".into()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries: latest,
					listing: Some(listing("chapters", "New Chapters")),
				},
			});
		}
	}

	if let Some(document) = new_page {
		let entries: Vec<Link> = cards(document, ".grid > div:not([class])")
			.into_iter()
			.map(Into::into)
			.collect();
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("Recently Added Mangas".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries,
					listing: Some(listing("new", "Recently Added")),
				},
			});
		}
	}

	if let Some(document) = homepage {
		let entries: Vec<Link> = cards(
			document,
			"div:has(h4:contains(Trending Mangas)) > .grid > div:not([class])",
		)
		.into_iter()
		.map(Into::into)
		.collect();
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("Trending Mangas".into()),
				subtitle: None,
				value: HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(5),
					entries,
					listing: Some(listing("trending", "Trending")),
				},
			});
		}
	}

	if components.is_empty() {
		bail!("The home page had no sections");
	}
	Ok(HomeLayout { components })
}
