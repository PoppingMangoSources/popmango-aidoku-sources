use aidoku::{
	Chapter, Home, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, MangaWithChapter,
	Result,
	alloc::{String, Vec, format},
	imports::{html::Document, net::Request, std::parse_date_with_options},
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

fn hot_updates(document: &Document) -> Vec<Link> {
	let mut seen = Vec::<String>::new();
	document
		.select("#hot_update .item")
		.map(|elements| {
			elements
				.filter_map(|element| parse_card(&element))
				.filter(|manga| {
					if seen.iter().any(|key| key == &manga.key) {
						false
					} else {
						seen.push(manga.key.clone());
						true
					}
				})
				.map(Into::into)
				.collect()
		})
		.unwrap_or_default()
}

fn latest_updates(document: &Document) -> Vec<MangaWithChapter> {
	document
		.select("#book_list > .item")
		.map(|elements| {
			elements
				.filter_map(|element| {
					let manga = parse_card(&element)?;
					let link = element.select_first(".chapter a")?;
					let key = attr(&link, "abs:href").or_else(|| attr(&link, "href"))?;
					let title = link.text().filter(|title| !title.is_empty());
					let date_uploaded = element
						.select_first(".update_time")
						.and_then(|element| element.text())
						.and_then(|date| {
							parse_date_with_options(
								date.trim(),
								"MMM-dd-yyyy",
								"en_US_POSIX",
								"current",
							)
						});
					Some(MangaWithChapter {
						manga,
						chapter: Chapter {
							key: path_key(&key),
							title: title.clone(),
							chapter_number: title.as_deref().and_then(parse_number),
							date_uploaded,
							..Default::default()
						},
					})
				})
				.collect()
		})
		.unwrap_or_default()
}

fn new_manga(document: &Document) -> Vec<Link> {
	document
		.select("#book_list > .item")
		.map(|elements| {
			elements
				.filter_map(|element| parse_card(&element))
				.map(Into::into)
				.collect()
		})
		.unwrap_or_default()
}

impl Home for crate::MangaKatana {
	fn get_home(&self) -> Result<HomeLayout> {
		let requests = [
			Request::get(BASE_URL)?,
			Request::get(format!("{BASE_URL}/new-manga"))?,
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
		let entries = hot_updates(document);
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("Hot Updates".into()),
				subtitle: None,
				value: HomeComponentValue::MangaList {
					ranking: true,
					page_size: Some(3),
					entries,
					listing: None,
				},
			});
		}
	}

	if let Some(document) = new_page {
		let entries = new_manga(document);
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("New Manga".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries,
					listing: Some(listing("new", "New Manga")),
				},
			});
		}
	}

	if let Some(document) = homepage {
		let entries = latest_updates(document);
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("Latest Updates".into()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries,
					listing: Some(listing("latest", "Latest Updates")),
				},
			});
		}
	}

	if components.is_empty() {
		bail!("The home page had no sections");
	}
	Ok(HomeLayout { components })
}
