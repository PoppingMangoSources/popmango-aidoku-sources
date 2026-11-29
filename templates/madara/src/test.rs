#![expect(clippy::unwrap_used)]

use crate::{Impl, Madara, Params, helpers, home};
use aidoku::{
	DeepLinkHandler, DeepLinkResult, FilterValue, HomeComponentValue, Source, alloc, alloc::vec,
	imports::html::Html,
};
use aidoku_test::aidoku_test;

const BASE_URL: &str = "https://example.com";

struct Site;

impl Impl for Site {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			..Default::default()
		}
	}
}

const HOME: &str = r#"
<div class="widget widget-manga-popular-slider">
	<div class="widget-heading"><h5 class="heading">MOST POPULAR</h5></div>
	<div class="slider__item">
		<div class="slider__thumb"><a href="https://example.com/manga/roxana/"><img src="https://example.com/roxana-9x12.webp" srcset="https://example.com/roxana-9x12.webp 9w, https://example.com/roxana-350x476.webp 350w, https://example.com/roxana-110x150.webp 110w"></a></div>
		<div class="post-title"><h4><a href="https://example.com/manga/roxana/">Roxana</a></h4></div>
	</div>
</div>
<div class="main-col">
	<div class="c-blog__heading"><h1 class="h4"><i class="ion-star"></i> LATEST UPDATES </h1></div>
	<div class="page-listing-item">
		<div class="page-item-detail">
			<div class="item-thumb"><a href="https://example.com/manga/lady-baby/"><img data-src="https://example.com/lady.webp"><span class="manga-title-badges custom"><span class="text">Novel (Completed)</span></span></a></div>
			<div class="post-title"><h3><a href="https://example.com/manga/lady-baby/">Lady Baby</a></h3></div>
			<div class="chapter-item"><span class="chapter"><a href="https://example.com/manga/lady-baby/chapter-48/"> Chapter 48 </a></span><span class="post-on"><a href="https://example.com/manga/lady-baby/chapter-48/" title="1 day ago" class="c-new-tag"></a></span></div>
		</div>
	</div>
	<div class="page-listing-item">
		<div class="page-item-detail">
			<div class="item-thumb"><a href="/manga/be-the-sacrifice/"><img src="https://example.com/sacrifice.webp"></a></div>
			<div class="post-title"><h3><a href="/manga/be-the-sacrifice/">Be the Sacrifice</a></h3></div>
			<div class="chapter-item"><span class="chapter"><a href="/manga/be-the-sacrifice/ch-3/">Ch. 3 - The Altar</a></span><span class="post-on">November 22, 2026</span></div>
		</div>
	</div>
</div>
<div class="sidebar-col">
	<div class="widget widget-manga-recent">
		<div class="widget-heading"><h5 class="heading">TOP DAILY</h5></div>
		<div class="popular-item-wrap">
			<div class="popular-img"><a href="https://example.com/manga/shy/"><img src="https://example.com/shy.webp"></a></div>
			<h5 class="widget-title"><a href="https://example.com/manga/shy/">Shy</a></h5>
		</div>
	</div>
	<div class="widget widget-manga-recent">
		<div class="widget-heading"><h5 class="heading">POPULAR MANGA</h5></div>
		<div class="popular-item-wrap">
			<div class="popular-img"><a href="https://example.com/manga/oak-tree/"><img src="https://example.com/oak.webp"></a></div>
			<h5 class="widget-title"><a href="https://example.com/manga/oak-tree/">Under the Oak Tree</a></h5>
			<div class="list-chapter"><div class="chapter-item"><span class="chapter"><a href="https://example.com/manga/oak-tree/chapter-171/"> Chapter 171 </a></span><span class="post-on"> October 17, 2026 </span></div></div>
		</div>
	</div>
	<div class="widget widget-manga-recent">
		<div class="widget-heading"><h5 class="heading">EMPTY</h5></div>
	</div>
</div>
"#;

