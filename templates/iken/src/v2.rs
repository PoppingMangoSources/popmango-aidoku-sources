use crate::{Params, helpers, markdown, settings};
use aidoku::{
	Chapter, DeepLinkResult, Filter, FilterValue, HomeComponent, HomeComponentValue, HomeLayout,
	Link, Listing, Manga, MangaPageResult, MangaStatus, MultiSelectFilter, Page, PageContent,
	PageContext, Result, Viewer,
	alloc::{String, Vec, string::ToString, vec},
	helpers::uri::{QueryParameters, decode_uri},
	imports::{
		net::{Request, Response},
		std::current_date,
	},
	prelude::*,
};
use chrono::{DateTime, NaiveDateTime};
use core::cell::RefCell;
use serde::{Deserialize, Deserializer, de::DeserializeOwned};

const PAGE_SIZE: usize = 24;
const SORTS: [&str; 4] = ["popular", "newest", "title", "chapters"];

pub type ResignedCache = RefCell<Option<(String, Vec<String>)>>;

#[derive(Deserialize)]
pub(crate) struct V2Manga {
	title: Option<String>,
	slug: Option<String>,
	cover: Option<String>,
	status: Option<String>,
	#[serde(rename = "type")]
	series_type: Option<String>,
	#[serde(default)]
	genres: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct V2MangaDetails {
	title: Option<String>,
	slug: Option<String>,
	cover: Option<String>,
	description: Option<String>,
	author: Option<String>,
	artist: Option<String>,
	status: Option<String>,
	#[serde(rename = "type")]
	series_type: Option<String>,
	#[serde(default)]
	genres: Vec<String>,
	#[serde(default)]
	pub(crate) chapters: Vec<V2Chapter>,
}

#[derive(Deserialize)]
pub(crate) struct V2Chapter {
	id: i64,
	#[serde(deserialize_with = "number")]
	chapter_number: f32,
	title: Option<String>,
	#[serde(default)]
	pub(crate) is_locked: bool,
	released_at: Option<String>,
	created_at: Option<String>,
}

#[derive(Deserialize)]
struct V2Pages {
	#[serde(default)]
	content: Vec<String>,
}

#[derive(Deserialize)]
struct V2Genre {
	title: String,
}

fn number<'de, D: Deserializer<'de>>(deserializer: D) -> core::result::Result<f32, D::Error> {
	#[derive(Deserialize)]
	#[serde(untagged)]
	enum Number {
		Float(f32),
		Text(String),
	}

	match Number::deserialize(deserializer)? {
		Number::Float(value) => Ok(value),
		Number::Text(value) => value.parse().map_err(serde::de::Error::custom),
	}
}

fn api_request(url: &str, referer: &str) -> Result<Request> {
	Ok(Request::get(url)?
		.header("Accept", "application/json")
		.header("Referer", referer)
		.timeout(30.))
}

fn get_response(url: &str, referer: &str) -> Result<Response> {
	helpers::check_response(api_request(url, referer)?.send()?, url)
}

fn get_json<T: DeserializeOwned>(url: &str, referer: &str) -> Result<T> {
	get_response(url, referer)?.get_json_owned()
}

pub(crate) fn upload_url(base_url: &str, path: &str) -> Option<String> {
	let path = path.trim();
	if path.is_empty() {
		return None;
	}
	let resolved = if path.starts_with("http://") || path.starts_with("https://") {
		path.into()
	} else if path.starts_with('/') {
		format!("{base_url}{path}")
	} else {
		format!("{base_url}/uploads/{path}")
	};
	Some(resolved.replace(' ', "%20"))
}

// Covers arrive wrapped in an images.weserv.nl proxy URL around the storage host
pub(crate) fn cover_url(base_url: &str, cover: &str) -> Option<String> {
	let resolved = upload_url(base_url, cover)?;
	let Some(after_scheme) = resolved
		.strip_prefix("https://")
		.or_else(|| resolved.strip_prefix("http://"))
	else {
		return Some(resolved);
	};
	let host = after_scheme.split(['/', '?']).next().unwrap_or_default();
	if host != "images.weserv.nl" {
		return Some(resolved);
	}
	let Some((_, query)) = resolved.split_once('?') else {
		return Some(resolved);
	};
	for pair in query.split('&') {
		if let Some(raw_target) = pair.strip_prefix("url=") {
			let decoded = decode_uri(raw_target);
			let origin = decoded.strip_prefix("ssl:").unwrap_or(&decoded).trim();
			if !origin.is_empty() {
				return Some(
					if origin.starts_with("http://") || origin.starts_with("https://") {
						origin.into()
					} else {
						format!("https://{origin}")
					},
				);
			}
		}
	}
	Some(resolved)
}

pub(crate) fn manga_slug(key: &str) -> Option<String> {
	let cleaned = key
		.split(['?', '#'])
		.next()
		.unwrap_or(key)
		.trim_matches('/');
	let slug = cleaned
		.strip_prefix("manga/")
		.or_else(|| cleaned.strip_prefix("series/"))
		.unwrap_or(cleaned);
	let decoded = decode_uri(slug);
	(!decoded.is_empty() && !decoded.contains('/')).then_some(decoded)
}

fn pasted_series_slug(base_url: &str, query: &str) -> Option<String> {
	let rest = query.trim().strip_prefix(base_url)?;
	let path = rest
		.split(['?', '#'])
		.next()
		.unwrap_or(rest)
		.trim_matches('/');
	let slug = path
		.strip_prefix("manga/")
		.or_else(|| path.strip_prefix("series/"))?;
	let decoded = decode_uri(slug);
	(!decoded.is_empty() && !decoded.contains('/')).then_some(decoded)
}

fn status_of(status: Option<&str>) -> MangaStatus {
	match status.map(str::to_lowercase).as_deref() {
		Some("ongoing" | "coming_soon" | "mass_released") => MangaStatus::Ongoing,
		Some("completed" | "one_shot" | "oneshot") => MangaStatus::Completed,
		Some("hiatus") => MangaStatus::Hiatus,
		Some("cancelled" | "canceled" | "dropped") => MangaStatus::Cancelled,
		_ => MangaStatus::Unknown,
	}
}

fn tags_of(series_type: Option<&str>, genres: &[String]) -> Vec<String> {
	let mut tags: Vec<String> = series_type
		.into_iter()
		.chain(genres.iter().map(String::as_str))
		.map(str::trim)
		.filter(|name| !name.is_empty())
		.map(helpers::tag_name)
		.collect();
	tags = helpers::sorted_tags(tags);
	tags
}

pub(crate) fn chapter_number_str(number: f32) -> String {
	let formatted = format!("{number}");
	formatted
		.strip_suffix(".0")
		.map(String::from)
		.unwrap_or(formatted)
}

pub(crate) fn clean_chapter_title(raw: &str, number: f32) -> Option<String> {
	let trimmed = raw.trim().trim_start_matches('🔒').trim();
	if trimmed.is_empty() {
		return None;
	}
	let stripped = ["chapter ", "ch. ", "ch "]
		.into_iter()
		.find_map(|prefix| {
			trimmed
				.get(..prefix.len())
				.filter(|head| head.eq_ignore_ascii_case(prefix))
				.and_then(|_| trimmed.get(prefix.len()..))
		})
		.map(str::trim)
		.unwrap_or(trimmed);
	if stripped.is_empty() {
		return None;
	}
	let matches_number = stripped
		.split_whitespace()
		.all(|part| part.parse::<f32>().is_ok_and(|n| (n - number).abs() < 1e-4));
	(!matches_number).then(|| trimmed.into())
}

fn parse_timestamp(raw: &str) -> Option<i64> {
	let trimmed = raw.trim();
	if trimmed.is_empty() {
		return None;
	}
	DateTime::parse_from_rfc3339(trimmed)
		.ok()
		.map(|date| date.timestamp())
		.or_else(|| {
			NaiveDateTime::parse_from_str(trimmed.trim_end_matches('Z'), "%Y-%m-%dT%H:%M:%S%.f")
				.ok()
				.map(|date| date.and_utc().timestamp())
		})
}

fn url_path(url: &str) -> &str {
	url.split(['?', '#']).next().unwrap_or(url)
}

// Page links carry an `exp` epoch-seconds query parameter and expire after 30 minutes
pub(crate) fn is_expired_signature(url: &str, now: i64) -> bool {
	let Some((_, query)) = url.split_once('?') else {
		return false;
	};
	let query = query.split('#').next().unwrap_or(query);
	for pair in query.split('&') {
		if let Some(exp) = pair
			.strip_prefix("exp=")
			.and_then(|v| v.parse::<i64>().ok())
		{
			return exp <= now + 15;
		}
	}
	false
}

impl V2Manga {
	pub(crate) fn into_basic_manga(self, base_url: &str) -> Result<Manga> {
		let key = self
			.slug
			.as_deref()
			.and_then(manga_slug)
			.ok_or_else(|| error!("Missing series slug"))?;
		let title = self
			.title
			.as_deref()
			.map(str::trim)
			.filter(|t| !t.is_empty())
			.ok_or_else(|| error!("Missing series title"))?;
		let tags = tags_of(self.series_type.as_deref(), &self.genres);
		Ok(Manga {
			key,
			title: title.into(),
			cover: self.cover.as_deref().and_then(|c| cover_url(base_url, c)),
			status: status_of(self.status.as_deref()),
			content_rating: helpers::content_rating(&tags, false),
			..Default::default()
		})
	}
}

impl V2MangaDetails {
	pub(crate) fn into_basic_manga(self, base_url: &str) -> Result<Manga> {
		V2Manga {
			title: self.title,
			slug: self.slug,
			cover: self.cover,
			status: self.status,
			series_type: self.series_type,
			genres: self.genres,
		}
		.into_basic_manga(base_url)
	}

