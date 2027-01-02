use crate::{
	Params, Row, RowStyle,
	helpers::{card, cards, chapter, status},
};
use aidoku::{
	HomeComponent, HomeComponentValue, Listing, Manga, MangaWithChapter,
	alloc::{String, Vec},
	imports::html::{Document, Element},
	prelude::*,
};

fn featured(slide: &Element) -> Option<Manga> {
	// The status, the genres, then `93 ch` where the site counts them.
	let facts: Vec<String> = slide
		.select(".hero-tags span, .spotlight__meta")?
		.filter_map(|facts| facts.text())
		.flat_map(|facts| facts.split(" · ").map(Into::into).collect::<Vec<_>>())
		.collect();
	let (first, rest) = facts.split_first()?;
	Some(Manga {
		description: slide
			.select_first(".hero-description, .spotlight__summary")
			.and_then(|summary| summary.text()),
		status: status(first),
		tags: Some(
			rest.iter()
				.map(|fact| match fact.strip_suffix(" ch") {
					Some(count) => format!("{count} Chapters"),
					None => fact.clone(),
				})
				.collect(),
		),
		..card(slide)?
	})
}

fn with_chapter(item: &Element) -> Option<MangaWithChapter> {
	let link = item.select_first("a[href*='/read/']")?;
	let name = link.select_first("span")?.text()?;
	Some(MangaWithChapter {
		manga: card(item)?,
		chapter: chapter(&link, &name, item.select_first("time"))?,
	})
}

fn row(html: &Document, row: &Row) -> Option<HomeComponent> {
	let items = html
		.select(".section-heading, .section__head, .cherri-section-heading")?
		.find(|header| {
			header
				.select_first("h2")
				.and_then(|heading| heading.text())
				.is_some_and(|heading| heading == row.heading)
		})?
		.parent()?
		.select("article");
	let listing = Some(Listing {
		id: row.listing.into(),
		name: row.title.into(),
		..Default::default()
	});
	let value = match row.style {
		RowStyle::Scroller => {
			let entries = cards(items);
			if entries.is_empty() {
				return None;
			}
			HomeComponentValue::Scroller {
				entries: entries.into_iter().map(Into::into).collect(),
				listing,
			}
		}
		RowStyle::Chapters => {
			let entries: Vec<_> = items?.filter_map(|item| with_chapter(&item)).collect();
			if entries.is_empty() {
				return None;
			}
			HomeComponentValue::MangaChapterList {
				page_size: Some(4),
				entries,
				listing,
			}
		}
	};
	Some(HomeComponent {
		title: Some(row.title.into()),
		value,
		..Default::default()
	})
}

pub fn parse(params: &Params, html: &Document) -> Vec<HomeComponent> {
	let featured = params.featured.and_then(|title| {
		let entries: Vec<_> = html
			.select("section.hero, .spotlight__slide")?
			.filter_map(|slide| featured(&slide))
			.collect();
		(!entries.is_empty()).then(|| HomeComponent {
			title: Some(title.into()),
			value: HomeComponentValue::BigScroller {
				entries,
				auto_scroll_interval: Some(6.0),
			},
			..Default::default()
		})
	});
	featured
		.into_iter()
		.chain(params.rows.iter().filter_map(|item| row(html, item)))
		.collect()
}
