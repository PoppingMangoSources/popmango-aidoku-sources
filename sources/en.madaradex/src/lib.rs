#![no_std]
use aidoku::{
	Chapter, FilterValue, HomeComponent, HomeComponentValue, HomeLayout, Listing, Manga,
	MangaPageResult, Page, PageContext, Result, Source, Viewer,
	alloc::{String, Vec, vec},
	helpers::uri::QueryParameters,
	imports::net::Request,
	prelude::*,
};
use madara::{Impl, Madara, Params, helpers, home, web::WebReader};

const BASE_URL: &str = "https://madaradex.org";

#[derive(Default)]
struct MadaraDex {
	reader: WebReader,
}

impl Impl for MadaraDex {
	fn new() -> Self {
		Self::default()
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "title".into(),
			use_new_chapter_endpoint: true,
			chapter_page_parameter: "mdxr_chapter_page".into(),
			default_viewer: Viewer::Webtoon,
			search_manga_url_selector: "h3 a".into(),
			search_manga_title_selector: "h3 a".into(),
			details_title_selector: "#mdxr-series-title".into(),
			details_cover_selector: ".mdxr-series-cover img".into(),
			details_tag_selector:
				".mdxr-detail-term[href*='/genre/'], [data-term-group=tags] a.mdxr-detail-term"
					.into(),
			details_author_selector: "[data-detail-field=author] a".into(),
			details_artist_selector: "[data-detail-field=artist] a".into(),
			details_status_selector: ".mdxr-series-status".into(),
			details_type_selector: ".mdxr-type-badge".into(),
			details_description_selector: "#mdxr-summary-text".into(),
			chapter_title_selector: ".mdxr-chapter-name".into(),
			chapter_date_selector: ".chapter-release-date".into(),
			..Default::default()
		}
	}

	fn modify_request(&self, _params: &Params, request: Request) -> Result<Request> {
		Ok(request.header("Cookie", "mdxr_age_v1=1"))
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

	fn get_manga_content_rating(
		&self,
		html: &aidoku::imports::html::Document,
		_manga: &Manga,
	) -> aidoku::ContentRating {
		if html
			.select_first(".mdxr-series-cover .mdxr-age-badge")
			.is_some()
		{
			aidoku::ContentRating::NSFW
		} else {
			aidoku::ContentRating::Unknown
		}
	}

	fn get_manga_list(
		&self,
		params: &Params,
		listing: Listing,
		page: i32,
	) -> Result<MangaPageResult> {
		let index = match listing.id.as_str() {
			"latest" => 0,
			"new" => 1,
			"popular" => 4,
			_ => bail!("Unknown listing"),
		};
		self.get_search_manga_list(
			params,
			None,
			page,
			vec![FilterValue::Sort {
				id: "order".into(),
				index,
				ascending: false,
			}],
		)
	}

	fn get_search_manga_list(
		&self,
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		const SORTS: [&str; 10] = [
			"latest",
			"new",
			"oldest",
			"popular_day",
			"popular",
			"popular_month",
			"views",
			"rating",
			"az",
			"za",
		];
		let mut qs = QueryParameters::new();
		qs.push_encoded("mdxr_index", Some("1"));
		if query.is_some() {
			qs.push("q", query.as_deref());
		}
		if page > 1 {
			qs.push_encoded("mdxr_page", Some(&format!("{page}")));
		}
		for filter in filters {
			match filter {
				FilterValue::Sort { id, index, .. } => {
					if let Some(sort) = SORTS.get(index as usize) {
						qs.push_encoded(&id, Some(sort));
					}
				}
				FilterValue::Text { id, value } | FilterValue::Select { id, value }
					if !value.is_empty() =>
				{
					qs.push(&id, Some(&value))
				}
				FilterValue::Range { id, from, to } => {
					let (min_id, max_id) = match id.as_str() {
						"year" => ("year_min", "year_max"),
						"views" => ("views_min", "views_max"),
						"chapters" => ("chapters_min", "chapters_max"),
						_ => continue,
					};
					if let Some(value) = from {
						qs.push_encoded(min_id, Some(&format!("{}", value as i32)));
					}
					if let Some(value) = to {
						qs.push_encoded(max_id, Some(&format!("{}", value as i32)));
					}
				}
				FilterValue::MultiSelect {
					included, excluded, ..
				} => {
					for (values, state) in [(included, "include"), (excluded, "exclude")] {
						for genre in values {
							qs.push(&format!("genre_state[{genre}]"), Some(state));
						}
					}
				}
				_ => {}
			}
		}
		let html = helpers::checked(self.send_request(
			params,
			Request::get(format!("{}/all/?{qs}", params.base_url))?,
		)?)?
		.get_html()?;
		Ok(MangaPageResult {
			entries: html
				.select(".mdxr-index-grid .mdxr-card")
				.into_iter()
				.flatten()
				.filter_map(|el| self.parse_manga_element(params, el))
				.collect(),
			has_next_page: html
				.select_first(".mdxr-index-page-actions a[rel=next]")
				.is_some(),
		})
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let html = helpers::checked(self.send_request(params, Request::get(&params.base_url)?)?)?
			.get_html()?;
		let mut components = Vec::new();
		for (title, id, selector) in [
			("Popular This Week", "popular", ".mdxr-popular .mdxr-card"),
			("New on MadaraDex", "new", ".mdxr-new .mdxr-card"),
		] {
			let entries: Vec<_> = html
				.select(selector)
				.into_iter()
				.flatten()
				.filter_map(|item| home::card(params, &item, "h3 a", "img"))
				.map(Into::into)
				.collect();
			if !entries.is_empty() {
				components.push(HomeComponent {
					title: Some(title.into()),
					subtitle: None,
					value: HomeComponentValue::Scroller {
						entries,
						listing: Some(Listing {
							id: id.into(),
							name: title.into(),
							..Default::default()
						}),
					},
				});
			}
		}
		let entries: Vec<_> = html
			.select(".mdxr-shelf .mdxr-card")
			.into_iter()
			.flatten()
			.filter_map(|item| {
				let manga = home::card(params, &item, "h3 a", "img")?;
				let link = item.select_first(".mdxr-chapter-button")?;
				let title = link.select_first(".mdxr-chapter-shortcut-name")?.text()?;
				let chapter_number = helpers::find_first_f32(&title);
				Some(aidoku::MangaWithChapter {
					manga,
					chapter: Chapter {
						key: link
							.attr("abs:href")?
							.strip_prefix(&*params.base_url)?
							.into(),
						title: helpers::chapter_title(title, chapter_number),
						chapter_number,
						date_uploaded: link
							.select_first("time")
							.and_then(|time| time.attr("data-release-at"))
							.and_then(|v| v.parse().ok()),
						..Default::default()
					},
				})
			})
			.collect();
		if !entries.is_empty() {
			components.push(HomeComponent {
				title: Some("Latest Updates".into()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					entries,
					page_size: Some(5),
					listing: Some(Listing {
						id: "latest".into(),
						name: "Latest Updates".into(),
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
	Madara<MadaraDex>,
	Home,
	ListingProvider,
	DeepLinkHandler,
	ImageRequestProvider
);

const RENDER_PAGE: &str = r#"async index => {
	const pages = document.querySelectorAll('.mdxr-reader-page, .reading-content .page-break');
	const page = pages.length ? pages[index] : document.querySelectorAll('img.wp-manga-chapter-img')[index];
	if (!page) return '';
	const target = page.matches('img[data-mdx-reader-page]') ? page : page.querySelector('img[data-mdx-reader-page]');
	if (target) target.dispatchEvent(new Event('mdxr:page-focus', { bubbles: true }));
	for (let i = 0; i < 300; i++) {
		const retry = document.querySelector('.mdx-image-verification--active .mdx-image-verification__card > button');
		if (retry && !retry.hidden) {
			const msg = document.querySelector('#mdx-verification-message')?.textContent?.trim();
			throw new Error(msg || 'Chapter verification failed on MadaraDex');
		}
		const image = page.matches('img') ? page : page.querySelector('img.wp-manga-chapter-img');
		const src = image?.currentSrc || image?.getAttribute('src') || '';
		if (/^(https:|data:image\/)/.test(src)) return src;
		if (src.startsWith('blob:')) {
			const blob = window.__aidokuBlobs?.get(src) || await (await fetch(src)).blob();
			window.__aidokuBlobs?.delete(src);
			return await new Promise((resolve, reject) => {
				const reader = new FileReader();
				reader.onload = () => resolve(String(reader.result || ''));
				reader.onerror = () => reject(new Error('Failed to read page image'));
				reader.readAsDataURL(blob);
			});
		}
		const canvas = page.matches('canvas') ? page : page.querySelector('canvas');
		if (canvas?.width > 1 && canvas.height > 1 && !(canvas.width === 300 && canvas.height === 150)) {
			return canvas.toDataURL('image/jpeg', 0.9);
		}
		await new Promise(resolve => setTimeout(resolve, 60));
	}
	const msg = document.querySelector('#mdx-verification-message')?.textContent?.trim() || '';
	throw new Error(msg ? `Verification did not complete: ${msg}` : `Page ${index + 1} did not load`);
}"#;

#[cfg(test)]
mod test;
