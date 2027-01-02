use crate::{
	BASE_URL,
	helpers::{card, cards, chapter_name, date, document, keys},
};
use aidoku::{
	AidokuError, Chapter, HomeComponent, HomeComponentValue, HomeLayout, Listing, MangaWithChapter,
	Result,
	alloc::{String, Vec},
	imports::{
		html::{Document, Element},
		net::Request,
	},
	prelude::*,
};

// Each row's title, its listing and the page it is read from
const ROWS: [(&str, &str, &str); 3] = [
	("Ongoing Novels", "ongoing", "/collection/ongoing/"),
	("Completed Novels", "completed", "/collection/completed/"),
	("Latest Updates", "latest", "/"),
];

fn update(item: &Element) -> Option<MangaWithChapter> {
	let link = item.select_first(".card__link-list-link")?;
	let mut chapter = Chapter {
		key: keys(&link.attr("abs:href")?)?.1?.into(),
		date_uploaded: item
			.select_first(".card__link-list .date")
			.and_then(|text| date(&text.text()?)),
		..Default::default()
	};
	chapter_name(&mut chapter, link.text()?);
	Some(MangaWithChapter {
		manga: card(item)?,
		chapter,
	})
}

pub fn row(title: &str, id: &str, html: &Document) -> Option<HomeComponent> {
	let listing = Some(Listing {
		id: id.into(),
		name: title.into(),
		..Default::default()
	});
	let value = if id == "latest" {
		let entries: Vec<_> = html
			.select(".latest-updates li.card")?
			.filter_map(|item| update(&item))
			.collect();
		(!entries.is_empty()).then_some(HomeComponentValue::MangaChapterList {
			page_size: Some(5),
			entries,
			listing,
		})
	} else {
		let entries = cards(html.select("li.card._story"));
		(!entries.is_empty()).then(|| HomeComponentValue::Scroller {
			entries: entries.into_iter().map(Into::into).collect(),
			listing,
		})
	}?;
	Some(HomeComponent {
		title: Some(String::from(title)),
		subtitle: None,
		value,
	})
}

pub fn get_home() -> Result<HomeLayout> {
	let requests = ROWS
		.iter()
		.map(|(_, _, path)| Request::get(format!("{BASE_URL}{path}")))
		.collect::<core::result::Result<Vec<_>, _>>()?;
	let mut failure = None;
	let components: Vec<HomeComponent> = ROWS
		.iter()
		.zip(Request::send_all(requests))
		.filter_map(|((title, id, _), response)| {
			response
				.map_err(AidokuError::from)
				.and_then(|response| document(&response))
				.map_err(|error| failure = Some(error))
				.ok()
				.and_then(|html| row(title, id, &html))
		})
		.collect();
	if components.is_empty() {
		return Err(failure.unwrap_or_else(|| error!("The home page has no sections")));
	}
	Ok(HomeLayout { components })
}
