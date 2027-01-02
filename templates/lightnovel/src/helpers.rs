use crate::{Params, markdown};
use aidoku::{
	Chapter, ContentRating, Manga, MangaStatus, MangaWithChapter, Result,
	alloc::{String, Vec},
	imports::{
		html::{Document, Element, ElementList},
		net::{Request, Response},
		std::parse_date_with_options,
	},
	prelude::*,
};

pub fn html(url: &str) -> Result<Document> {
	document(&Request::get(url)?.send()?)
}

pub fn document(response: &Response) -> Result<Document> {
	match response.status_code() {
		200..=299 => Ok(response.get_html()?),
		status => bail!("The site answered {status}"),
	}
}

pub fn novel_url(params: &Params, key: &str) -> String {
	format!("{}{}{key}/", params.base_url, params.novel_path)
}

pub fn chapter_url(params: &Params, key: &str) -> String {
	format!("{}/{key}/", params.base_url)
}

fn slug(params: &Params, url: &str, path: &str) -> Option<String> {
	let slug = url
		.strip_prefix(params.base_url)?
		.strip_prefix(path)?
		.split(['?', '#'])
		.next()?
		.trim_end_matches('/');
	(!slug.is_empty() && !slug.contains('/')).then(|| slug.into())
}

pub fn novel_key(params: &Params, url: &str) -> Option<String> {
	slug(params, url, params.novel_path)
}

pub fn chapter_key(params: &Params, url: &str) -> Option<String> {
	slug(params, url, "/")
}

fn cover(image: &Element) -> Option<String> {
	let url = image
		.attr("data-lazy-src")
		.or_else(|| image.attr("abs:src"))?;
	// The image proxy crops to the size asked of it
	if url.contains(".wp.com/") {
		return Some(format!("{}?w=480", url.split('?').next()?));
	}
	Some(url)
}

// Every list and row names its novel in a card's first link or heading
pub fn card(params: &Params, item: &Element) -> Option<Manga> {
	let link = item.select_first("a.tip, a.series, .poster a")?;
	Some(Manga {
		key: novel_key(params, &link.attr("abs:href")?)?,
		title: link
			.attr("title")
			.or_else(|| item.select_first(".ellipsis a, .trenti a, h4 a")?.text())?,
		cover: item.select_first("img").and_then(|image| cover(&image)),
		..Default::default()
	})
}

pub fn cards(params: &Params, items: Option<ElementList>) -> Vec<Manga> {
	items
		.into_iter()
		.flatten()
		.filter_map(|item| card(params, &item))
		.collect()
}

pub fn release(params: &Params, item: &Element) -> Option<MangaWithChapter> {
	let link = item.select_first(".nchapter a, ul li a")?;
	let (volume_number, chapter_number) = numbers(&link.text()?);
	Some(MangaWithChapter {
		manga: card(params, item)?,
		chapter: Chapter {
			key: chapter_key(params, &link.attr("abs:href")?)?,
			title: chapter_number.is_none().then(|| link.text()).flatten(),
			volume_number,
			chapter_number,
			..Default::default()
		},
	})
}

fn number(text: &str) -> Option<f32> {
	text.split(|c: char| !c.is_ascii_digit() && c != '.')
		.find_map(|number| number.trim_matches('.').parse().ok())
}

// "Vol. 2 Ch. 14", or only the chapter
fn numbers(label: &str) -> (Option<f32>, Option<f32>) {
	match label.split_once("Ch.") {
		Some((volume, chapter)) => (number(volume), number(chapter)),
		None => (None, number(label)),
	}
}

// Many titles repeat the novel's name and the number: "A Dog Out of Nowhere Chapter 97"
fn chapter_title(title: &str, chapter_number: Option<f32>) -> Option<String> {
	let title = title
		.to_ascii_lowercase()
		.rfind("chapter")
		.and_then(|start| {
			let rest = title[start + "chapter".len()..].trim_start();
			let end = rest
				.find(|c: char| !c.is_ascii_digit() && c != '.')
				.unwrap_or(rest.len());
			let (found, rest) = rest.split_at(end);
			(number(found)? == chapter_number?).then(|| {
				rest.trim_start_matches(|c: char| {
					c.is_whitespace() || matches!(c, ':' | '-' | '\u{2013}' | '\u{2014}')
				})
			})
		})
		.unwrap_or(title);
	(!title.is_empty()).then(|| title.into())
}

