use crate::{
	Params,
	helpers::{card, cards, document, release, status, texts},
};
use aidoku::{
	AidokuError, HomeComponent, HomeComponentValue, HomeLayout, Listing, Manga, MangaStatus,
	MangaWithChapter, Result,
	alloc::{String, Vec, vec},
	imports::{
		html::{Document, Element, ElementList},
		net::Request,
	},
	prelude::*,
};

fn featured(params: &Params, slide: &Element) -> Option<Manga> {
	Some(Manga {
		description: texts(slide.select(".excerpt p")).map(|paragraphs| paragraphs.join("\n")),
		tags: texts(slide.select(".slid-gen a")),
		status: slide
			.select_first(".director")
			.and_then(|row| row.text())
			.map_or(MangaStatus::Unknown, |text| status(&text)),
		..card(params, slide)?
	})
}

fn releases(params: &Params, items: Option<ElementList>) -> Vec<MangaWithChapter> {
	items
		.into_iter()
		.flatten()
		.filter_map(|item| release(params, &item))
		.collect()
}

fn scroller(title: String, entries: Vec<Manga>) -> Option<HomeComponent> {
	(!entries.is_empty()).then(|| HomeComponent {
		title: Some(title),
		subtitle: None,
		value: HomeComponentValue::Scroller {
			entries: entries.into_iter().map(Into::into).collect(),
			listing: None,
		},
	})
}

fn latest(entries: Vec<MangaWithChapter>) -> Option<HomeComponent> {
	(!entries.is_empty()).then(|| HomeComponent {
		title: Some("Latest Release".into()),
		subtitle: None,
		value: HomeComponentValue::MangaChapterList {
			page_size: Some(5),
			entries,
			listing: Some(Listing {
				id: "update".into(),
				name: "Latest Release".into(),
				..Default::default()
			}),
		},
	})
}

// The rows in the site's order, with the list of latest releases where the page doesn't name them
pub fn parse(
	params: &Params,
	html: Option<&Document>,
	list: Option<&Document>,
) -> Vec<HomeComponent> {
	let select = |selector: &str| html.and_then(|html| html.select(selector));
	let slides: Vec<Manga> = select(".slidtop .slide-content")
		.into_iter()
		.flatten()
		.filter_map(|slide| featured(params, &slide))
		.collect();
	let mut components = Vec::new();
	if !slides.is_empty() {
		components.push(HomeComponent {
			title: Some("Editor's Choice".into()),
			subtitle: None,
			value: HomeComponentValue::BigScroller {
				entries: slides,
				auto_scroll_interval: Some(5.0),
			},
		});
	}
	components.extend(scroller(
		"Trending This Week".into(),
		cards(params, select(".trendarea .trendlist")),
	));
	components.extend(scroller(
		"Popular Today".into(),
		cards(params, select(".homehot .hotoday")),
	));
	components.extend(latest(match list {
		Some(list) => releases(params, list.select("article.maindet")),
		None => releases(params, select(".utao")),
	}));
	// One row for the tabs, which each hold up to five novels and repeat some
	let mut recommended: Vec<Manga> = Vec::new();
	for novel in cards(params, select(".series-gen .tab-pane article")) {
		if !recommended.iter().any(|known| known.key == novel.key) {
			recommended.push(novel);
		}
	}
	components.extend(scroller("Recommendation".into(), recommended));
	for section in select("#sidebar .section").into_iter().flatten() {
		let title = section.select_first("h3").and_then(|h3| h3.text());
		let weekly = cards(params, section.select(".wpop-weekly li"));
		if weekly.is_empty() {
			if let Some(title) = title {
				components.extend(scroller(
					title,
					cards(params, section.select(".serieslist li")),
				));
			}
			continue;
		}
		components.push(HomeComponent {
			title: Some(title.unwrap_or_else(|| "Popular Series".into())),
			subtitle: None,
			value: HomeComponentValue::MangaList {
				ranking: true,
				page_size: Some(5),
				entries: weekly.into_iter().map(Into::into).collect(),
				listing: None,
			},
		});
	}
	components
}

pub fn get_home(params: &Params) -> Result<HomeLayout> {
	let mut requests = vec![Request::get(format!("{}/", params.base_url))?];
	if params.latest_from_list {
		requests.push(Request::get(format!(
			"{}/series/?order=update",
			params.base_url
		))?);
	}
	let mut failure = None;
	let mut pages = Request::send_all(requests).into_iter().map(|response| {
		response
			.map_err(AidokuError::from)
			.and_then(|response| document(&response))
			.map_err(|error| failure = Some(error))
			.ok()
	});
	let (page, list) = (pages.next().flatten(), pages.next().flatten());
	drop(pages);
	let components = parse(params, page.as_ref(), list.as_ref());
	if components.is_empty() {
		return Err(failure.unwrap_or_else(|| error!("The home page has no sections")));
	}
	Ok(HomeLayout { components })
}
