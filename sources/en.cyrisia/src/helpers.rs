use crate::{
	BASE_URL,
	models::{BLOCKED, ChapterRows, ComicPages, Kind},
};
use aidoku::{
	Chapter, ContentRating, HashMap, MangaStatus, Page, PageContent, Result, Viewer,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::{QueryParameters, encode_uri_component},
	imports::{net::Request, std::parse_date_with_options},
	prelude::*,
};

pub fn cover_url(series: &str, file: &str) -> String {
	format!(
		"{BASE_URL}/api/cover?series={}&v={}",
		encode_uri_component(series),
		encode_uri_component(file)
	)
}

pub fn series_url(series: &str) -> String {
	format!("{BASE_URL}/series/{}", encode_uri_component(series))
}

pub fn reader_url(series: &str, file: &str) -> String {
	format!(
		"{BASE_URL}/read/{}/{}",
		encode_uri_component(series),
		encode_uri_component(file)
	)
}

// Lowercase words alone, so punctuation never decides a match
pub fn fold(text: &str) -> String {
	let mut output = String::with_capacity(text.len());
	let mut gap = false;
	for c in text.chars() {
		if c.is_alphanumeric() {
			if gap && !output.is_empty() {
				output.push(' ');
			}
			gap = false;
			output.extend(c.to_lowercase());
		} else {
			// "I'm" and "I’m" are one word
			gap |= !matches!(c, '\'' | '’');
		}
	}
	output
}

pub fn display_title(name: &str, kind: Kind, label_novels: bool) -> String {
	if label_novels && kind != Kind::Comic && !name.ends_with("Novel)") {
		format!("{name} (Novel)")
	} else {
		name.into()
	}
}

pub fn status(status: &str) -> MangaStatus {
	match status {
		"ongoing" => MangaStatus::Ongoing,
		"completed" => MangaStatus::Completed,
		_ => MangaStatus::Unknown,
	}
}

pub fn content_rating(genres: &[String], tags: &[String]) -> ContentRating {
	let has = |labels: &[&str]| {
		genres
			.iter()
			.chain(tags)
			.any(|item| labels.iter().any(|label| item.eq_ignore_ascii_case(label)))
	};
	if has(&["adult", "hentai", "smut"]) {
		ContentRating::NSFW
	} else if has(&["ecchi", "mature"]) {
		ContentRating::Suggestive
	} else {
		ContentRating::Unknown
	}
}

// The site's reader scrolls these and turns every other comic right to left
pub fn viewer(kind: Kind, genres: &[String]) -> Viewer {
	const SCROLLED: [&str; 7] = [
		"full color",
		"full colour",
		"long strip",
		"manhua",
		"manhwa",
		"webtoon",
		"webtoons",
	];
	if kind != Kind::Comic {
		Viewer::Unknown
	} else if genres.iter().any(|genre| {
		SCROLLED
			.iter()
			.any(|label| genre.eq_ignore_ascii_case(label))
	}) {
		Viewer::Webtoon
	} else {
		Viewer::RightToLeft
	}
}

// Genres and tags overlap, sometimes only in their capitals
pub fn merge_labels(genres: Vec<String>, tags: Vec<String>) -> Vec<String> {
	let mut labels: Vec<String> = genres.into_iter().chain(tags).collect();
	labels.sort_by_cached_key(|label| label.to_lowercase());
	labels.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
	labels
}

pub fn is_blocked(labels: &[String]) -> bool {
	labels
		.iter()
		.any(|item| BLOCKED.iter().any(|label| item.eq_ignore_ascii_case(label)))
}

// A number at the start of the text, and what follows it
fn leading_number(text: &str) -> Option<(f32, &str)> {
	let end = text
		.find(|c: char| !c.is_ascii_digit() && c != '.')
		.unwrap_or(text.len());
	let digits = text[..end].trim_end_matches('.');
	Some((digits.parse().ok()?, &text[digits.len()..]))
}

fn tidy(text: &str) -> &str {
	text.trim_matches([' ', '-', ',', ':'])
}

// "Chapter 12: Title", "vol 1 · Chapter 2.1", or "185 - Title" without the word
pub fn chapter_label(label: &str) -> (Option<f32>, Option<f32>, Option<String>) {
	let (volume, rest) = label
		.strip_prefix("vol ")
		.and_then(|label| label.split_once(" · "))
		.and_then(|(volume, rest)| Some((volume.parse().ok()?, rest)))
		.map_or((None, label), |(volume, rest)| (Some(volume), rest));
	let parsed = rest.strip_prefix("Chapter ").map_or_else(
		|| leading_number(rest).filter(|(_, title)| title.starts_with(" - ")),
		leading_number,
	);
	let (number, title) = parsed.map_or((None, rest), |(number, title)| (Some(number), title));
	let title = title.trim_start_matches([' ', '-', ':']);
	(volume, number, (!title.is_empty()).then(|| title.into()))
}

