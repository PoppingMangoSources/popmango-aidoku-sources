use crate::{
	BASE_URL,
	helpers::{checked, cover, details, novel_slug, novels, posts},
	models::Entry,
};
use aidoku::{
	HomeComponent, HomeComponentValue, HomeLayout, Link, Manga, MangaWithChapter, Result,
	alloc::Vec,
	helpers::uri::QueryParameters,
	imports::{html::Document, net::Request},
	prelude::*,
};

fn featured(entry: Entry) -> Option<Manga> {
	let html = entry.html()?;
	let mut manga = entry.into_card(Some(&html))?;
	details(&mut manga, &html, false);
	Some(manga)
}

// The picks are photos, and the menu has their names
pub fn picks(html: &Document) -> Vec<Link> {
	html.select(".fl-photo-content > a")
		.into_iter()
		.flatten()
		.filter_map(|photo| {
			let url = photo.attr("href")?;
			let name = html.select_first(format!(".sub-menu a[href=\"{url}\"]"))?;
			Some(Manga {
				key: novel_slug(&url)?.into(),
				title: name.text()?,
				cover: Some(cover(&photo.select_first("img")?.attr("src")?)),
				..Default::default()
			})
		})
		.map(Into::into)
		.collect()
}

fn component(title: &str, value: HomeComponentValue) -> HomeComponent {
	HomeComponent {
		title: Some(title.into()),
		subtitle: None,
		value,
	}
}

pub fn get_home() -> Result<HomeLayout> {
	let mut newest = QueryParameters::new();
	newest.push_encoded("parent", Some("7878"));
	newest.push_encoded("per_page", Some("5"));
	let mut responses = Request::send_all([
		novels(&newest)?,
		posts("per_page=20")?,
		Request::get(BASE_URL)?,
	])
	.into_iter()
	.map(|response| checked(response?));
	let mut entries = || -> Result<Vec<Entry>> {
		match responses.next() {
			Some(response) => Ok(response?.get_json_owned()?),
			None => Ok(Vec::new()),
		}
	};
	let (newest, latest) = (entries(), entries());
	let page = responses.next();

	let mut components = Vec::new();
	let mut failure = None;
	let updates: Vec<MangaWithChapter> = match latest {
		Ok(posts) => posts.into_iter().filter_map(Entry::into_update).collect(),
		Err(error) => {
			failure = Some(error);
			Vec::new()
		}
	};
	match newest {
		Ok(novels) => {
			let entries: Vec<Manga> = novels
				.into_iter()
				.filter_map(featured)
				.filter_map(|mut novel| {
					// Some new novels have their cover only on their chapters
					novel.cover = novel.cover.or_else(|| {
						let update = updates
							.iter()
							.find(|update| update.manga.key == novel.key)?;
						update.manga.cover.clone()
					});
					novel.cover.is_some().then_some(novel)
				})
				.collect();
			if !entries.is_empty() {
				let value = HomeComponentValue::BigScroller {
					entries,
					auto_scroll_interval: Some(8.0),
				};
				components.push(component("New Novels", value));
			}
		}
		Err(error) => failure = Some(error),
	}
	if !updates.is_empty() {
		let value = HomeComponentValue::MangaChapterList {
			page_size: Some(5),
			entries: updates,
			listing: None,
		};
		components.push(component("Latest Updates", value));
	}
	match page.transpose() {
		Ok(Some(page)) => {
			let entries = picks(&page.get_html()?);
			if !entries.is_empty() {
				let value = HomeComponentValue::Scroller {
					entries,
					listing: None,
				};
				components.push(component("Recommended", value));
			}
		}
		Ok(None) => {}
		Err(error) => failure = Some(error),
	}
	if components.is_empty() {
		return Err(failure.unwrap_or_else(|| error!("The home page has no sections")));
	}
	Ok(HomeLayout { components })
}