	pub(crate) fn to_details(&self, base_url: &str) -> Result<Manga> {
		let slug = self
			.slug
			.as_deref()
			.and_then(manga_slug)
			.ok_or_else(|| error!("Missing series slug"))?;
		let title = self
			.title
			.as_deref()
			.map(str::trim)
			.filter(|t| !t.is_empty())
			.ok_or_else(|| error!("Missing series title"))?;
		let tags = tags_of(self.series_type.as_deref(), &self.genres);
		let content_rating = helpers::content_rating(&tags, false);
		Ok(Manga {
			key: slug.clone(),
			title: title.into(),
			cover: self.cover.as_deref().and_then(|c| cover_url(base_url, c)),
			authors: self.author.as_deref().and_then(helpers::names),
			artists: self.artist.as_deref().and_then(helpers::names),
			description: self
				.description
				.as_deref()
				.and_then(|html| markdown::parse(html).ok()),
			url: Some(format!("{base_url}/manga/{slug}")),
			tags: (!tags.is_empty()).then_some(tags),
			status: status_of(self.status.as_deref()),
			content_rating,
			viewer: Viewer::Webtoon,
			..Default::default()
		})
	}
}

impl V2Chapter {
	pub(crate) fn into_chapter(self, base_url: &str, manga_slug: &str) -> Result<Chapter> {
		if self.id <= 0 {
			bail!("Invalid chapter identity");
		}
		let number = chapter_number_str(self.chapter_number);
		let date_uploaded = self
			.released_at
			.as_deref()
			.and_then(parse_timestamp)
			.or_else(|| self.created_at.as_deref().and_then(parse_timestamp));
		Ok(Chapter {
			key: self.id.to_string(),
			title: self
				.title
				.as_deref()
				.and_then(|t| clean_chapter_title(t, self.chapter_number)),
			chapter_number: Some(self.chapter_number),
			date_uploaded,
			url: Some(format!("{base_url}/manga/{manga_slug}/chapter-{number}")),
			locked: self.is_locked,
			..Default::default()
		})
	}
}

fn fetch_details_optional(params: &Params, slug: &str) -> Result<Option<V2MangaDetails>> {
	let url = format!("{}/api/v1/manga/{slug}", params.base_url);
	let referer = format!("{}/manga/{slug}", params.base_url);
	let response = api_request(&url, &referer)?.send()?;
	if response.status_code() == 404 {
		return Ok(None);
	}
	Ok(Some(check_details(response, &url)?))
}

fn check_details(response: Response, url: &str) -> Result<V2MangaDetails> {
	helpers::check_response(response, url)?.get_json_owned()
}

fn resolve_chapter_id(params: &Params, manga_key: &str, chapter_key: &str) -> Result<String> {
	if chapter_key.parse::<i64>().is_ok() {
		return Ok(chapter_key.into());
	}
	let cleaned = chapter_key
		.split(['?', '#'])
		.next()
		.unwrap_or(chapter_key)
		.trim_matches('/');
	let (slug, chapter_seg) = if let Some(rest) = cleaned
		.strip_prefix("manga/")
		.or_else(|| cleaned.strip_prefix("series/"))
	{
		let (s, c) = rest
			.split_once('/')
			.ok_or_else(|| error!("Invalid chapter key"))?;
		(decode_uri(s), c)
	} else {
		let s = manga_slug(manga_key).ok_or_else(|| error!("Invalid series key"))?;
		(s, cleaned)
	};
	let number = chapter_seg
		.strip_prefix("chapter-")
		.unwrap_or(chapter_seg)
		.parse::<f32>()
		.map_err(|_| error!("Invalid chapter key"))?;
	let details =
		fetch_details_optional(params, &slug)?.ok_or_else(|| error!("Series not found"))?;
	details
		.chapters
		.into_iter()
		.find(|c| (c.chapter_number - number).abs() < 1e-4 && c.id > 0)
		.map(|c| c.id.to_string())
		.ok_or_else(|| error!("Chapter not found"))
}

pub trait ImplV2 {
	fn new() -> Self;

