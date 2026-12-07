use aidoku::{
	ContentRating, Manga, MangaPageResult, MangaStatus, Viewer,
	alloc::{String, Vec, format},
	imports::html::{Document, Element},
};

use crate::BASE_URL;

pub fn non_blank(value: Option<String>) -> Option<String> {
	value.filter(|value| !value.trim().is_empty())
}

pub fn attr(element: &Element, name: &str) -> Option<String> {
	non_blank(element.attr(name))
}

pub fn path_key(url: &str) -> String {
	let path = url
		.split(['?', '#'])
		.next()
		.unwrap_or(url)
		.strip_prefix(BASE_URL)
		.or_else(|| url.strip_prefix("https://www.mangakatana.com"))
		.unwrap_or(url)
		.trim_end_matches('/');
	if path.starts_with('/') {
		path.into()
	} else {
		format!("/{path}")
	}
}

pub fn absolute_url(path: &str) -> String {
	if path.starts_with("http://") || path.starts_with("https://") {
		path.into()
	} else if path.starts_with("//") {
		format!("https:{path}")
	} else if path.starts_with('/') {
		format!("{BASE_URL}{path}")
	} else {
		format!("{BASE_URL}/{path}")
	}
}

pub fn parse_card(element: &Element) -> Option<Manga> {
	let link = element
		.select_first("div.text > h3 > a")
		.or_else(|| element.select_first("h3.title > a"))?;
	let href = attr(&link, "abs:href").or_else(|| attr(&link, "href"))?;
	let title = non_blank(link.own_text().or_else(|| link.text()))?;
	let cover = element.select_first("img").and_then(|image| {
		attr(&image, "abs:src")
			.or_else(|| attr(&image, "src"))
			.or_else(|| attr(&image, "lazy-src"))
			.map(|url| absolute_url(&url))
	});
	Some(Manga {
		key: path_key(&href),
		title,
		cover,
		..Default::default()
	})
}

pub fn parse_list(document: &Document) -> MangaPageResult {
	let entries = document
		.select("#book_list > .item")
		.map(|elements| {
			elements
				.filter_map(|element| parse_card(&element))
				.collect()
		})
		.unwrap_or_default();
	MangaPageResult {
		entries,
		has_next_page: document.select_first("a.next.page-numbers").is_some(),
	}
}

pub fn parse_number(value: &str) -> Option<f32> {
	let lower = value.to_ascii_lowercase();
	for marker in ["chapter", "ch. ", "ch.", "ch "] {
		if let Some(index) = lower.find(marker)
			&& let Some(number) = parse_first_number(&value[index + marker.len()..])
		{
			return Some(number);
		}
	}
	parse_first_number(value)
}

fn parse_first_number(value: &str) -> Option<f32> {
	let mut number = String::new();
	let mut decimal = false;
	for character in value.chars() {
		if character.is_ascii_digit() {
			number.push(character);
		} else if character == '.' && !decimal && !number.is_empty() {
			decimal = true;
			number.push(character);
		} else if !number.is_empty() {
			break;
		}
	}
	if number.is_empty() {
		None
	} else {
		number.parse().ok()
	}
}

pub fn parse_status(value: &str) -> MangaStatus {
	let value = value.to_ascii_lowercase();
	if value.contains("ongoing") {
		MangaStatus::Ongoing
	} else if value.contains("completed") {
		MangaStatus::Completed
	} else if value.contains("cancelled") || value.contains("canceled") {
		MangaStatus::Cancelled
	} else {
		MangaStatus::Unknown
	}
}

pub fn parse_content_rating(tags: &[String]) -> ContentRating {
	if tags.iter().any(|tag| {
		matches!(
			tag.to_ascii_lowercase().as_str(),
			"adult" | "erotica" | "sexual violence"
		)
	}) {
		ContentRating::NSFW
	} else if tags
		.iter()
		.any(|tag| matches!(tag.to_ascii_lowercase().as_str(), "ecchi" | "gore"))
	{
		ContentRating::Suggestive
	} else {
		ContentRating::Safe
	}
}

pub fn parse_viewer(tags: &[String]) -> Viewer {
	if tags.iter().any(|tag| {
		matches!(
			tag.to_ascii_lowercase().as_str(),
			"manhua" | "manhwa" | "webtoon"
		)
	}) {
		Viewer::Webtoon
	} else {
		Viewer::RightToLeft
	}
}

pub fn collect_text(document: &Document, selector: &str) -> Option<Vec<String>> {
	let values: Vec<String> = document
		.select(selector)?
		.filter_map(|element| non_blank(element.text()))
		.collect();
	if values.is_empty() {
		None
	} else {
		Some(values)
	}
}

fn array_name(script: &str) -> Option<String> {
	for marker in ["data-src',", "data-src\","] {
		if let Some(index) = script.find(marker) {
			let name: String = script[index + marker.len()..]
				.trim_start()
				.chars()
				.take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
				.collect();
			if !name.is_empty() {
				return Some(name);
			}
		}
	}
	None
}

pub fn page_urls(script: &str) -> Vec<String> {
	let Some(name) = array_name(script) else {
		return Vec::new();
	};
	let Some(start) = script.find(&format!("var {name}")) else {
		return Vec::new();
	};
	let Some(open) = script[start..].find('[').map(|index| start + index + 1) else {
		return Vec::new();
	};
	let Some(close) = script[open..].find(']').map(|index| open + index) else {
		return Vec::new();
	};
	let mut values = Vec::new();
	let mut rest = &script[open..close];
	while let Some(start) = rest.find('\'') {
		rest = &rest[start + 1..];
		let Some(end) = rest.find('\'') else {
			break;
		};
		if !rest[..end].is_empty() {
			values.push(rest[..end].into());
		}
		rest = &rest[end + 1..];
	}
	values
}