pub fn chapters(params: &Params, html: &Document) -> Vec<Chapter> {
	let text = |item: &Element, class: &str| item.select_first(class).and_then(|el| el.text());
	let rows = html.select(".eplister li a");
	// Each site lists its chapters in its own order, and marks the first one
	let oldest_first = html
		.select_first(".eplister li")
		.is_some_and(|row| row.has_class("tseplsfrst"));
	let mut chapters: Vec<Chapter> = rows
		.into_iter()
		.flatten()
		.filter_map(|row| {
			let url = row.attr("abs:href")?;
			let label = text(&row, ".epl-num");
			let (volume_number, chapter_number) = label.as_deref().map(numbers).unwrap_or_default();
			Some(Chapter {
				key: chapter_key(params, &url)?,
				title: text(&row, ".epl-title")
					.and_then(|title| chapter_title(&title, chapter_number))
					.or_else(|| label.filter(|_| chapter_number.is_none())),
				volume_number,
				chapter_number,
				date_uploaded: text(&row, ".epl-date").and_then(|date| {
					parse_date_with_options(date, "MMMM dd, yyyy", "en_US_POSIX", "current")
				}),
				url: Some(url),
				..Default::default()
			})
		})
		.collect();
	if oldest_first {
		chapters.reverse();
	}
	chapters
}

// "Status: Ongoing", or the value alone
pub fn status(text: &str) -> MangaStatus {
	match text.rsplit(' ').next().unwrap_or(text) {
		"Ongoing" => MangaStatus::Ongoing,
		"Completed" => MangaStatus::Completed,
		"Hiatus" => MangaStatus::Hiatus,
		_ => MangaStatus::Unknown,
	}
}

fn content_rating(tags: &[String]) -> ContentRating {
	let has = |names: &[&str]| {
		tags.iter()
			.any(|tag| names.iter().any(|name| tag.eq_ignore_ascii_case(name)))
	};
	if has(&["Adult", "Mature"]) {
		ContentRating::NSFW
	} else if has(&["Smut", "Ecchi", "Yaoi", "Yuri"]) {
		ContentRating::Suggestive
	} else {
		ContentRating::Safe
	}
}

pub fn texts(elements: Option<ElementList>) -> Option<Vec<String>> {
	let texts: Vec<String> = elements?
		.filter_map(|element| element.text())
		.filter(|text| !text.is_empty())
		.collect();
	(!texts.is_empty()).then_some(texts)
}

pub fn details(params: &Params, html: &Document, manga: &mut Manga) -> Result<()> {
	manga.title = html
		.select_first("h1.entry-title")
		.and_then(|title| title.text())
		.ok_or_else(|| error!("Novel not found"))?;
	manga.cover = html
		.select_first(".sertothumb img, .thumbook img")
		.and_then(|image| cover(&image));
	manga.description = html
		.select_first(".sersys, .synp .entry-content, .mindesc .entry-content")
		.map(|synopsis| markdown::parse(&synopsis))
		.filter(|synopsis| !synopsis.is_empty());
	manga.url = Some(novel_url(params, &manga.key));
	manga.tags = texts(html.select(".sertogenre a, .genxed a"));
	manga.content_rating = manga
		.tags
		.as_deref()
		.map_or(ContentRating::Unknown, content_rating);
	manga.status = html
		.select_first(".sertostat span")
		.and_then(|text| text.text())
		.map_or(MangaStatus::Unknown, |text| status(&text));
	for row in html.select(".spe span, .serl").into_iter().flatten() {
		let Some(label) = row.select_first("b, .sername").and_then(|el| el.text()) else {
			continue;
		};
		match label.trim_end_matches(':') {
			"Status" => {
				manga.status = row.text().map_or(MangaStatus::Unknown, |s| status(&s));
			}
			"Author" => {
				// A site can list its translators here too
				manga.authors = texts(row.select("a")).and_then(|mut names| {
					names.retain(|name| !name.ends_with("(translator)"));
					(!names.is_empty()).then_some(names)
				});
			}
			_ => {}
		}
	}
	Ok(())
}