	fn params(&self) -> Params;

	fn get_search_manga_list(
		&self,
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		if let Some(slug) = query
			.as_deref()
			.and_then(|q| pasted_series_slug(&params.base_url, q))
			&& let Some(details) = fetch_details_optional(params, &slug)?
		{
			return Ok(MangaPageResult {
				entries: vec![details.into_basic_manga(&params.base_url)?],
				has_next_page: false,
			});
		}

		let offset = (page.max(1) as usize - 1) * PAGE_SIZE;
		let mut qs = QueryParameters::new();
		qs.push_encoded("limit", Some(&PAGE_SIZE.to_string()));
		qs.push_encoded("offset", Some(&offset.to_string()));
		let mut sort = SORTS[0];
		if query.is_some() {
			qs.push("q", query.as_deref());
		}

		for filter in filters {
			match filter {
				FilterValue::Sort { index, .. } => {
					if let Some(&selected) = SORTS.get(index as usize) {
						sort = selected;
					}
				}
				FilterValue::MultiSelect {
					id,
					included,
					excluded,
				} if id == "genres" => {
					for (param, values) in [("genres", included), ("exclude_genres", excluded)] {
						if !values.is_empty() {
							qs.set(param, Some(&values.join(",")));
						}
					}
				}
				FilterValue::Select { id, value } if id == "genre" && !value.is_empty() => {
					qs.set("genres", Some(&value));
				}
				FilterValue::Range { id, from, to } if id == "chapters" => {
					for (param, bound) in [("min_chapters", from), ("max_chapters", to)] {
						if let Some(bound) = bound {
							qs.push_encoded(param, Some(&(bound as i64).to_string()));
						}
					}
				}
				FilterValue::Text { id, value }
					if matches!(id.as_str(), "created_after" | "created_before") =>
				{
					let trimmed = value.trim();
					if !trimmed.is_empty() {
						qs.push(&id, Some(trimmed));
					}
				}
				_ => {}
			}
		}
		qs.push_encoded("sort", Some(sort));

		let url = format!("{}/api/v1/manga?{qs}", params.base_url);
		let response = get_response(&url, &format!("{}/series", params.base_url))?;
		let total = response
			.get_header("X-Total-Count")
			.and_then(|header| header.parse::<usize>().ok());
		let items: Vec<V2Manga> = response.get_json_owned()?;
		let count = items.len();
		Ok(MangaPageResult {
			entries: items
				.into_iter()
				.filter_map(|item| item.into_basic_manga(&params.base_url).ok())
				.collect(),
			has_next_page: total.map_or(count >= PAGE_SIZE, |total| {
				offset + count < total && count > 0
			}),
		})
	}

