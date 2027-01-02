use aidoku::{
	Page, PageContent, Result,
	alloc::{String, Vec, vec},
	imports::html::Html,
	prelude::*,
};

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
	html: &'a str,
	// Which part this is when the chapter is long, and of how many
	part: usize,
	count: usize,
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
	starts.dedup_by(|next, chapter| next.0 == chapter.0 || next.2.eq_ignore_ascii_case(&chapter.2));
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
	starts
		.into_iter()
		.zip(ends)
		.map(|((start, id, title), end)| (id, title, html.get(start..end).unwrap_or_default()))
		.filter(|(_, title, html)| {
			html.len() > FRONT_MATTER_SIZE || !FRONT_MATTER.contains(&title.to_lowercase().as_str())
		})
		.flat_map(|(id, title, html)| {
			let count = html.len().div_ceil(CHAPTER_SIZE).max(1);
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
				html,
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
	let content = match section {
		Some(section) => Html::parse(section.html)?.select_first("body"),
		None => Html::parse(html)?.select_first(".content-body"),
	};
	let Some(content) = content else {
		bail!("LNori has no text for this volume");
	};
	if content.text().is_none_or(|text| text.is_empty()) {
		// Color inserts and galleries are pictures alone, and open in the comic reader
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
