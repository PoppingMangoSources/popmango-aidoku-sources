use crate::{BASE_URL, markdown};
use aidoku::{
	Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, Result,
	alloc::{String, Vec},
	imports::{
		html::{Document, Element, ElementList},
		net::{Request, Response},
		std::{current_date, parse_date_with_options},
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

pub fn story_url(key: &str) -> String {
	format!("{BASE_URL}/story/{key}/")
}

pub fn chapter_url(story: &str, key: &str) -> String {
	format!("{BASE_URL}/story/{story}/{key}/")
}

// The story, and the chapter if the url has one
pub fn keys(url: &str) -> Option<(&str, Option<&str>)> {
	let mut parts = url
		.strip_prefix(BASE_URL)?
		.strip_prefix("/story/")?
		.split(['?', '#'])
		.next()?
		.split('/')
		.filter(|part| !part.is_empty());
	Some((parts.next()?, parts.next()))
}

pub fn card(item: &Element) -> Option<Manga> {
	let link = item.select_first(".card__title a")?;
	let url = link.attr("abs:href")?;
	Some(Manga {
		key: keys(&url)?.0.into(),
		title: link.text()?,
		// The latest updates have a thumbnail of it
		cover: item
			.select_first(".card__image img")
			.and_then(|image| image.attr("abs:src"))
			.map(|url| url.replace("-133x200.", ".")),
		..Default::default()
	})
}

pub fn cards(items: Option<ElementList>) -> Vec<Manga> {
	items
		.into_iter()
		.flatten()
		.filter_map(|item| card(&item))
		.collect()
}

pub fn list(url: &str) -> Result<MangaPageResult> {
	let html = html(url)?;
	Ok(MangaPageResult {
		entries: cards(html.select("li.card._story")),
		has_next_page: html.select_first("a.next").is_some(),
	})
}

// The text before the label, the number after it and the rest
fn numbered<'a>(text: &'a str, label: &str) -> Option<(&'a str, f32, &'a str)> {
	let (before, rest) = text.split_once(label)?;
	let end = rest
		.find(|c: char| !c.is_ascii_digit() && c != '.')
		.unwrap_or(rest.len());
	let (number, after) = rest.split_at(end);
	Some((before, number.trim_end_matches('.').parse().ok()?, after))
}

pub fn volume(group: &str) -> Option<f32> {
	numbered(group, "Volume ").map(|(_, volume, _)| volume)
}

// "Book 1: Volume 13 Chapter 7, The Tower" is chapter 7 of volume 13, "Book 1: The Tower"
pub fn chapter_name(chapter: &mut Chapter, text: String) {
	let Some((mut book, number, title)) = numbered(&text, "Chapter ") else {
		chapter.title = Some(text);
		return;
	};
	chapter.chapter_number = Some(number);
	if let Some((before, volume, _)) = numbered(book, "Volume ") {
		chapter.volume_number = Some(volume);
		book = before;
	}
	let separator = |c: char| matches!(c, ',' | ':' | '-' | '\u{2013}' | ' ');
	let names: Vec<&str> = [book, title]
		.into_iter()
		.map(|name| name.trim_matches(separator))
		.filter(|name| !name.is_empty())
		.collect();
	chapter.title = (!names.is_empty()).then(|| names.join(": "));
}

pub fn chapters(html: &Document) -> Vec<Chapter> {
	let mut chapters = Vec::new();
	for group in html.select(".chapter-group").into_iter().flatten() {
		let volume_number = group
			.select_first(".chapter-group__name")
			.and_then(|name| volume(&name.text()?));
		chapters.extend(
			group
				.select(".chapter-group__list-item")
				.into_iter()
				.flatten()
				.filter_map(|item| {
					let link = item.select_first("a")?;
					let url = link.attr("abs:href")?;
					let mut chapter = Chapter {
						key: keys(&url)?.1?.into(),
						volume_number,
						date_uploaded: item
							.select_first("time")
							.and_then(|time| time.attr("datetime")?.parse().ok()),
						..Default::default()
					};
					chapter.url = Some(url);
					chapter_name(&mut chapter, link.text()?);
					Some(chapter)
				}),
		);
	}
	chapters.reverse();
	chapters
}

pub fn details(html: &Document, manga: &mut Manga) -> Result<()> {
	let text = |selector: &str| html.select_first(selector).and_then(|el| el.text());
	manga.title = text("h1.story__identity-title").ok_or_else(|| error!("Story not found"))?;
	manga.cover = html
		.select_first(".story__thumbnail a")
		.and_then(|link| link.attr("abs:href"));
	manga.url = Some(story_url(&manga.key));
	manga.tags = html
		.select(".story__taxonomies a._taxonomy-genre")
		.map(|genres| genres.filter_map(|genre| genre.text()).collect());
	manga.status = match text(".story__status").as_deref() {
		Some("Ongoing") => MangaStatus::Ongoing,
		Some("Completed" | "Oneshot") => MangaStatus::Completed,
		Some("Hiatus") => MangaStatus::Hiatus,
		Some("Canceled") => MangaStatus::Cancelled,
		_ => MangaStatus::Unknown,
	};
	manga.content_rating = match text(".story__rating").as_deref() {
		Some("Everyone" | "Teen") => ContentRating::Safe,
		Some("Mature") => ContentRating::Suggestive,
		Some("Adult") => ContentRating::NSFW,
		_ => ContentRating::Unknown,
	};
	let Some(summary) = html.select_first(".story__summary") else {
		return Ok(());
	};
	for heading in summary.select("h3").into_iter().flatten() {
		let Some(heading) = heading.text() else {
			continue;
		};
		let Some((label, name)) = heading.split_once(':') else {
			continue;
		};
		let names = Some([name.trim().into()].into());
		match label {
			"Author" => manga.authors = names,
			"Illustrator" => manga.artists = names,
			_ => {}
		}
	}
	// The credits and other names come first, each under its own heading
	let text = markdown::parse(&summary);
	let description = text
		.split("\n\n")
		.skip_while(|line| !(line.starts_with("###") && line.contains("Description")))
		.skip(1)
		.collect::<Vec<_>>()
		.join("\n\n");
	manga.description = (!description.is_empty()).then_some(description);
	Ok(())
}

// "Jan 2" has no year, and is never in the future
pub fn date(text: &str) -> Option<i64> {
	let now = current_date();
	// Days of an average year, which is close enough away from New Year's Eve
	let year = 1970 + now / 31_556_952;
	[year + 1, year, year - 1].into_iter().find_map(|year| {
		parse_date_with_options(
			format!("{text} {year}"),
			"MMM d yyyy",
			"en_US_POSIX",
			"current",
		)
		.filter(|date| *date <= now)
	})
}
