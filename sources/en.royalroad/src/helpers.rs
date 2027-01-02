use crate::{BASE_URL, markdown, models::StoryChapter, settings};
use aidoku::{
	Chapter, ContentRating, FilterValue, Manga, MangaPageResult, MangaStatus, Result,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::QueryParameters,
	imports::{
		html::{Document, Element},
		net::{Request, Response},
	},
	prelude::*,
};

pub const CARD: &str = ".fiction-list-item";

const SORTS: [&str; 10] = [
	"relevance",
	"popularity",
	"rating",
	"last_update",
	"release_date",
	"followers",
	"length",
	"views",
	"title",
	"author",
];

pub fn checked_html(response: &Response) -> Result<Document> {
	match response.status_code() {
		200..=299 => {}
		404 => bail!("Royal Road couldn't find this. It may have been removed."),
		status => bail!("Royal Road answered with an error ({status})."),
	}
	let html = response.get_html()?;
	// The check is sent as an ordinary page, so the app doesn't recognise it
	if html.select_first("#anubis_challenge").is_some() {
		bail!("Royal Road sent a browser check instead of the page. Try again later.");
	}
	Ok(html)
}

pub fn fetch(url: &str) -> Result<Document> {
	checked_html(&Request::get(url)?.send()?)
}

pub fn story_url(key: &str) -> String {
	format!("{BASE_URL}/fiction/{key}")
}

pub fn chapter_url(story: &str, key: &str) -> String {
	format!("{BASE_URL}/fiction/{story}/chapter/{key}")
}

