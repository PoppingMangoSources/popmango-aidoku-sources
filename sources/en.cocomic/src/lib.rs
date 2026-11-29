#![no_std]
mod helpers;
#[cfg(test)]
mod test;

use aidoku::{
	Chapter, ContentRating, DeepLinkResult, Filter, HomeComponent, HomeComponentValue, HomeLayout,
	Link, Listing, Manga, MangaPageResult, MultiSelectFilter, Page, PageContent, PageContext,
	Result, Source, Viewer,
	alloc::{String, Vec, format, vec},
	imports::{
		html::{Document, Element},
		net::{Request, TimeUnit, set_rate_limit},
	},
	prelude::*,
};
use helpers::{
	BASE_URL, card_manga, hero_entries, image_url, is_valid_genre, listing, listing_date,
	parse_manga_chapter_path, swimlane_latest, swimlane_manga,
};
use madara::{
	Impl, LoadMoreStrategy, Madara, Params, helpers as madara_helpers, settings as madara_settings,
};

struct Cocomic;

impl Impl for Cocomic {
	fn new() -> Self {
		set_rate_limit(1, 2, TimeUnit::Seconds);
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			use_new_chapter_endpoint: true,
			use_load_more_request: LoadMoreStrategy::Never,
			default_viewer: Viewer::Webtoon,
			genre_endpoint: "/?s=&post_type=wp-manga".into(),
			details_title_selector: "h1.asura-series-title".into(),
			details_cover_selector: "img.asura-poster-img".into(),
			details_author_selector: ".asura-chip-author .author-name-text".into(),
			details_artist_selector:
				".asura-chip:has(.chip-label:containsOwn(Artist)) .chip-val, .artist-content > a"
					.into(),
			details_description_selector: ".asura-synopsis-content".into(),
			details_tag_selector: "a.asura-genre-tag".into(),
			details_status_selector: ".asura-badge-status".into(),
			details_type_selector: ".asura-hero-badge-type".into(),
			chapter_selector: "li.wp-manga-chapter".into(),
			..Default::default()
		}
	}

	fn modify_request(&self, _params: &Params, request: Request) -> Result<Request> {
		Ok(request
			.header("Referer", &format!("{BASE_URL}/"))
			.header("Cookie", "wpmanga-adault=1"))
	}

	fn get_manga_tags(&self, params: &Params, html: &Document) -> Option<Vec<String>> {
		let mut tags: Vec<_> = html
			.select(&params.details_tag_selector)?
			.filter_map(|el| el.text())
			.filter(|tag| is_valid_genre(tag))
			.collect();
		tags.sort_unstable();
		tags.dedup();
		(!tags.is_empty()).then_some(tags)
	}

	fn parse_chapter_element(&self, params: &Params, element: Element) -> Option<Chapter> {
		let locked = madara_helpers::chapter_locked(params, &element);
		let url_element = element.select_first(&params.chapter_url_selector)?;
		let href = url_element
			.attr("abs:href")
			.or_else(|| url_element.attr("href"))?;
		let (_, Some(ch_path)) = parse_manga_chapter_path(&href)? else {
			return None;
		};
		let title_element = if params.chapter_title_selector == params.chapter_url_selector {
			url_element
		} else {
			element.select_first(&params.chapter_title_selector)?
		};
		let title_text = title_element.text()?;
		let chapter_number = madara_helpers::find_first_f32(&title_text);
		let date_uploaded = element
			.select_first(&params.chapter_date_selector)
			.and_then(|el| {
				el.select_first(".c-new-tag")
					.and_then(|tag| tag.attr("title"))
					.or_else(|| el.text())
			})
			.map(|date| {
				listing_date(&date)
					.unwrap_or_else(|| madara_helpers::parse_chapter_date(params, &date))
			});
		let url = format!("{BASE_URL}{ch_path}");
		let key = ch_path;
		Some(Chapter {
			key,
			title: madara_helpers::chapter_title(title_text, chapter_number),
			chapter_number,
			date_uploaded,
			locked,
			url: Some(url),
			..Default::default()
		})
	}

	fn get_manga_content_rating(&self, _html: &Document, manga: &Manga) -> ContentRating {
		let Some(ref tags) = manga.tags else {
			return ContentRating::Safe;
		};
		let mut suggestive = false;
		for tag in tags {
			match tag.to_ascii_lowercase().as_str() {
				"18" | "18+" | "adult" | "hentai" | "pornographic" | "smut" => {
					return ContentRating::NSFW;
				}
				"ecchi" | "mature" | "soft yaoi" | "soft yuri" | "yaoi" | "yaoibl" | "yuri" => {
					suggestive = true;
				}
				_ => {}
			}
		}
		if suggestive {
			ContentRating::Suggestive
		} else {
			ContentRating::Safe
		}
	}

	fn get_dynamic_filters(&self, params: &Params) -> Result<Vec<Filter>> {
		let request = Request::get(format!("{}{}", params.base_url, params.genre_endpoint))?;
		let html = madara_helpers::get_html(self.modify_request(params, request)?)?;
		let mut pairs: Vec<(String, String)> = html
			.select("input[name]")
			.into_iter()
			.flatten()
			.filter_map(|input| {
				if input.attr("name").as_deref() != Some("genre[]") {
					return None;
				}
				let id = input.attr("value").filter(|id| !id.is_empty())?;
				let input_id = input.attr("id")?;
				let label = html
					.select_first(format!("label[for='{input_id}']"))?
					.text()?;
				let label = label.trim_end_matches([',', ' ']);
				is_valid_genre(label).then(|| (label.into(), id))
			})
			.collect();
		pairs.sort_unstable();
		pairs.dedup();
		let (options, ids): (Vec<_>, Vec<_>) = pairs
			.into_iter()
			.map(|(opt, id)| (opt.into(), id.into()))
			.unzip();
		Ok(vec![
			MultiSelectFilter {
				id: "genre[]".into(),
				title: Some("Genres".into()),
				is_genre: true,
				can_exclude: false,
				uses_tag_style: true,
				options,
				ids: Some(ids),
				..Default::default()
			}
			.into(),
		])
	}

	fn get_page_list(&self, params: &Params, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let url = madara_helpers::reader_url(params, &chapter.key);
		let html = madara_helpers::get_html(self.modify_request(params, Request::get(&url)?)?)?;
		let mut context = PageContext::new();
		context.insert("Referer".into(), format!("{BASE_URL}/"));
		let pages: Vec<Page> = html
			.select(
				".asura-stream-images img, .reading-content .page-break img, .reading-content img.wp-manga-chapter-img",
			)
			.into_iter()
			.flatten()
			.map(|img| {
				let src = image_url(&img).ok_or(error!("Missing reader page URL"))?;
				Ok(Page {
					content: PageContent::url_context(src, context.clone()),
					..Default::default()
				})
			})
			.collect::<Result<_>>()?;
		if !pages.is_empty() {
			return Ok(pages);
		}
		if html
			.select_first(".asura-chapters-card, h1.asura-series-title")
			.is_some()
		{
			bail!("This chapter's pages are unavailable on Cocomic");
		}
		bail!("No pages found");
	}

	fn handle_deep_link(&self, _params: &Params, url: String) -> Result<Option<DeepLinkResult>> {
		let Some((manga_key, chapter_key)) = parse_manga_chapter_path(&url) else {
			return Ok(None);
		};
		Ok(Some(match chapter_key {
			Some(key) => DeepLinkResult::Chapter { manga_key, key },
			None => DeepLinkResult::Manga { key: manga_key },
		}))
	}

	fn get_manga_list(
		&self,
		params: &Params,
		listing: Listing,
		page: i32,
	) -> Result<MangaPageResult> {
		let order = match listing.id.as_str() {
			"trending" | "latest" | "views" | "new-manga" | "rating" => listing.id.as_str(),
			_ => "latest",
		};
		let url = if page <= 1 {
			format!("{BASE_URL}/manga/?m_orderby={order}")
		} else {
			format!("{BASE_URL}/manga/page/{page}/?m_orderby={order}")
		};
		let html = madara_helpers::get_html(self.modify_request(params, Request::get(&url)?)?)?;
		let entries = html
			.select("article.asura-card, .c-tabs-item__content")
			.into_iter()
			.flatten()
			.filter_map(|card| card_manga(&card))
			.collect();
		let has_next_page = html
			.select_first(".asura-pagination a.next, a.next.page-numbers, a.nextpostslink")
			.is_some();
		Ok(MangaPageResult {
			entries,
			has_next_page,
		})
	}

	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let home = madara_helpers::get_html(self.modify_request(params, Request::get(BASE_URL)?)?)?;
		let show_locked = madara_settings::show_locked();

		let mut components = Vec::new();

		let featured = hero_entries(&home);
		if !featured.is_empty() {
			components.push(HomeComponent {
				title: Some("Trending".into()),
				subtitle: None,
				value: HomeComponentValue::BigScroller {
					entries: featured,
					auto_scroll_interval: Some(6.0),
				},
			});
		}

		let trending_now: Vec<Link> = swimlane_manga(&home, "Trending Now")
			.into_iter()
			.map(Into::into)
			.collect();
		if !trending_now.is_empty() {
			components.push(HomeComponent {
				title: Some("Trending Now".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries: trending_now,
					listing: Some(listing("trending", "Trending Now")),
				},
			});
		}

		let latest = swimlane_latest(&home, "Latest Updates", show_locked);
		if !latest.is_empty() {
			components.push(HomeComponent {
				title: Some("Latest Updates".into()),
				subtitle: None,
				value: HomeComponentValue::MangaChapterList {
					page_size: Some(5),
					entries: latest,
					listing: Some(listing("latest", "Latest Updates")),
				},
			});
		}

		let popular: Vec<Link> = swimlane_manga(&home, "Popular Manga")
			.into_iter()
			.map(Into::into)
			.collect();
		if !popular.is_empty() {
			components.push(HomeComponent {
				title: Some("Popular Manga".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries: popular,
					listing: Some(listing("views", "Popular Manga")),
				},
			});
		}

		let new_releases: Vec<Link> = swimlane_manga(&home, "New Releases")
			.into_iter()
			.map(Into::into)
			.collect();
		if !new_releases.is_empty() {
			components.push(HomeComponent {
				title: Some("New Releases".into()),
				subtitle: None,
				value: HomeComponentValue::Scroller {
					entries: new_releases,
					listing: Some(listing("new-manga", "New Releases")),
				},
			});
		}

		if components.is_empty() {
			bail!("The home page had no sections");
		}
		Ok(HomeLayout { components })
	}
}

register_source!(
	Madara<Cocomic>,
	Home,
	ListingProvider,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
