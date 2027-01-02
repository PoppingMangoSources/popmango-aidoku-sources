use aidoku::{
	Page, PageContent, Result,
	alloc::{String, Vec, vec},
	imports::html::Html,
	prelude::*,
};
use core::mem::take;

use crate::markdown;

// The app draws a whole chapter at once and runs out of memory at a volume's length
const CHAPTER_SIZE: usize = 120_000;
// Listed in a book's contents without being part of its story, unless they hold more
const FRONT_MATTER: [&str; 5] = [
	"contents",
	"copyrights and credits",
	"cover",
	"table of contents",
	"title page",
];
const FRONT_MATTER_SIZE: usize = 20_000;

// A chapter from a book's own list of contents
pub struct Section<'a> {
	pub id: String,
	pub title: String,
	// Its pages and the pictures listed beside it
	html: Vec<&'a str>,
	// Which part this is when the chapter is long, and of how many
	part: usize,
	count: usize,
}

// Whether there is nothing to read but the heading the site adds
fn is_pictures(html: &str) -> bool {
	html.contains("<img")
		&& html.split('<').skip(1).all(|tag| {
			tag.starts_with(r#"h2 class="chapter-title""#)
				|| tag
					.split_once('>')
					.is_none_or(|(_, text)| text.trim().is_empty())
		})
}

// Color inserts, maps and bonus art, but not a comic, which is a chapter of its own
fn is_art(title: &str, html: &str) -> bool {
	let title = title.to_lowercase();
	!title.contains("comic") && !title.contains("manga") && is_pictures(html)
}

// A book is one long page, and only its short list of contents is parsed here
pub fn sections(html: &str) -> Vec<Section<'_>> {
	let Some(links) = html
		.split_once(r#"id="toc-list""#)
		.and_then(|(_, rest)| rest.split_once("<ul>")?.1.split_once("</nav>"))
		.and_then(|(list, _)| Html::parse(list).ok()?.select("a"))
	else {
		return Vec::new();
	};
	let end = html.rfind("</article>").unwrap_or(html.len());
	let mut starts: Vec<(usize, String, String)> = links
		.filter_map(|link| {
			let id: String = link.attr("href")?.strip_prefix('#')?.into();
			let start = html.find(&format!(r#"<section class="chapter" id="{id}""#))?;
			let title = link
				.text()?
				.split_whitespace()
				.collect::<Vec<_>>()
				.join(" ");
			Some((start, id, title))
		})
		.collect();
	// Headings inside a chapter point at its start, and this stable sort keeps the first to name it
	starts.sort_by_key(|(start, ..)| *start);
	starts.dedup_by_key(|(start, ..)| *start);
	// A cover can come before the first one
	if let Some((start, ..)) = starts.first_mut() {
		*start = html.find(r#"<section class="chapter""#).unwrap_or(*start);
	}
	let ends: Vec<usize> = starts
		.iter()
		.skip(1)
		.map(|(start, ..)| *start)
		.chain([end])
		.collect();
	let mut chapters: Vec<(String, String, Vec<&str>)> = Vec::new();
	// Art opens the chapter after it, and closes the last one when none follows
	let mut art = Vec::new();
	for ((start, id, title), end) in starts.into_iter().zip(ends) {
		let html = html.get(start..end).unwrap_or_default();
		if html.len() <= FRONT_MATTER_SIZE && FRONT_MATTER.contains(&title.to_lowercase().as_str())
		{
			continue;
		}
		art.push(html);
		if is_art(&title, html) {
			continue;
		}
		match chapters.last_mut() {
			// The app skips a chapter titled like the one before it
			Some((_, last, pages)) if last.eq_ignore_ascii_case(&title) => pages.append(&mut art),
			_ => chapters.push((id, title, take(&mut art))),
		}
	}
	if let Some((.., pages)) = chapters.last_mut() {
		pages.append(&mut art);
	}
	chapters
		.into_iter()
		.flat_map(|(id, title, html)| {
			let size: usize = html.iter().map(|pages| pages.len()).sum();
			let count = size.div_ceil(CHAPTER_SIZE).max(1);
			(1..=count).map(move |part| Section {
				id: if part == 1 {
					id.clone()
				} else {
					format!("{id}-{part}")
				},
				title: if count == 1 {
					title.clone()
				} else {
					format!("{title} (Part {part})")
				},
				html: html.clone(),
				part,
				count,
			})
		})
		.collect()
}

// A chapter of a book, or the whole of one without a list of contents
pub fn pages(html: &str, id: Option<&str>) -> Result<Vec<Page>> {
	let sections = sections(html);
	let section = sections.iter().find(|section| Some(&*section.id) == id);
	if id.is_some() && section.is_none() {
		bail!("LNori no longer lists this chapter");
	}
	let html = match section {
		Some(section) => Some(section.html.concat()),
		None => html.split_once("<article").and_then(|(_, rest)| {
			let (_, body) = rest.split_once('>')?;
			Some(body.rsplit_once("</article>")?.0.into())
		}),
	};
	let Some((html, content)) = html.and_then(|html| {
		let content = Html::parse(&html).ok()?.select_first("body")?;
		Some((html, content))
	}) else {
		bail!("LNori has no text for this volume");
	};
	if is_pictures(&html) {
		// These open in the comic reader
		return Ok(content
			.select("img")
			.into_iter()
			.flatten()
			.filter_map(|image| image.attr("src"))
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect());
	}
	let text = markdown::parse(&content);
	// The text reader opens only for a chapter that is a single text page
	Ok(vec![Page {
		content: PageContent::text(match section {
			Some(section) => cut(&text, section.part, section.count),
			None => text,
		}),
		..Default::default()
	}])
}

// One part of a long chapter, cut between paragraphs
pub fn cut(text: &str, part: usize, count: usize) -> String {
	let size = text.len().div_ceil(count).max(1);
	let mut start = 0;
	let mut paragraphs = Vec::new();
	for paragraph in text.split("\n\n") {
		if start / size + 1 == part {
			paragraphs.push(paragraph);
		}
		start += paragraph.len() + 2;
	}
	paragraphs.join("\n\n")
}