#[aidoku_test]
fn review_home_follows_the_page() {
	let params = Site.params();
	let html = Html::parse_with_url(HOME, BASE_URL).unwrap();
	let layout = home::parse(&params, &html);
	let titles: vec::Vec<_> = layout
		.components
		.iter()
		.map(|c| c.title.as_deref().unwrap())
		.collect();
	assert_eq!(
		titles,
		[
			"MOST POPULAR",
			"LATEST UPDATES",
			"TOP DAILY",
			"POPULAR MANGA"
		]
	);

	// Slider cards have only a cover and title, so they are a plain scroller.
	let HomeComponentValue::Scroller { entries, .. } = &layout.components[0].value else {
		panic!("the slider is a scroller");
	};
	assert_eq!(entries.len(), 1);

	let HomeComponentValue::MangaChapterList {
		entries, listing, ..
	} = &layout.components[1].value
	else {
		panic!("the latest column is a chapter list");
	};
	assert_eq!(listing.as_ref().unwrap().id, "latest");
	assert_eq!(entries.len(), 2);
	assert_eq!(entries[0].manga.key, "/manga/lady-baby/");
	assert_eq!(entries[0].manga.title, "Lady Baby (Novel)");
	assert_eq!(entries[0].chapter.key, "/manga/lady-baby/chapter-48/");
	assert_eq!(entries[0].chapter.chapter_number, Some(48.0));
	assert!(entries[0].chapter.date_uploaded.is_some());
	assert_eq!(entries[1].manga.key, "/manga/be-the-sacrifice/");
	assert_eq!(entries[1].chapter.title.as_deref(), Some("The Altar"));
	assert!(entries[1].chapter.date_uploaded.is_some());

	for chart in &layout.components[2..] {
		assert!(matches!(chart.value, HomeComponentValue::Scroller { .. }));
	}

	let ranked = Params {
		ranked_charts: true,
		..Site.params()
	};
	let layout = home::parse(&ranked, &html);
	assert!(matches!(
		layout.components[0].value,
		HomeComponentValue::Scroller { .. }
	));
	for chart in &layout.components[2..] {
		assert!(matches!(
			chart.value,
			HomeComponentValue::MangaList {
				ranking: true,
				page_size: Some(3),
				..
			}
		));
	}
}

#[aidoku_test]
fn review_srcset_takes_the_widest_image() {
	let params = Site.params();
	let html = Html::parse_with_url(HOME, BASE_URL).unwrap();
	let layout = home::parse(&params, &html);
	let HomeComponentValue::Scroller { entries, .. } = &layout.components[0].value else {
		panic!();
	};
	assert_eq!(
		entries[0].image_url.as_deref(),
		Some("https://example.com/roxana-350x476.webp")
	);
}

#[aidoku_test]
fn review_lazy_covers_skip_relative_paths_and_placeholders() {
	use helpers::ElementImageAttr;
	let html = Html::parse_fragment_with_url(
		r#"<img id="relative" data-src="thumb/x.webp" data-backup="https://cdn.example.com/thumb/x.webp" src="https://cdn.example.com/thumb/x.webp">
		<img id="lazy" data-src="https://example.com/lazy.webp" src="data:image/gif;base64,R0lGOD">
		<img id="plain" src="https://example.com/plain.webp">
		<img id="reader" data-src="
			https://example.com/00.jpg">"#,
		BASE_URL,
	)
	.unwrap();
	let cover = |id: &str| {
		html.select_first(alloc::format!("#{id}"))
			.unwrap()
			.img_attr(false)
	};
	assert_eq!(
		cover("relative").as_deref(),
		Some("https://cdn.example.com/thumb/x.webp")
	);
	assert_eq!(
		cover("lazy").as_deref(),
		Some("https://example.com/lazy.webp")
	);
	assert_eq!(
		cover("plain").as_deref(),
		Some("https://example.com/plain.webp")
	);
	// Reader pages pad their lazy URL with whitespace.
	assert_eq!(
		cover("reader").as_deref(),
		Some("https://example.com/00.jpg")
	);
}

#[aidoku_test]
fn review_adult_setting_and_its_search_override() {
	use aidoku::imports::defaults::{DefaultValue, defaults_set};
	let adult = |filters: &[FilterValue]| {
		filters.iter().find_map(|filter| match filter {
			FilterValue::Select { id, value } if id == "adult" => Some(value.clone()),
			_ => None,
		})
	};
	let card = Html::parse_fragment_with_url(
		r#"<div class="item"><a href="https://example.com/manga/x/">X</a><span class="manga-title-badges custom adult">18+</span></div>"#,
		BASE_URL,
	)
	.unwrap();
	let card = card.select_first(".item").unwrap();

	assert_eq!(adult(&helpers::with_adult_setting(vec![])), None);
	assert!(helpers::adult_shown(&card));

	defaults_set("adultContent", DefaultValue::String("0".into()));
	assert_eq!(
		adult(&helpers::with_adult_setting(vec![])).as_deref(),
		Some("0")
	);
	assert!(!helpers::adult_shown(&card));
	// A search's own choice wins, and its "all" sends nothing.
	let only = vec![FilterValue::Select {
		id: "adult".into(),
		value: "1".into(),
	}];
	assert_eq!(
		adult(&helpers::with_adult_setting(only)).as_deref(),
		Some("1")
	);
	let all = vec![FilterValue::Select {
		id: "adult".into(),
		value: "all".into(),
	}];
	assert_eq!(adult(&helpers::with_adult_setting(all)), None);
	// An empty "Default" value keeps the setting and is never sent as `adult=`.
	let default = vec![FilterValue::Select {
		id: "adult".into(),
		value: "".into(),
	}];
	let request = helpers::get_search_request(
		&Site.params(),
		None,
		1,
		helpers::with_adult_setting(default),
	)
	.unwrap();
	let url = request.url().unwrap();
	assert!(url.contains("adult=0") && !url.contains("adult=&"), "{url}");
	defaults_set("adultContent", DefaultValue::String("".into()));
}

