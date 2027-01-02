use crate::{BASE_URL, markdown, models::Entry};
use aidoku::{
	Chapter, ContentRating, Manga, MangaStatus, MangaWithChapter, Result,
	alloc::{String, Vec},
	helpers::uri::{QueryParameters, encode_uri},
	imports::{
		html::{Document, ElementList},
		net::{Request, Response},
	},
	prelude::*,
};

pub fn checked(response: Response) -> Result<Response> {
	match response.status_code() {
		200 => Ok(response),
		status => bail!("The site answered {status}"),
	}
}

pub fn novels(qs: &QueryParameters) -> Result<Request> {
	Ok(Request::get(format!(
		"{BASE_URL}/wp-json/wp/v2/pages?_embed=wp:featuredmedia&_fields=slug,title,content,_links,_embedded&{qs}"
	))?)
}

pub fn posts(qs: &str) -> Result<Request> {
	Ok(Request::get(format!(
		"{BASE_URL}/wp-json/wp/v2/posts?_embed=wp:term&_fields=slug,title,date_gmt,jetpack_featured_media_url,_links,_embedded&{qs}"
	))?)
}

pub fn chapter_post(slug: &str) -> Result<Option<MangaWithChapter>> {
	Ok(checked(posts(&format!("slug={slug}"))?.send()?)?
		.get_json_owned::<Vec<Entry>>()?
		.into_iter()
		.find_map(Entry::into_update))
}

// The site's own image service, at twice a card's width
pub fn cover(url: &str) -> String {
	let path = url.split('?').next().unwrap_or(url);
	let path = if path.is_ascii() {
		path.into()
	} else {
		encode_uri(path)
	};
	match path.split_once("://") {
		Some((_, path)) if path.contains("exiledrebelsscanlations.com/") => {
			let path = path.trim_start_matches("i0.wp.com/");
			format!("https://i0.wp.com/{path}?w=480")
		}
		_ => url.into(),
	}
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

// "LMW (Revised) V2 Chapter 1: Confrontation" begins with the novel's short name
pub fn chapter_name(chapter: &mut Chapter, text: String) {
	let Some((before, number, after)) = numbered(&text, "Chapter ") else {
		chapter.title = Some(text);
		return;
	};
	chapter.chapter_number = Some(number);
	chapter.volume_number = before
		.rsplit_once(" V")
		.and_then(|(_, volume)| volume.trim_end().parse().ok());
	let name = after.trim_start_matches([':', ',', '-', '/', '\u{2013}', ' ']);
	// "Chapter 27 and 28" and "Chapter 88/89: I'm Here" are both chapters in one
	let joined = !after.starts_with(':')
		&& name
			.trim_start_matches("and ")
			.starts_with(|c: char| c.is_ascii_digit());
	chapter.title = if joined {
		Some(text[before.len()..].into())
	} else {
		(!name.is_empty()).then(|| name.into())
	};
}

// A page or a post is a single part after the site's address
pub fn slug(url: &str) -> Option<&str> {
	let path = url.strip_prefix(BASE_URL)?.split(['?', '#']).next()?;
	let slug = path.trim_matches('/');
	(!slug.is_empty() && !slug.contains('/')).then_some(slug)
}

pub fn novel_slug(url: &str) -> Option<&str> {
	slug(url).is_none().then_some(())?;
	let path = url.strip_prefix(BASE_URL)?.strip_prefix("/novels/")?;
	path.split(['/', '?', '#'])
		.next()
		.filter(|slug| !slug.is_empty())
}

pub fn chapters(html: &Document) -> Vec<Chapter> {
	let mut chapters: Vec<Chapter> = Vec::new();
	for link in html.select("a").into_iter().flatten() {
		let Some((url, name)) = link.attr("href").zip(link.text()) else {
			continue;
		};
		let Some(key) = slug(&url) else {
			continue;
		};
		if name.is_empty() || chapters.iter().any(|chapter| chapter.key == key) {
			continue;
		}
		let mut chapter = Chapter {
			key: key.into(),
			..Default::default()
		};
		chapter.url = Some(url);
		chapter_name(&mut chapter, name);
		chapters.push(chapter);
	}
	chapters.reverse();
	chapters
}

/// Each line is a label with its value, then the summary up to the chapter list. A featured
/// novel's description is shown as it is written, so only the details page gets Markdown.
pub fn details(manga: &mut Manga, html: &Document, is_markdown: bool) {
	let mut description: Vec<String> = Vec::new();
	let mut in_summary = false;
	let mut completed = None;
	let lines: Option<ElementList> = html.select("p, h1, h2, h3, h4, h5");
	for line in lines.into_iter().flatten() {
		let Some(text) = line.text().filter(|text| !text.is_empty()) else {
			continue;
		};
		let (label, value) = text.split_once(':').unwrap_or((&text, ""));
		let value = value.trim();
		match label.trim().to_ascii_lowercase().as_str() {
			"chapters" => break,
			// "Adapted SUMMARY" as well
			label if label.ends_with("summary") => {
				in_summary = true;
				if !value.is_empty() {
					description.push(value.into());
				}
			}
			"trigger warning" if !in_summary => {
				in_summary = true;
				description.push(text);
			}
			_ if in_summary => description.push(if is_markdown {
				markdown::parse(&line)
			} else {
				text
			}),
			"genre" | "genres" => {
				let tags: Vec<String> = value
					.split([',', '|', '/', '\u{b7}'])
					.map(|tag| tag.trim_matches(['.', ' ']))
					.filter(|tag| !tag.is_empty())
					.map(capitalized)
					.collect();
				manga.content_rating = if tags
					.iter()
					.any(|tag| matches!(tag.as_str(), "Smut" | "NSFW" | "HIGH NSFW" | "R-18"))
				{
					ContentRating::NSFW
				} else {
					ContentRating::Unknown
				};
				manga.tags = Some(tags);
			}
			"author" => manga.authors = Some([value.into()].into()),
			"translation status" => completed = Some(!value.starts_with("Ongoing")),
			_ => {
				if manga.authors.is_none()
					&& let Some(author) = text.strip_prefix("by ")
				{
					manga.authors = Some([author.trim().into()].into());
				}
			}
		}
	}
	// The other status is the original's, and the app stops updating a completed novel
	manga.status = match completed {
		Some(true) => MangaStatus::Completed,
		Some(false) => MangaStatus::Ongoing,
		None => MangaStatus::Unknown,
	};
	manga.description = (!description.is_empty()).then(|| description.join("\n\n"));
}

fn capitalized(tag: &str) -> String {
	let mut letters = tag.chars();
	letters
		.next()
		.into_iter()
		.flat_map(char::to_uppercase)
		.chain(letters)
		.collect()
}

pub fn cards(entries: Vec<Entry>) -> Vec<Manga> {
	entries
		.into_iter()
		.filter_map(|entry| {
			let html = entry.html();
			entry.into_card(html.as_ref())
		})
		.collect()
}
