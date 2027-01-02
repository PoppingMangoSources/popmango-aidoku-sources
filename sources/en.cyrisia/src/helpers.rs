use crate::{
	BASE_URL, epub,
	models::{BLOCKED, ChapterRows, ComicPages, Kind},
	settings,
};
use aidoku::{
	Chapter, ContentRating, HashMap, MangaStatus, Page, PageContent, Result, Viewer,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::{QueryParameters, encode_uri_component},
	imports::{net::Request, std::parse_date_with_options},
	prelude::*,
};

// What a volume's key ends with for the chapter of its pictures
pub const ILLUSTRATIONS: &str = "#illustrations";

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

pub fn book_url(series: &str, file: &str) -> String {
	format!(
		"{BASE_URL}/bibi-bookshelf/{}/{}",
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

#[derive(Debug, Default, PartialEq)]
pub struct Volume {
	pub number: Option<f32>,
	// What comes before the number, such as a part of the series that counts its own volumes
	pub part: String,
	pub title: String,
	pub publisher: Option<String>,
}

impl Volume {
	pub fn name(&self) -> String {
		let Some(number) = self.number else {
			return self.title.clone();
		};
		let number = format!("Volume {number}");
		[self.part.as_str(), &number, &self.title]
			.into_iter()
			.filter(|text| !text.is_empty())
			.collect::<Vec<_>>()
			.join(", ")
	}
}

// "<series> - Volume 04 - Subtitle [Publisher][Store]", with "Vol", "v" and "Book" in places
pub fn volume_label(file: &str, series: &str) -> Volume {
	let name = file.strip_suffix(".epub").unwrap_or(file);
	let (name, notes) = name.split_at(name.find(['[', '{']).unwrap_or(name.len()));
	// The file can spell the series with other capitals, quotes or hyphens
	let letters = |text: &str| fold(text).replace(' ', "");
	let base = letters(series.strip_suffix(" (Light Novel)").unwrap_or(series));
	let start = (1..=name.len())
		.rev()
		.find(|&end| name.is_char_boundary(end) && letters(&name[..end]) == base)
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
		return Volume {
			title: label.into(),
			publisher,
			..Default::default()
		};
	};
	Volume {
		number: Some(number),
		part: before.into(),
		title: after.into(),
		publisher,
	}
}

// The site lists files by name, which puts "Vol 29" before "Volume 01". Numbered volumes come
// first, each part of a series by itself, and then the extras.
pub fn sort_volumes(volumes: &mut [(String, Volume)]) {
	let mut parts = vec![String::new()];
	for (_, volume) in volumes.iter() {
		if volume.number.is_some() && !parts.contains(&volume.part) {
			parts.push(volume.part.clone());
		}
	}
	let place = |volume: &Volume| match volume.number {
		Some(number) => (parts.iter().position(|part| *part == volume.part), number),
		None => (Some(usize::MAX), 0.0),
	};
	// Stable, so the extras stay in the site's order
	volumes.sort_by(|(_, a), (_, b)| {
		let (a, b) = (place(a), place(b));
		a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
	});
}

// Each volume as the chapters its book lists. The app skips chapters that share a volume without
// a chapter number, as duplicates, so their titles name the volume instead.
fn novel_chapters(series: &str, files: Vec<String>) -> Result<Vec<Chapter>> {
	let mut volumes: Vec<(String, Volume)> = files
		.into_iter()
		.map(|file| {
			let volume = volume_label(&file, series);
			(file, volume)
		})
		.collect();
	sort_volumes(&mut volumes);
	let addresses: Vec<(String, String)> = volumes
		.iter()
		.map(|(file, _)| (book_url(series, file), reader_url(series, file)))
		.collect();
	let is_alone = volumes.len() == 1;
	let mut chapters = Vec::new();
	let show_illustrations = settings::show_illustrations();
	for ((file, volume), (sections, is_illustrated)) in
		volumes.into_iter().zip(epub::chapters(&addresses)?)
	{
		let mut name = volume.name();
		if is_alone && name == "Complete" {
			name.clear();
		}
		let chapter = |key: String, title: String| Chapter {
			key,
			title: Some(title),
			scanlators: volume.publisher.clone().map(|publisher| vec![publisher]),
			url: Some(reader_url(series, &file)),
			thumbnail: Some(cover_url(series, &file)),
			..Default::default()
		};
		if sections.is_empty() {
			let title = if name.is_empty() { series.into() } else { name };
			chapters.push(chapter(file.clone(), title));
			continue;
		}
		chapters.extend(sections.into_iter().map(|section| {
			let title = [name.as_str(), &section.title]
				.into_iter()
				.filter(|text| !text.is_empty())
				.collect::<Vec<_>>()
				.join(" - ");
			chapter(
				section.key(&file),
				if title.is_empty() {
					series.into()
				} else {
					title
				},
			)
		}));
		// Last, since pictures give the story away
		if show_illustrations && is_illustrated {
			let title = if name.is_empty() {
				"Illustrations".into()
			} else {
				format!("{name} - Illustrations")
			};
			chapters.push(chapter(format!("{file}{ILLUSTRATIONS}"), title));
		}
	}
	Ok(chapters)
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
		let mut books = Vec::new();
		let mut chapters = Vec::new();
		for volume in html.select("#vol-list .vl").into_iter().flatten() {
			let Some(key) = volume.attr("data-file") else {
				continue;
			};
			if key.ends_with(".epub") {
				books.push(key);
			} else if let Some(label) = volume.select_first(".vt").and_then(|label| label.text()) {
				let (volume_number, chapter_number, title) = chapter_label(&label);
				chapters.push(Chapter {
					url: Some(reader_url(series, &key)),
					key,
					title,
					volume_number,
					chapter_number,
					..Default::default()
				});
			}
		}
		if !books.is_empty() {
			chapters.extend(novel_chapters(series, books)?);
		}
		chapters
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