#[aidoku_test]
fn review_details_description_and_viewer() {
	use aidoku::{Manga, Viewer};
	let details = |type_and_genres: &str| {
		let html = Html::parse_with_url(
			alloc::format!(
				r#"<div class="post-title"><h1>X</h1></div>{type_and_genres}
				<div class="description-summary"><div class="summary__content">
					<h3>PV</h3><iframe src="https://www.youtube.com/embed/x"></iframe>
					<h3>Synopsis</h3>
					<p>I <em>tried</em> to divorce him.</p>
					<p>***</p>
					<p><strong>Never.</strong></p>
				</div></div>"#
			),
			BASE_URL,
		)
		.unwrap();
		let mut manga = Manga::default();
		Site.apply_manga_details(&Site.params(), &mut manga, &html, BASE_URL);
		manga
	};
	let manga = details(
		r#"<div class="summary-content">Manga</div><div class="genres-content"><a>Webtoon</a></div>"#,
	);
	// Only the synopsis paragraphs, with their emphasis kept and markers escaped.
	assert_eq!(
		manga.description.as_deref(),
		Some("I *tried* to divorce him.\n\n\\*\\*\\*\n\n**Never.**")
	);
	assert_eq!(manga.viewer, Viewer::Webtoon);
	let override_viewer = Params {
		viewer_override: Some(Viewer::Webtoon),
		..Site.params()
	};
	let mut manga = Manga::default();
	let html = Html::parse_with_url(
		r#"<div class="post-content_item"><div class="summary-heading"><h5>Type</h5></div><div class="summary-content">Manga</div></div>"#,
		BASE_URL,
	)
	.unwrap();
	Site.apply_manga_details(&override_viewer, &mut manga, &html, BASE_URL);
	assert_eq!(manga.viewer, Viewer::Webtoon);
}

#[aidoku_test]
fn review_deep_links_take_any_chapter_slug() {
	let source = Madara::<Site>::new();
	assert_eq!(
		source
			.handle_deep_link("https://example.com/manga/kekkon/ch-16/?style=list".into())
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/kekkon/".into(),
			key: "/manga/kekkon/ch-16/".into(),
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://example.com/manga/kekkon/".into())
			.unwrap(),
		Some(DeepLinkResult::Manga {
			key: "/manga/kekkon/".into()
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://example.com/manga/kekkon/chapter-1".into())
			.unwrap(),
		Some(DeepLinkResult::Chapter {
			manga_key: "/manga/kekkon".into(),
			key: "/manga/kekkon/chapter-1".into(),
		})
	);
	assert_eq!(
		source
			.handle_deep_link("https://example.com/manga-genre/action/".into())
			.unwrap(),
		None
	);
}

#[aidoku_test]
fn review_sorts_use_the_site_parameter() {
	let params = Site.params();
	let request = helpers::get_search_request(
		&params,
		None,
		1,
		vec![FilterValue::Sort {
			id: "m_orderby".into(),
			index: 1,
			ascending: false,
		}],
	)
	.unwrap();
	let url = request.url().unwrap();
	assert!(url.contains("m_orderby=latest"), "{url}");

	let params = Params {
		search_page: |page| alloc::format!("?page={page}").into(),
		..Site.params()
	};
	let request = helpers::get_search_request(&params, None, 2, vec![]).unwrap();
	assert_eq!(
		request.url().unwrap(),
		"https://example.com/?page=2&s=&post_type=wp-manga"
	);

	let params = Params {
		browse_path: "manga".into(),
		..params
	};
	let browse = helpers::get_search_request(&params, None, 2, vec![]).unwrap();
	assert_eq!(
		browse.url().unwrap(),
		"https://example.com/manga?page=2&s=&post_type=wp-manga"
	);
	let search = helpers::get_search_request(&params, Some("solo".into()), 2, vec![]).unwrap();
	assert_eq!(
		search.url().unwrap(),
		"https://example.com/?page=2&s=solo&post_type=wp-manga"
	);
}

#[aidoku_test]
fn review_search_card_without_a_cover_stays() {
	let params = Site.params();
	let html = Html::parse_with_url(
		r#"<div class="row c-tabs-item__content"><div class="tab-thumb"></div>
		<div class="post-title"><h3><a href="https://example.com/manga/shy/">Shy</a></h3></div></div>"#,
		BASE_URL,
	)
	.unwrap();
	let card = html.select_first(".c-tabs-item__content").unwrap();
	let manga = Site.parse_manga_element(&params, card).unwrap();
	assert_eq!(manga.key, "/manga/shy/");
	assert_eq!(manga.cover, None);
}