// "<series> - Volume 04 - Subtitle [Publisher][Store]", with "Vol", "v" and "Book" in places.
// Gives the volume, a title and the publisher.
pub fn volume_label(file: &str, series: &str) -> (Option<f32>, Option<String>, Option<String>) {
	let name = file.strip_suffix(".epub").unwrap_or(file);
	let (name, notes) = name.split_at(name.find(['[', '{']).unwrap_or(name.len()));
	// The file can spell the series with other capitals or quotes
	let base = fold(series.strip_suffix(" (Light Novel)").unwrap_or(series));
	let start = (1..=name.len())
		.rev()
		.find(|&end| name.is_char_boundary(end) && fold(&name[..end]) == base)
		.unwrap_or_default();
	let label = &name[start..];
	let note = notes
		.split_once('[')
		.and_then(|(_, note)| note.split(']').next());
	// A few books carry their number in the brackets instead
	let (label, publisher) = match note {
		Some(note) if note.starts_with("Book ") || note.starts_with("Chapters ") => (note, None),
		_ => (tidy(label), note.map(Into::into)),
	};

	let lower = label.to_ascii_lowercase();
	let volume = ["volume", "vol.", "vol", "v", "book"]
		.iter()
		.find_map(|word| {
			lower.rmatch_indices(word).find_map(|(start, _)| {
				let before = &label[..start];
				if before.ends_with(|c: char| c.is_ascii_alphanumeric()) {
					return None;
				}
				let (number, after) = leading_number(label[start + word.len()..].trim_start())?;
				// "Volume 01-02" is two volumes in one file
				let is_range =
					after.starts_with('-') && after[1..].starts_with(|c: char| c.is_ascii_digit());
				(!is_range).then(|| (number, tidy(before), tidy(after)))
			})
		});
	let Some((number, before, after)) = volume else {
		let title = if label.is_empty() { series } else { label };
		return (None, Some(title.into()), publisher);
	};
	let title = match (before, after) {
		("", title) | (title, "") => title.into(),
		_ => format!("{before} - {after}"),
	};
	(
		Some(number),
		(!title.is_empty()).then_some(title),
		publisher,
	)
}

// Newest first, where the site lists the oldest first
pub fn chapters(series: &str) -> Result<Vec<Chapter>> {
	let html = Request::get(series_url(series))?.html()?;
	let mut chapters: Vec<Chapter> = if let Some(script) = html.select_first("#ch-data") {
		let data = script.data().or_else(|| script.html()).unwrap_or_default();
		serde_json::from_str::<ChapterRows>(&data)?
			.rows
			.into_iter()
			.map(|(key, label, date)| {
				let (volume_number, chapter_number, title) = chapter_label(&label);
				Chapter {
					url: Some(reader_url(series, &key)),
					key,
					title,
					volume_number,
					chapter_number,
					date_uploaded: parse_date_with_options(
						date,
						"MMM dd, yyyy",
						"en_US_POSIX",
						"UTC",
					),
					..Default::default()
				}
			})
			.collect()
	} else {
		html.select("#vol-list .vl")
			.into_iter()
			.flatten()
			.filter_map(|volume| {
				let key = volume.attr("data-file")?;
				let mut chapter = Chapter {
					url: Some(reader_url(series, &key)),
					..Default::default()
				};
				if key.ends_with(".epub") {
					let (volume_number, title, publisher) = volume_label(&key, series);
					chapter.volume_number = volume_number;
					chapter.title = title;
					chapter.scanlators = publisher.map(|publisher| vec![publisher]);
					chapter.thumbnail = Some(cover_url(series, &key));
				} else {
					let label = volume.select_first(".vt")?.text()?;
					(chapter.volume_number, chapter.chapter_number, chapter.title) =
						chapter_label(&label);
				}
				Some(Chapter { key, ..chapter })
			})
			.collect()
	};
	if chapters.is_empty() {
		bail!("Cyrisia lists nothing to read for this series");
	}
	chapters.reverse();
	Ok(chapters)
}

pub fn comic_pages(series: &str, file: &str, reader: &str) -> Result<Vec<Page>> {
	let mut qs = QueryParameters::new();
	qs.push("series", Some(series));
	qs.push("v", Some(file));
	// Pages are only listed for the chapter's own reader page
	let response: ComicPages = Request::get(format!("{BASE_URL}/api/comic/pages?{qs}"))?
		.header("Referer", reader)
		.json_owned()?;
	match response.error.as_deref() {
		None => {}
		Some("source_busy") => bail!("This chapter's host is busy. Try again in a moment."),
		Some("auth_required") => bail!("Cyrisia asks for a sign-in to read this chapter"),
		Some(error) => bail!("Cyrisia couldn't open this chapter: {error}"),
	}
	if response.pages == 0 {
		bail!("Cyrisia has no pages for this chapter");
	}
	// Chapters on other hosts come with their addresses, and the site serves the rest itself
	if response.urls.len() == response.pages && !response.urls.iter().any(String::is_empty) {
		return Ok(response
			.urls
			.into_iter()
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect());
	}
	Ok((0..response.pages)
		.map(|index| Page {
			content: PageContent::url_context(
				format!("{BASE_URL}/api/comic/page?i={index}&{qs}"),
				HashMap::from_iter([("Referer".to_string(), reader.to_string())]),
			),
			..Default::default()
		})
		.collect())
}
