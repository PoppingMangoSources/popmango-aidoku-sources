use crate::markdown;
use aidoku::{
	Result,
	alloc::{String, Vec},
	helpers::uri::decode_uri,
	imports::{
		html::Html,
		net::{Request, Response},
	},
	prelude::*,
};
use miniz_oxide::inflate::decompress_to_vec;

// Enough for the file list at the end of any book here
const TAIL: usize = 131_072;
// Text closer together than this comes in one request
const GAP: usize = 65_536;

struct Entry {
	name: String,
	start: usize,
	end: usize,
	size: usize,
	method: usize,
}

// A stretch of the book and where it begins
struct Part {
	start: usize,
	data: Vec<u8>,
}

impl Part {
	fn new(response: &Response) -> Result<Self> {
		if response.status_code() >= 400 {
			bail!("Cyrisia didn't send this volume");
		}
		// Without the header the server sent the whole book
		let start = response
			.get_header("Content-Range")
			.and_then(|range| {
				range
					.strip_prefix("bytes ")?
					.split_once('-')?
					.0
					.parse()
					.ok()
			})
			.unwrap_or_default();
		Ok(Self {
			start,
			data: response.get_data()?,
		})
	}
}

// A little-endian number of two or four bytes
fn number(data: &[u8], at: usize, length: usize) -> Option<usize> {
	Some(
		data.get(at..at + length)?
			.iter()
			.rev()
			.fold(0, |value, &byte| (value << 8) | usize::from(byte)),
	)
}

fn entries(tail: &Part) -> Option<Vec<Entry>> {
	let data = &tail.data;
	let record = data.windows(4).rposition(|bytes| bytes == b"PK\x05\x06")?;
	let directory = number(data, record + 16, 4)?;
	let mut at = directory.checked_sub(tail.start)?;
	let mut entries = Vec::new();
	while data.get(at..at + 4)? == b"PK\x01\x02" {
		let name = number(data, at + 28, 2)?;
		entries.push(Entry {
			name: String::from_utf8_lossy(data.get(at + 46..at + 46 + name)?).into_owned(),
			start: number(data, at + 42, 4)?,
			end: directory,
			size: number(data, at + 20, 4)?,
			method: number(data, at + 10, 2)?,
		});
		at += 46 + name + number(data, at + 30, 2)? + number(data, at + 32, 2)?;
	}
	// Only the file after it says where one ends
	entries.sort_unstable_by_key(|entry| entry.start);
	let starts: Vec<usize> = entries.iter().skip(1).map(|entry| entry.start).collect();
	for (entry, start) in entries.iter_mut().zip(starts) {
		entry.end = start;
	}
	Some(entries)
}

fn read(entry: &Entry, parts: &[Part]) -> Option<String> {
	let data = parts
		.iter()
		.filter(|part| part.start <= entry.start)
		.find_map(|part| {
			part.data
				.get(entry.start - part.start..entry.end - part.start)
		})?;
	let start = 30 + number(data, 26, 2)? + number(data, 28, 2)?;
	let data = data.get(start..start + entry.size)?;
	let data = match entry.method {
		0 => data.into(),
		8 => decompress_to_vec(data).ok()?,
		_ => return None,
	};
	Some(String::from_utf8_lossy(&data).into_owned())
}

// The files of the book in reading order, without its table of contents
fn reading_order(package: &str, folder: &str) -> Option<Vec<String>> {
	let html = Html::parse(package.replace("opf:", "")).ok()?;
	let contents = html
		.select_first("guide reference[type=toc]")
		.and_then(|reference| reference.attr("href"));
	let files: Vec<(String, String)> = html
		.select("manifest item:not([properties~=nav])")?
		.filter_map(|item| Some((item.attr("id")?, item.attr("href")?)))
		.filter(|(_, href)| contents.as_ref() != Some(href))
		.collect();
	Some(
		html.select("spine itemref")?
			.filter_map(|item| {
				let id = item.attr("idref")?;
				let (_, href) = files.iter().find(|(file, _)| *file == id)?;
				Some(format!("{folder}{}", decode_uri(href)))
			})
			.collect(),
	)
}

// A volume is mostly pictures, so only its file list and then its text are downloaded
pub fn text(url: &str, referer: &str) -> Result<String> {
	let response = Request::get(url)?
		.header("Referer", referer)
		.header("Range", &format!("bytes=-{TAIL}"))
		.send()?;
	// The signed address the site redirects to
	let Some(address) = response.get_url() else {
		bail!("Cyrisia didn't say where this volume is");
	};
	let tail = Part::new(&response)?;
	let Some(mut entries) = entries(&tail) else {
		bail!("This volume isn't a readable EPUB");
	};
	entries.retain(|entry| {
		[".opf", ".htm", ".html", ".xhtml"]
			.iter()
			.any(|extension| entry.name.to_ascii_lowercase().ends_with(extension))
	});

	let mut ranges: Vec<(usize, usize)> = Vec::new();
	for entry in &entries {
		match ranges.last_mut() {
			Some((_, end)) if entry.start < *end + GAP => *end = entry.end,
			_ => ranges.push((entry.start, entry.end)),
		}
	}
	let requests = ranges
		.into_iter()
		.map(|(start, end)| {
			Ok(Request::get(&address)?.header("Range", &format!("bytes={start}-{}", end - 1)))
		})
		.collect::<Result<Vec<_>>>()?;
	let parts = Request::send_all(requests)
		.into_iter()
		.map(|response| Part::new(&response?))
		.collect::<Result<Vec<_>>>()?;

	let order = entries
		.iter()
		.find(|entry| entry.name.ends_with(".opf"))
		.and_then(|entry| {
			let folder = entry.name.rfind('/').map_or(0, |index| index + 1);
			reading_order(&read(entry, &parts)?, &entry.name[..folder])
		});
	let Some(order) = order else {
		bail!("This volume has no reading order");
	};
	let mut sections = Vec::new();
	for name in order {
		let Some(entry) = entries.iter().find(|entry| entry.name == name) else {
			continue;
		};
		let Some(page) = read(entry, &parts) else {
			bail!("Part of this volume couldn't be unpacked");
		};
		// HTML parsing would take everything after an empty <title/> as the title
		let body = page
			.find("<body")
			.map_or(page.as_str(), |start| &page[start..]);
		let section = Html::parse(body)?
			.select_first("body")
			.map(|body| markdown::parse(&body))
			.unwrap_or_default();
		if !section.is_empty() {
			sections.push(section);
		}
	}
	Ok(sections.join("\n\n"))
}
