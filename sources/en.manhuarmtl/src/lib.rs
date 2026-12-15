#![no_std]
use aidoku::{
	Chapter, FilterValue, HomeComponent, HomeComponentValue, HomeLayout, Manga, MangaPageResult,
	Page, PageContext, Result, Source, Viewer,
	alloc::{String, Vec, vec},
	imports::net::Request,
	prelude::*,
};
use madara::{Impl, Madara, Params, helpers, home, web::WebReader};

const BASE_URL: &str = "https://manhuarmtl.com";

#[derive(Default)]
struct ManhuaRMTL {
	reader: WebReader,
}

impl Impl for ManhuaRMTL {
	fn new() -> Self {
		Self::default()
	}

	fn get_page_list(&self, params: &Params, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		self.reader
			.pages(format!("{}{}", params.base_url, chapter.key), |url| {
				self.modify_request(params, Request::get(url)?)
			})
	}

	fn get_image_request(
		&self,
		params: &Params,
		url: String,
		context: Option<PageContext>,
	) -> Result<Request> {
		self.reader
			.request(&params.base_url, url, context, RENDER_PAGE, |url| {
				self.modify_request(params, Request::get(url)?)
			})
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			default_viewer: Viewer::Webtoon,
			order_parameter: "sort".into(),
			details_title_selector: ".mrm-hero__title".into(),
			details_cover_selector: ".mrm-hero__cover img".into(),
			details_author_selector: ".author-content a, div.manga-authors > a".into(),
			details_artist_selector: ".artist-content a".into(),
			details_description_selector:
				"div.description-summary div.summary__content, .summary__content, div.summary_content div.manga-excerpt"
					.into(),
			details_tag_selector: ".mrm-chipset--genres a, .mrm-genres__list a, .tags-content a"
				.into(),
			search_page: |page| {
				if page > 1 {
					format!("?pg={page}").into()
				} else {
					"".into()
				}
			},
			search_manga_selector: ".mrm-results__grid .mrm-r-item".into(),
			search_manga_url_selector: ".mrm-r-item__link, .mrm-item__link".into(),
			search_manga_title_selector: ".mrm-r-item__title, .mrm-item__title".into(),
			search_manga_cover_selector: "img".into(),
			next_page_selector: ".mrm-pager__btn[rel=next]".into(),
			..Default::default()
		}
	}

	fn get_search_manga_list(
		&self,
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let req = Self::search_request(params, query, page, filters)?;
		let html = helpers::checked(self.send_request(params, req)?)?.get_html()?;
		Ok(MangaPageResult {
			entries: html
				.select(&params.search_manga_selector)
				.into_iter()
				.flatten()
				.filter_map(|el| self.parse_manga_element(params, el))
				.collect(),
			has_next_page: html.select_first(&params.next_page_selector).is_some(),
		})
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let html = helpers::checked(self.send_request(params, Request::get(&params.base_url)?)?)?
			.get_html()?;
		self.parse_home(params, &html)
	}
}

