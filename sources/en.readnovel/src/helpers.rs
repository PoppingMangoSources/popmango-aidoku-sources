use crate::{
	BASE_URL,
	models::{NextData, Toc, TocPage},
};
use aidoku::{
	Chapter, Result,
	alloc::{String, Vec},
	imports::{net::Request, std::parse_date_with_options},
	prelude::*,
};
use serde::de::DeserializeOwned;

/// The data every page embeds, and the build id its data route needs.
pub fn next_data<T: DeserializeOwned>(path: &str) -> Result<(T, String)> {
	let response = Request::get(format!("{BASE_URL}{path}"))?.send()?;
	match response.status_code() {
		200 => {}
		404 => bail!("ReadNovel has no page at {path}"),
		status => bail!("The site answered {status}"),
	}
	let json = response
		.get_html()?
		.select_first("script#__NEXT_DATA__")
		.and_then(|script| script.data().or_else(|| script.html()))
		.ok_or_else(|| error!("No page data found at {path}"))?;
	let data = serde_json::from_str::<NextData<T>>(&json)?;
	Ok((data.props.page_props, data.build_id))
}

pub fn date(text: &str) -> Option<i64> {
	parse_date_with_options(text, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")
}

// The text before the label, the number after it and the rest
fn numbered<'a>(text: &'a str, label: &str) -> Option<(&'a str, f32, &'a str)> {
	let start = text.to_ascii_lowercase().find(label)?;
	let rest = &text[start + label.len()..];
	let end = rest
		.find(|c: char| !c.is_ascii_digit() && c != '.')
		.unwrap_or(rest.len());
	let (number, after) = rest.split_at(end);
	Some((
		&text[..start],
		number.trim_end_matches('.').parse().ok()?,
		after,
	))
}

// The site counts its chapters in a row, so "Chapter 2.1: The Devil" can be its third
pub fn chapter_name(chapter: &mut Chapter, text: String) {
	let Some((mut before, number, title)) =
		numbered(&text, "chapter ").or_else(|| numbered(&text, "ch "))
	else {
		chapter.title = Some(text);
		return;
	};
	chapter.chapter_number = Some(number);
	if let Some((start, volume, _)) = numbered(before, "volume ") {
		chapter.volume_number = Some(volume);
		before = start;
	}
	let names: Vec<&str> = [before, title]
		.into_iter()
		.map(|name| name.trim_matches([',', ':', '-', '\u{2013}', ' ']))
		.filter(|name| !name.is_empty())
		.collect();
	chapter.title = (!names.is_empty()).then(|| names.join(": "));
}

pub fn chapters(slug: &str, toc: Toc, build_id: &str) -> Result<Vec<Chapter>> {
	let mut items = toc.items;
	// The data route sends a tenth of the page's size
	let requests = toc
		.ranges
		.iter()
		.skip(1)
		.map(|range| {
			Request::get(format!(
				"{BASE_URL}/_next/data/{build_id}/novel/{slug}.json?page={}",
				range.page
			))
		})
		.collect::<core::result::Result<Vec<_>, _>>()?;
	if !requests.is_empty() {
		for response in Request::send_all(requests) {
			items.extend(response?.get_json_owned::<TocPage>()?.page_props.toc.items);
		}
	}
	Ok(items
		.into_iter()
		.rev()
		.map(|item| {
			let mut chapter = Chapter::from(item);
			chapter.url = Some(format!("{BASE_URL}/chapter/{slug}-{}", chapter.key));
			chapter
		})
		.collect())
}