// The number in front of a path's name. The name follows the title, so it can change.
fn number_after(url: &str, path: &str) -> Option<String> {
	let number = url.split_once(path)?.1.split(['/', '?', '#']).next()?;
	(!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then(|| number.into())
}

pub fn story_key(url: &str) -> Option<String> {
	number_after(url, "/fiction/")
}

pub fn chapter_key(url: &str) -> Option<String> {
	number_after(url, "/chapter/")
}

pub fn search_query(query: Option<&str>, page: i32, filters: &[FilterValue]) -> QueryParameters {
	let mut qs = QueryParameters::new();
	if query.is_some() {
		qs.push("title", query);
	}
	for filter in filters {
		match filter {
			FilterValue::Sort {
				index, ascending, ..
			} => {
				if let Some(sort) = usize::try_from(*index).ok().and_then(|i| SORTS.get(i)) {
					qs.push("orderBy", Some(sort));
					qs.push("dir", Some(if *ascending { "asc" } else { "desc" }));
				}
			}
			FilterValue::Text { id, value } => qs.push(id, Some(value)),
			FilterValue::Select { id, value } if !value.is_empty() => qs.push(id, Some(value)),
			// A range's id names both of its parameters
			FilterValue::Range { id, from, to } => {
				if let Some((from_id, to_id)) = id.split_once(',') {
					for (name, bound) in [(from_id, from), (to_id, to)] {
						if let Some(bound) = bound {
							qs.push(name, Some(&bound.to_string()));
						}
					}
				}
			}
			FilterValue::MultiSelect { id, included, .. } if id == "status" => {
				for status in included {
					qs.push(id, Some(status));
				}
			}
			// The site keeps genres, tags and content warnings in the same two parameters
			FilterValue::MultiSelect {
				included, excluded, ..
			} => {
				for (name, tags) in [("tagsAdd", included), ("tagsRemove", excluded)] {
					for tag in tags {
						qs.push(name, Some(tag));
					}
				}
			}
			_ => {}
		}
	}
	qs.push_encoded("page", Some(&page.to_string()));
	qs
}

pub fn card(card: &Element) -> Option<Manga> {
	let link = card.select_first(".fiction-title a")?;
	Some(Manga {
		key: story_key(&link.attr("href")?)?,
		title: link.text()?,
		cover: card
			.select_first("figure img")
			.and_then(|img| img.attr("abs:src")),
		..Default::default()
	})
}

pub fn page_result(html: &Document) -> MangaPageResult {
	MangaPageResult {
		entries: html
			.select(CARD)
			.into_iter()
			.flatten()
			.filter_map(|item| card(&item))
			.collect(),
		has_next_page: html.select_first(".pagination .page-active + li").is_some(),
	}
}

pub fn tags(element: &Element) -> Option<Vec<String>> {
	element
		.select(".fiction-tag")
		.map(|tags| tags.filter_map(|tag| tag.text()).collect())
}

// The story's type has the same label as its status. A stub's chapters were mostly taken down.
pub fn status(element: &Element) -> MangaStatus {
	element
		.select("span.label")
		.into_iter()
		.flatten()
		.filter_map(|label| label.text())
		.find_map(|label| match label.to_lowercase().as_str() {
			"ongoing" => Some(MangaStatus::Ongoing),
			"completed" => Some(MangaStatus::Completed),
			"hiatus" | "inactive" => Some(MangaStatus::Hiatus),
			"dropped" => Some(MangaStatus::Cancelled),
			_ => None,
		})
		.unwrap_or_default()
}

pub fn plain_text(element: &Element) -> Option<String> {
	let paragraphs: Vec<String> = element
		.select("p")
		.into_iter()
		.flatten()
		.filter_map(|paragraph| paragraph.text())
		.filter(|text| !text.is_empty())
		.collect();
	if paragraphs.is_empty() {
		element.text().filter(|text| !text.is_empty())
	} else {
		Some(paragraphs.join("\n\n"))
	}
}

fn content_rating(info: &Element) -> ContentRating {
	let warnings: Vec<String> = info
		.select("ul.list-inline li")
		.into_iter()
		.flatten()
		.filter_map(|warning| warning.text())
		.collect();
	let has = |name: &str| warnings.iter().any(|warning| warning == name);
	if has("Sexual Content") {
		ContentRating::NSFW
	} else if has("Graphic Violence") || has("Sensitive Content") {
		ContentRating::Suggestive
	} else {
		ContentRating::Safe
	}
}

pub fn details(html: &Document, key: String) -> Result<Manga> {
	let (Some(title), Some(info)) = (
		html.select_first(".fic-title h1").and_then(|h1| h1.text()),
		html.select_first(".fiction-info"),
	) else {
		bail!("This story's page has no details.");
	};
	Ok(Manga {
		url: Some(story_url(&key)),
		key,
		title,
		cover: html
			.select_first(".fic-header img[data-type=cover]")
			.and_then(|img| img.attr("abs:src")),
		authors: html
			.select_first(".fic-title h4 a")
			.and_then(|author| author.text())
			.map(|author| vec![author]),
		description: info
			.select_first(".description .hidden-content")
			.map(|description| markdown::parse(&description))
			.filter(|description| !description.is_empty()),
		tags: tags(&info),
		status: status(&info),
		content_rating: content_rating(&info),
		..Default::default()
	})
}

// "Chapter 12 Name" and "12. Name" carry a number. Others, such as "B2C5" or "Chapter Two", keep
// their whole title.
pub fn chapter_name(name: &str) -> (Option<f32>, Option<String>) {
	let whole = || (None, (!name.is_empty()).then(|| name.to_string()));
	let prefixed = name
		.get(.."chapter".len())
		.filter(|prefix| prefix.eq_ignore_ascii_case("chapter"))
		.map(|prefix| name[prefix.len()..].trim_start());
	let rest = prefixed.unwrap_or(name);
	let digits = rest
		.find(|c: char| !c.is_ascii_digit() && c != '.')
		.unwrap_or(rest.len());
	let Ok(number) = rest[..digits].trim_end_matches('.').parse() else {
		return whole();
	};
	let after = rest[digits..].trim_start();
	let title = after
		.trim_start_matches([':', '-', '\u{2013}', '\u{2014}'])
		.trim_start();
	// "100 Years Later" and "Chapter 5a" aren't numbered this way
	let separated = after.len() > title.len()
		|| rest[..digits].ends_with('.')
		|| (prefixed.is_some() && rest[digits..].starts_with(' '));
	if !title.is_empty() && !separated {
		return whole();
	}
	(Some(number), (!title.is_empty()).then(|| title.to_string()))
}

pub fn chapters(html: &Document, story: &str) -> Result<Vec<Chapter>> {
	let script = html
		.select("script")
		.into_iter()
		.flatten()
		.filter_map(|script| script.data().or_else(|| script.html()))
		.find(|script| script.contains("window.chapters = "))
		.ok_or_else(|| error!("This story's page has no chapter list."))?;
	let list = script
		.split_once("window.chapters = ")
		.and_then(|(_, list)| list.lines().next())
		.unwrap_or_default();
	let chapters: Vec<StoryChapter> = serde_json::from_str(list.trim_end().trim_end_matches(';'))
		.map_err(|err| error!("{err}"))?;
	let show_locked = settings::show_locked_chapters();
	Ok(chapters
		.into_iter()
		.rev()
		.filter(|chapter| show_locked || chapter.is_unlocked)
		.map(|chapter| chapter.into_chapter(story))
		.collect())
}

// A line saying the chapter was stolen is mixed into the text, in a class the page's styles hide
pub fn hidden_class(html: &Document) -> Option<String> {
	html.select("style")?
		.filter_map(|style| style.data().or_else(|| style.html()))
		.find_map(|css| {
			let (rule, _) = css.split_once("speak: never")?;
			let (selector, _) = rule.rsplit_once('{')?;
			Some(selector.rsplit_once('.')?.1.trim().to_string())
		})
}

pub fn chapter_text(html: &Document) -> Result<String> {
	let hidden = hidden_class(html);
	let show_notes = settings::show_author_notes();
	let mut has_text = false;
	let mut parts: Vec<String> = Vec::new();
	for part in html
		.select(".author-note-portlet, .chapter-content")
		.into_iter()
		.flatten()
	{
		if part.has_class("chapter-content") {
			if let Some(lines) = hidden
				.as_ref()
				.and_then(|class| part.select(format!(".{class}")))
			{
				lines.remove();
			}
			let content = markdown::parse(&part);
			if !content.is_empty() {
				has_text = true;
				parts.push(content);
			}
		} else if show_notes && let Some(note) = part.select_first(".author-note") {
			let heading = part
				.select_first(".caption-subject")
				.map(|heading| format!("**{}**\n\n", markdown::parse(&heading)))
				.unwrap_or_default();
			parts.push(markdown::quote(&format!(
				"{heading}{}",
				markdown::parse(&note)
			)));
		}
	}
	if !has_text {
		bail!("Royal Road has no text for this chapter. It may be early access for supporters.");
	}
	Ok(parts.join("\n\n"))
}
