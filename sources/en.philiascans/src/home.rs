use crate::{
	PhiliaScans,
	helpers::{api_request, flight, page_request, parse},
	models::{Card, CardList},
	rsc::extract,
};
use aidoku::{
	Home, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, Manga, MangaWithChapter,
	Result, alloc::Vec, imports::net::Request, prelude::*,
};

#[derive(Default)]
pub struct Feeds {
	pub hot: Vec<Card>,
	pub free: Vec<Card>,
	pub updated: Vec<Card>,
	pub opened: Vec<Card>,
	pub finished: Vec<Card>,
	pub near: Vec<Card>,
}

pub fn layout(feeds: Feeds) -> HomeLayout {
	let listing = |id: &str, name: &str| {
		Some(Listing {
			id: id.into(),
			name: name.into(),
			..Default::default()
		})
	};
	let links = |cards: Vec<Card>| -> Vec<Link> {
		cards
			.into_iter()
			.map(|card| Manga::from(card).into())
			.collect()
	};
	let updates = feeds
		.updated
		.into_iter()
		.filter_map(|mut card| {
			Some(MangaWithChapter {
				chapter: card.latest_chapter()?,
				manga: card.into(),
			})
		})
		.collect();
	let components = [
		(
			"Hot This Week",
			HomeComponentValue::Scroller {
				entries: links(feeds.hot),
				listing: listing("views", "Hot This Week"),
			},
		),
		(
			"Most Free",
			HomeComponentValue::Scroller {
				entries: links(feeds.free),
				listing: listing("free", "Most Free"),
			},
		),
		(
			"Just Updated",
			HomeComponentValue::MangaChapterList {
				page_size: Some(4),
				entries: updates,
				listing: listing("recently-updated", "Just Updated"),
			},
		),
		(
			"Opened Today",
			HomeComponentValue::Scroller {
				entries: links(feeds.opened),
				listing: None,
			},
		),
		(
			"Finished and Loved",
			HomeComponentValue::Scroller {
				entries: links(feeds.finished),
				listing: None,
			},
		),
		(
			"Near You",
			HomeComponentValue::MangaList {
				ranking: true,
				page_size: Some(4),
				entries: links(feeds.near),
				listing: None,
			},
		),
	]
	.into_iter()
	.filter(|(_, value)| match value {
		HomeComponentValue::MangaChapterList { entries, .. } => !entries.is_empty(),
		HomeComponentValue::MangaList { entries, .. }
		| HomeComponentValue::Scroller { entries, .. } => !entries.is_empty(),
		_ => true,
	})
	.map(|(title, value)| HomeComponent {
		title: Some(title.into()),
		subtitle: None,
		value,
	})
	.collect();
	HomeLayout { components }
}

pub fn finished(home: &str) -> Vec<Card> {
	home.split_once(r#""id":"completed_series""#)
		.and_then(|(_, section)| extract(section, r#""items":"#))
		.unwrap_or_default()
}

impl Home for PhiliaScans {
	fn get_home(&self) -> Result<HomeLayout> {
		let mut responses = Request::send_all([
			page_request("/all-mangas?m_orderby=views")?,
			page_request("/all-mangas?m_orderby=free")?,
			page_request("/all-mangas?m_orderby=recently-updated")?,
			page_request("/")?,
			api_request("home-feed/near-you")?,
		])
		.into_iter();
		let mut next = || {
			responses
				.next()
				.ok_or(error!("Philia Scans sent no home page"))
				.and_then(|response| Ok(response?))
		};
		let mut failure = None;
		let mut page = |response: Result<_>| {
			response.and_then(flight).unwrap_or_else(|error| {
				failure = Some(error);
				Default::default()
			})
		};
		let mut cards =
			|response| extract::<Vec<Card>>(&page(response), r#""items":"#).unwrap_or_default();
		let hot = cards(next());
		let free = cards(next());
		let updated = cards(next());
		let home = page(next());
		let near = next()
			.and_then(parse::<CardList>)
			.map(|list| list.items)
			.unwrap_or_default();
		let layout = layout(Feeds {
			hot,
			free,
			updated,
			opened: extract(&home, r#""freeToday":"#).unwrap_or_default(),
			finished: finished(&home),
			near,
		});
		match failure {
			Some(error) if layout.components.is_empty() => Err(error),
			_ => Ok(layout),
		}
	}
}
