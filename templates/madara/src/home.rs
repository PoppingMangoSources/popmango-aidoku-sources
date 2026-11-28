use crate::{
	Params,
	helpers::{self, ElementImageAttr},
};
use aidoku::{
	Chapter, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, Manga, MangaWithChapter,
	alloc::{String, Vec},
	helpers::string::StripPrefixOrSelf,
	imports::html::{Document, Element},
};

// The page's own order: popular sliders, the latest column, then the sidebar charts.
pub fn parse(params: &Params, html: &Document) -> HomeLayout {
	let mut components = Vec::new();
	let mut latest: Option<(Option<String>, Vec<MangaWithChapter>)> = None;
	let mut latest_at = 0;
	for block in html
		.select(".widget-manga-popular-slider, .page-listing-item, .widget-manga-recent")
		.into_iter()
		.flatten()
	{
		if block.has_class("page-listing-item") {
			let (_, entries) = latest.get_or_insert_with(|| {
				latest_at = components.len();
				(
					html.select_first(".main-col .c-blog__heading h1, .main-col .entry-title h1")
						.and_then(|el| el.text()),
					Vec::new(),
				)
			});
			entries.extend(
				block
					.select(".page-item-detail")
					.into_iter()
					.flatten()
					.filter_map(|item| {
						chapter_entry(
							params,
							&item,
							".post-title a",
							".item-thumb img",
							".post-on",
						)
					}),
			);
			continue;
		}
		let title = block
			.select_first(".widget-heading .heading, .c-blog__heading h4, .widget-heading")
			.and_then(|el| el.text());
		// Sliders show one series at a time, as a hero carousel.
		let value = if block.has_class("widget-manga-popular-slider") {
			let entries: Vec<Manga> = block
				.select(".slider__item")
				.into_iter()
				.flatten()
				.filter_map(|item| card(params, &item, ".post-title a", ".slider__thumb img"))
				.collect();
			(!entries.is_empty()).then_some(HomeComponentValue::BigScroller {
				entries,
				auto_scroll_interval: Some(6.0),
			})
		} else {
			chart(params, &block)
		};
		if let Some(value) = value {
			components.push(HomeComponent {
				title,
				subtitle: None,
				value,
			});
		}
	}
	if let Some((title, entries)) = latest.filter(|(_, entries)| !entries.is_empty()) {
		let title = title.unwrap_or_else(|| "Latest Updates".into());
		components.insert(
			latest_at,
			HomeComponent {
				title: Some(title.clone()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries,
					listing: Some(Listing {
						id: "latest".into(),
						name: title,
						..Default::default()
					}),
				},
			},
		);
	}
	HomeLayout { components }
}

pub fn card(params: &Params, item: &Element, link: &str, cover: &str) -> Option<Manga> {
	let link = item.select_first(link)?;
	let title = link.text().filter(|title| !title.is_empty())?;
	let is_novel = helpers::has_novel_badge(item);
	Some(Manga {
		key: link
			.attr("abs:href")?
			.strip_prefix_or_self(&params.base_url)
			.into(),
		title: helpers::novel_label(title, is_novel),
		cover: item
			.select_first(cover)
			.and_then(|img| img.img_attr(params.use_style_images)),
		..Default::default()
	})
}

// A chart lists each series' newest chapters when the site shows them, otherwise only series.
fn chart(params: &Params, block: &Element) -> Option<HomeComponentValue> {
	let items: Vec<Element> = block.select(".popular-item-wrap")?.collect();
	let with_chapters: Vec<MangaWithChapter> = items
		.iter()
		.filter_map(|item| {
			chapter_entry(
				params,
				item,
				".widget-title a",
				".popular-img img",
				".post-on",
			)
		})
		.collect();
	if !with_chapters.is_empty() {
		return Some(HomeComponentValue::MangaChapterList {
			page_size: Some(5),
			entries: with_chapters,
			listing: None,
		});
	}
	let entries: Vec<Link> = items
		.iter()
		.filter_map(|item| card(params, item, ".widget-title a", ".popular-img img"))
		.map(Into::into)
		.collect();
	(!entries.is_empty()).then_some(HomeComponentValue::MangaList {
		ranking: false,
		page_size: Some(5),
		entries,
		listing: None,
	})
}

pub fn chapter_entry(
	params: &Params,
	item: &Element,
	link: &str,
	cover: &str,
	date: &str,
) -> Option<MangaWithChapter> {
	let manga = card(params, item, link, cover)?;
	let row = item.select_first(".chapter-item")?;
	let link = row.select_first(".chapter a")?;
	let text = link.text()?;
	Some(MangaWithChapter {
		manga,
		chapter: Chapter {
			key: link
				.attr("abs:href")?
				.strip_prefix_or_self(&params.base_url)
				.into(),
			chapter_number: helpers::find_first_f32(&text),
			title: helpers::chapter_title(text),
			date_uploaded: row
				.select_first(date)
				.and_then(|el| helpers::element_date(params, &el)),
			..Default::default()
		},
	})
}