	fn get_manga_list(
		&self,
		params: &Params,
		listing: Listing,
		page: i32,
	) -> Result<MangaPageResult> {
		let index = SORTS
			.iter()
			.position(|&sort| sort == listing.id)
			.unwrap_or_default() as i32;
		self.get_search_manga_list(
			params,
			None,
			page,
			vec![FilterValue::Sort {
				id: String::new(),
				index,
				ascending: false,
			}],
		)
	}

	fn get_manga_update(
		&self,
		params: &Params,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let slug = manga_slug(&manga.key).ok_or_else(|| error!("Invalid series key"))?;
		let details =
			fetch_details_optional(params, &slug)?.ok_or_else(|| error!("Series not found"))?;
		if needs_details {
			manga.copy_from(details.to_details(&params.base_url)?);
		}
		if needs_chapters {
			let show_locked = settings::show_locked();
			manga.chapters = Some(
				details
					.chapters
					.into_iter()
					.rev()
					.filter(|chapter| show_locked || !chapter.is_locked)
					.map(|chapter| chapter.into_chapter(&params.base_url, &slug))
					.collect::<Result<_>>()?,
			);
		}
		Ok(manga)
	}

	fn get_page_list(&self, params: &Params, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let chapter_id = resolve_chapter_id(params, &manga.key, &chapter.key)?;
		let referer = manga_slug(&manga.key).map_or_else(
			|| format!("{}/", params.base_url),
			|slug| format!("{}/manga/{slug}", params.base_url),
		);
		let url = format!("{}/api/v1/chapters/{chapter_id}", params.base_url);
		let pages: V2Pages = get_json(&url, &referer)?;
		if pages.content.is_empty() {
			bail!("Chapter is locked or has no pages");
		}
		pages
			.content
			.into_iter()
			.map(|path| {
				let Some(resolved) = upload_url(&params.base_url, &path) else {
					bail!("Empty page URL");
				};
				Ok(Page {
					content: PageContent::url(format!("{resolved}#{chapter_id}")),
					..Default::default()
				})
			})
			.collect()
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let sections = [("Popular", "popular"), ("Latest Updates", "newest")];
		let referer = format!("{}/", params.base_url);
		let urls: [String; 2] = sections.map(|(_, sort)| {
			format!(
				"{}/api/v1/manga?limit=20&offset=0&sort={sort}",
				params.base_url
			)
		});
		let requests = [
			api_request(&urls[0], &referer)?,
			api_request(&urls[1], &referer)?,
		];
		let responses = Request::send_all(requests);
		let mut components = Vec::new();
		let mut last_error = None;
		for ((title, sort), (response, url)) in
			sections.into_iter().zip(responses.into_iter().zip(&urls))
		{
			match response
				.map_err(Into::into)
				.and_then(|res| helpers::check_response(res, url))
				.and_then(|res| res.get_json_owned::<Vec<V2Manga>>())
			{
				Ok(items) => {
					let entries: Vec<Link> = items
						.into_iter()
						.filter_map(|item| item.into_basic_manga(&params.base_url).ok())
						.map(Link::from)
						.collect();
					if !entries.is_empty() {
						components.push(HomeComponent {
							title: Some(title.into()),
							subtitle: None,
							value: HomeComponentValue::Scroller {
								entries,
								listing: Some(Listing {
									id: sort.into(),
									name: title.into(),
									..Default::default()
								}),
							},
						});
					}
				}
				Err(err) => last_error = Some(err),
			}
		}
		if components.is_empty()
			&& let Some(err) = last_error
		{
			return Err(err);
		}
		Ok(HomeLayout { components })
	}

