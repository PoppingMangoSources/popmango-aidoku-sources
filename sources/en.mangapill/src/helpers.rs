use aidoku::{
	ContentRating, Manga, MangaStatus, Viewer,
	alloc::{String, format},
	imports::html::Element,
};

use crate::BASE_URL;

pub fn path_key(url: &str) -> String {
	let path = url
		.split(['?', '#'])
		.next()
		.unwrap_or(url)
		.strip_prefix(BASE_URL)
		.or_else(|| url.strip_prefix("https://www.mangapill.com"))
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

pub fn non_blank(value: Option<String>) -> Option<String> {
	value.filter(|value| !value.trim().is_empty())
}

pub fn attr(element: &Element, name: &str) -> Option<String> {
	non_blank(element.attr(name))
}

pub fn parse_card(element: &Element) -> Option<Manga> {
	let link = element.select_first("a[href^='/manga/']")?;
	let key = path_key(&attr(&link, "href")?);
	let title = non_blank(
		element
			.select_first("div.line-clamp-2")
			.and_then(|element| element.text()),
	)?;
	let cover = element
		.select_first("img")
		.and_then(|image| attr(&image, "data-src").or_else(|| attr(&image, "src")))
		.map(|url| absolute_url(&url));
	Some(Manga {
		key,
		title,
		cover,
		..Default::default()
	})
}

pub fn parse_status(value: &str) -> MangaStatus {
	let value = value.to_ascii_lowercase();
	if value.contains("publishing") {
		MangaStatus::Ongoing
	} else if value.contains("finished") {
		MangaStatus::Completed
	} else if value.contains("on hiatus") {
		MangaStatus::Hiatus
	} else if value.contains("discontinued") {
		MangaStatus::Cancelled
	} else {
		MangaStatus::Unknown
	}
}

pub fn parse_content_rating(tags: &[String]) -> ContentRating {
	if tags.iter().any(|tag| tag.eq_ignore_ascii_case("hentai")) {
		ContentRating::NSFW
	} else if tags.iter().any(|tag| tag.eq_ignore_ascii_case("ecchi")) {
		ContentRating::Suggestive
	} else {
		ContentRating::Safe
	}
}

pub fn parse_viewer(tags: &[String]) -> Viewer {
	if tags.iter().any(|tag| {
		tag.eq_ignore_ascii_case("manhua")
			|| tag.eq_ignore_ascii_case("manhwa")
			|| tag.eq_ignore_ascii_case("webtoon")
	}) {
		Viewer::Webtoon
	} else {
		Viewer::RightToLeft
	}
}

pub fn parse_number(value: &str) -> Option<f32> {
	let value = value.trim().trim_start_matches('#');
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
