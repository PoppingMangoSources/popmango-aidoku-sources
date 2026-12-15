#![no_std]
use aidoku::{
	Chapter, FilterValue, HomeComponent, HomeComponentValue, HomeLayout, Manga, MangaPageResult,
	Page, PageContext, Result, Source, Viewer,
	alloc::{String, Vec, collections::BTreeSet},
	imports::{net::Request, std::send_partial_result},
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

	fn get_manga_update(
		&self,
		params: &Params,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let url = format!("{}{}", params.base_url, manga.key);
		let mut html =
			helpers::checked(self.send_request(params, Request::get(&url)?)?)?.get_html()?;
		if needs_details {
			self.apply_manga_details(params, &mut manga, &html, &url);
		}
		if !needs_chapters {
			return Ok(manga);
		}

		let mut chapters = Vec::new();
		let mut seen = BTreeSet::new();
		let show_locked = madara::settings::show_locked();
		loop {
			if html.select_first("#mdxr-chapters").is_none() {
				bail!("MadaraDex did not return the chapter list");
			}
			let before = seen.len();
			for row in html
				.select(&params.chapter_selector)
				.ok_or(error!("Invalid chapter selector"))?
			{
				let chapter = self
					.parse_chapter_element(params, row)
					.ok_or(error!("Incomplete MadaraDex chapter"))?;
				if seen.insert(chapter.key.clone()) && (show_locked || !chapter.locked) {
					chapters.push(chapter);
				}
			}
			let next = html
				.select_first(".mdxr-chapter-toolbar a[rel=next]")
				.and_then(|a| a.attr("abs:href"));
			if seen.len() == before && (before > 0 || next.is_some()) {
				bail!("MadaraDex returned an empty or repeated chapter page");
			}
			let Some(next) = next else { break };
			let next = next.split('#').next().unwrap_or_default();
			if !next.starts_with(&url) || !next.contains("mdxr_chapter_page=") {
				bail!("Invalid MadaraDex chapter page");
			}
			if needs_details && before == 0 {
				send_partial_result(&manga);
			}
			html = helpers::checked(self.send_request(params, Request::get(next)?)?)?.get_html()?;
		}
		manga.chapters = Some(chapters);
		Ok(manga)
	}

	fn get_page_list(&self, params: &Params, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		self.reader
			.pages(format!("{}{}", params.base_url, chapter.key))
	}

	fn get_image_request(
		&self,
		params: &Params,
		url: String,
		context: Option<PageContext>,
	) -> Result<Request> {
		self.reader
			.request(&params.base_url, url, context, RENDER_PAGE)
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "title".into(),
			default_viewer: Viewer::Webtoon,
			search_manga_url_selector: "h3 a".into(),
			search_manga_title_selector: "h3 a".into(),
			details_title_selector: "#mdxr-series-title".into(),
			details_cover_selector: ".mdxr-series-cover img".into(),
			details_tag_selector: ".mdxr-detail-term[href*='/genre/']".into(),
			details_author_selector: "[data-detail-field=author] a".into(),
			details_artist_selector: "[data-detail-field=artist] a".into(),
			details_status_selector: ".mdxr-series-status".into(),
			details_description_selector: "#mdxr-summary-text".into(),
			chapter_title_selector: ".mdxr-chapter-name".into(),
			chapter_date_selector: ".chapter-release-date".into(),
			..Default::default()
		}
	}

	fn get_manga_status(&self, status: &str) -> aidoku::MangaStatus {
		use aidoku::MangaStatus;
		match status {
			"Ongoing" => MangaStatus::Ongoing,
			"Completed" => MangaStatus::Completed,
			"On Hold" => MangaStatus::Hiatus,
			"Canceled" => MangaStatus::Cancelled,
			_ => MangaStatus::Unknown,
		}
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

	fn get_search_manga_list(
		&self,
		params: &Params,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		use aidoku::helpers::uri::QueryParameters;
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
		qs.push("mdxr_index", Some("1"));
		if query.is_some() {
			qs.push("q", query.as_deref());
		}
		if page > 1 {
			qs.push("mdxr_page", Some(&format!("{page}")));
		}
		for filter in filters {
			match filter {
				FilterValue::Sort { id, index, .. } => {
					if let Some(sort) = SORTS.get(index as usize) {
						qs.push(&id, Some(sort));
					}
				}
				FilterValue::Text { id, value } | FilterValue::Select { id, value }
					if !value.is_empty() =>
				{
					qs.push(&id, Some(&value))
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
		for (title, selector) in [
			("Popular This Week", ".mdxr-popular .mdxr-card"),
			("New on MadaraDex", ".mdxr-new .mdxr-card"),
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
						listing: None,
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
					listing: None,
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
	const page = document.querySelectorAll('.mdxr-reader-page')[index];
	page.scrollIntoView({block: 'center'});
	for (let i = 0; i < 80; i++) {
		const image = page.querySelector('img.wp-manga-chapter-img');
		if (image?.naturalWidth > 1 && /^(https:|data:image\/)/.test(image.currentSrc)) return image.currentSrc;
		const canvas = page.querySelector('canvas');
		if (canvas?.width > 1 && canvas.height > 1 && !(canvas.width === 300 && canvas.height === 150)) return canvas.toDataURL('image/jpeg', 0.95);
		if (image?.naturalWidth > 1 && image.currentSrc.startsWith('blob:')) {
			const copy = document.createElement('canvas');
			copy.width = image.naturalWidth;
			copy.height = image.naturalHeight;
			copy.getContext('2d').drawImage(image, 0, 0);
			return copy.toDataURL('image/jpeg', 0.95);
		}
		await new Promise(resolve => setTimeout(resolve, 150));
	}
	return '';
}"#;

#[cfg(test)]
mod test;