	fn get_dynamic_filters(
		&self,
		params: &Params,
		cache: &RefCell<Option<Vec<String>>>,
	) -> Result<Vec<Filter>> {
		if cache.borrow().is_none() {
			let url = format!("{}/api/v1/genres", params.base_url);
			let referer = format!("{}/series", params.base_url);
			let raw: Vec<V2Genre> = get_json(&url, &referer)?;
			let mut genres: Vec<String> = raw
				.into_iter()
				.filter_map(|genre| {
					let title = genre.title.trim();
					(!title.is_empty()).then(|| title.into())
				})
				.collect();
			genres.sort_unstable_by_key(|title| title.to_lowercase());
			genres.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
			*cache.borrow_mut() = Some(genres);
		}
		let options = cache
			.borrow()
			.as_ref()
			.map(|genres| genres.iter().cloned().map(Into::into).collect())
			.unwrap_or_default();
		Ok(vec![
			MultiSelectFilter {
				id: "genres".into(),
				title: Some("Genres".into()),
				is_genre: true,
				can_exclude: true,
				uses_tag_style: true,
				options,
				..Default::default()
			}
			.into(),
		])
	}

	fn get_image_request(
		&self,
		params: &Params,
		resigned: &ResignedCache,
		url: String,
		_context: Option<PageContext>,
	) -> Result<Request> {
		let (clean_url, chapter_id) = url.split_once('#').map_or((url.as_str(), None), |(u, f)| {
			(u, (!f.is_empty()).then_some(f))
		});
		let now = current_date();
		let mut target_url: String = clean_url.into();
		if let Some(chapter_id) = chapter_id
			&& is_expired_signature(clean_url, now)
		{
			let path = url_path(clean_url);
			let cached = resigned.borrow().as_ref().and_then(|(id, urls)| {
				(id == chapter_id)
					.then(|| {
						urls.iter()
							.find(|u| url_path(u) == path && !is_expired_signature(u, now))
							.cloned()
					})
					.flatten()
			});
			if let Some(fresh) = cached {
				target_url = fresh;
			} else {
				let refresh_url = format!("{}/api/v1/chapters/{chapter_id}", params.base_url);
				let referer = format!("{}/", params.base_url);
				let pages: V2Pages = get_json(&refresh_url, &referer)?;
				let urls: Vec<String> = pages
					.content
					.into_iter()
					.filter_map(|p| upload_url(&params.base_url, &p))
					.collect();
				let fresh = urls
					.iter()
					.find(|u| url_path(u) == path)
					.cloned()
					.ok_or_else(|| error!("Page not found in chapter"))?;
				*resigned.borrow_mut() = Some((chapter_id.into(), urls));
				target_url = fresh;
			}
		}
		Ok(Request::get(target_url)?.header("Referer", &format!("{}/", params.base_url)))
	}