impl ManhuaRMTL {
	fn search_request(
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<Request> {
		const SORTS: [&str; 14] = [
			"best_match",
			"latest",
			"recent",
			"title_az",
			"title_za",
			"year_new",
			"year_old",
			"rated",
			"views_week",
			"views_month",
			"views_quarter",
			"views_all",
			"bookmarks",
			"top_rated",
		];
		let mut values = Vec::new();
		for filter in filters {
			match filter {
				FilterValue::Sort { id, index, .. } => {
					if let Some(&sort) = SORTS.get(index as usize) {
						values.push(FilterValue::Select {
							id,
							value: sort.into(),
						});
					}
				}
				FilterValue::MultiSelect {
					id,
					included,
					excluded,
				} if id == "genre[]" => {
					values.push(FilterValue::MultiSelect {
						id,
						included,
						excluded: vec![],
					});
					if !excluded.is_empty() {
						values.push(FilterValue::MultiSelect {
							id: "exclude_genre[]".into(),
							included: excluded,
							excluded: vec![],
						});
					}
				}
				FilterValue::Range { id, from, to } => {
					let (min_id, max_id) = match id.as_str() {
						"chapters" => ("min_chapters", "max_chapters"),
						"year" => ("year_from", "year_to"),
						_ => continue,
					};
					if let Some(value) = from {
						values.push(FilterValue::Text {
							id: min_id.into(),
							value: format!("{}", value as i32),
						});
					}
					if let Some(value) = to {
						values.push(FilterValue::Text {
							id: max_id.into(),
							value: format!("{}", value as i32),
						});
					}
				}
				other => values.push(other),
			}
		}
		helpers::get_search_request(params, query, page, values)
	}

	fn parse_home(
		&self,
		params: &Params,
		html: &aidoku::imports::html::Document,
	) -> Result<HomeLayout> {
		let trending: Vec<_> = html
			.select(".mrm-item")
			.into_iter()
			.flatten()
			.filter_map(|el| self.parse_manga_element(params, el))
			.map(Into::into)
			.collect();
		let latest: Vec<_> = html
			.select(".manga-card")
			.into_iter()
			.flatten()
			.filter_map(|item| {
				home::chapter_entry(
					params,
					&item,
					".manga-title a",
					".manga-thumb img",
					".post-on",
				)
			})
			.collect();
		let mut components = Vec::new();
		if !trending.is_empty() {
			components.push(HomeComponent {
				title: Some("Trending".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries: trending,
					listing: None,
				},
			});
		}
		if !latest.is_empty() {
			components.push(HomeComponent {
				title: Some("Latest Manga Updates".into()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					entries: latest,
					page_size: Some(5),
					listing: Some(aidoku::Listing {
						id: "latest".into(),
						name: "Latest Manga Updates".into(),
						..Default::default()
					}),
				},
			});
		}
		if components.is_empty() {
			bail!("No home sections found");
		}
		Ok(HomeLayout { components })
	}
}

register_source!(
	Madara<ManhuaRMTL>,
	Home,
	ListingProvider,
	DeepLinkHandler,
	ImageRequestProvider
);

const RENDER_PAGE: &str = r#"async index => {
	const wrappers = document.querySelectorAll('.reading-content .page-break');
	const page = wrappers.length ? wrappers[index] : document.querySelectorAll('canvas.mrm-v10-canvas, img.wp-manga-chapter-img')[index];
	if (!page) return '';
	page.scrollIntoView({block: 'center'});
	window.dispatchEvent(new Event('scroll'));
	const wait = () => new Promise(resolve => setTimeout(resolve, 150));
	for (let i = 0; i < 80; i++) {
		const image = page.matches('img,canvas') ? page : page.querySelector('canvas, img.wp-manga-chapter-img');
		if (!image || (image.tagName === 'IMG' ? !image.naturalWidth : image.dataset.mrmState !== 'done')) {
			await wait();
			continue;
		}
		await document.fonts.ready;
		await wait();
		const rect = image.getBoundingClientRect();
		if (!rect.width || !rect.height) continue;
		const canvas = document.createElement('canvas');
		canvas.width = image.naturalWidth || image.width;
		canvas.height = image.naturalHeight || image.height;
		const ctx = canvas.getContext('2d');
		ctx.drawImage(image, 0, 0);
		ctx.scale(canvas.width / rect.width, canvas.height / rect.height);
		ctx.textBaseline = 'middle';
		// The translation is a separate layer positioned relative to the entire chapter.
		for (const span of document.querySelectorAll('.ocr-k-dialogue span')) {
			const bounds = span.getBoundingClientRect();
			if (bounds.bottom <= rect.top || bounds.top >= rect.bottom) continue;
			const style = getComputedStyle(span);
			ctx.font = style.fontSize + ' ' + style.fontFamily;
			ctx.fillStyle = style.color;
			ctx.strokeStyle = style.textShadow.match(/rgba?\([^)]+\)/)?.[0] || 'white';
			ctx.lineWidth = parseFloat(style.fontSize) * 0.15;
			const node = span.firstChild;
			if (!node || node.nodeType !== Node.TEXT_NODE) continue;
			const range = document.createRange();
			for (const match of node.data.matchAll(/\S+/g)) {
				range.setStart(node, match.index);
				range.setEnd(node, match.index + match[0].length);
				const box = range.getBoundingClientRect();
				const x = box.left - rect.left, y = box.top - rect.top + box.height / 2;
				ctx.strokeText(match[0], x, y, box.width);
				ctx.fillText(match[0], x, y, box.width);
			}
		}
		return canvas.toDataURL('image/jpeg', 0.94);
	}
	return '';
}"#;

#[cfg(test)]
mod test;