	fn handle_deep_link(&self, params: &Params, url: String) -> Result<Option<DeepLinkResult>> {
		let Some(rest) = url.strip_prefix(params.base_url.as_ref()) else {
			return Ok(None);
		};
		let path = rest
			.split(['?', '#'])
			.next()
			.unwrap_or(rest)
			.trim_matches('/');
		let mut parts = path.split('/');
		match (parts.next(), parts.next(), parts.next(), parts.next()) {
			(Some("manga" | "series"), Some(raw_slug), None, None) if !raw_slug.is_empty() => {
				Ok(Some(DeepLinkResult::Manga {
					key: decode_uri(raw_slug),
				}))
			}
			(Some("manga" | "series"), Some(raw_slug), Some(chapter_seg), None)
				if !raw_slug.is_empty() =>
			{
				let Some(number) = chapter_seg
					.strip_prefix("chapter-")
					.and_then(|num| num.parse::<f32>().ok())
				else {
					return Ok(None);
				};
				let slug = decode_uri(raw_slug);
				let Some(details) = fetch_details_optional(params, &slug)? else {
					return Ok(None);
				};
				Ok(details
					.chapters
					.into_iter()
					.find(|c| (c.chapter_number - number).abs() < 1e-4 && c.id > 0)
					.map(|c| DeepLinkResult::Chapter {
						manga_key: slug,
						key: c.id.to_string(),
					}))
			}
			_ => Ok(None),
		}
	}
}
