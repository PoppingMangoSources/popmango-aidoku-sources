#![expect(clippy::unwrap_used)]

use crate::{Impl, Params, helpers, home};
use aidoku::{
	DeepLinkResult, FilterValue, HomeComponentValue, alloc, alloc::vec, imports::html::Html,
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
	let adult = |value: &str| FilterValue::Select {
		id: "adult".into(),
		value: value.into(),
	};
	let url = |filters: alloc::vec::Vec<FilterValue>| -> alloc::string::String {
		let request = helpers::get_search_request(&Site.params(), None, 1, filters).unwrap();
		request.url().unwrap().into()
	};
	let card = Html::parse_fragment_with_url(
		r#"<div class="item"><a href="https://example.com/manga/x/">X</a><span class="manga-title-badges custom adult">18+</span></div>"#,
		BASE_URL,
	)
	.unwrap();
	let card = card.select_first(".item").unwrap();

	assert!(!url(vec![]).contains("adult="));
	assert!(helpers::adult_shown(&card));

	defaults_set("adultContent", DefaultValue::String("0".into()));
	assert!(url(vec![]).ends_with("adult=0"), "{}", url(vec![]));
	assert!(!helpers::adult_shown(&card));
	// A search's own choice wins, "all" sends nothing, and an empty "Default" keeps the setting.
	assert!(url(vec![adult("1")]).ends_with("adult=1"));
	assert!(!url(vec![adult("all")]).contains("adult="));
	let default = url(vec![adult("")]);
	assert!(
		default.ends_with("adult=0") && !default.contains("adult=&"),
		"{default}"
	);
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
		Site.apply_manga_details(&Site.params(), &mut manga, &html, BASE_URL)
			.unwrap();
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
		r#"<div class="post-title"><h1>X</h1></div><div class="post-content_item"><div class="summary-heading"><h5>Type</h5></div><div class="summary-content">Manga</div></div>"#,
		BASE_URL,
	)
	.unwrap();
	Site.apply_manga_details(&override_viewer, &mut manga, &html, BASE_URL)
		.unwrap();
	assert_eq!(manga.viewer, Viewer::Webtoon);
}

#[aidoku_test]
fn review_deep_links_use_catalogue_keys() {
	for trailing_slash in [true, false] {
		let params = Params {
			trailing_slash,
			..Site.params()
		};
		let slash = if trailing_slash { "/" } else { "" };
		let manga_key = alloc::format!("/manga/kekkon{slash}");
		let chapter_key = alloc::format!("/manga/kekkon/ch-16{slash}");
		for suffix in ["", "/", "?ref=home", "/?ref=home#read"] {
			let url = alloc::format!("{BASE_URL}/manga/kekkon{suffix}");
			let card = Html::parse_with_url(
				alloc::format!(r#"<div class="post-title"><a href="{url}">Title</a></div>"#),
				BASE_URL,
			)
			.unwrap();
			assert_eq!(
				Site.parse_manga_element(&params, card.select_first("body").unwrap())
					.unwrap()
					.key,
				manga_key
			);
			assert_eq!(
				Site.handle_deep_link(&params, url).unwrap(),
				Some(DeepLinkResult::Manga {
					key: manga_key.clone()
				})
			);
			let url = alloc::format!("{BASE_URL}/manga/kekkon/ch-16{suffix}");
			let chapter = Html::parse_with_url(
				alloc::format!(
					r#"<li class="wp-manga-chapter"><a href="{url}">Chapter 16</a></li>"#
				),
				BASE_URL,
			)
			.unwrap();
			assert_eq!(
				Site.parse_chapter_element(&params, chapter.select_first("li").unwrap())
					.unwrap()
					.key,
				chapter_key
			);
			assert_eq!(
				Site.handle_deep_link(&params, url).unwrap(),
				Some(DeepLinkResult::Chapter {
					manga_key: manga_key.clone(),
					key: chapter_key.clone()
				})
			);
		}
		for path in ["/manga-genre/action/", "/manga//chapter-1/", "/", ""] {
			assert_eq!(
				Site.handle_deep_link(&params, alloc::format!("{BASE_URL}{path}"))
					.unwrap(),
				None
			);
		}
	}
}

#[aidoku_test]
fn review_drop_status_is_cancelled() {
	assert_eq!(
		Site.get_manga_status(" Drop "),
		aidoku::MangaStatus::Cancelled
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

#[aidoku_test]
fn review_reader_pages_are_complete_and_resolve_relative_images() {
	let params = Site.params();
	for markup in [
		r#"<div class="page-break"><img data-src="/1.jpg"></div><div class="page-break"><img src="/2.jpg"></div>"#,
		r#"<div class="reading-content"><div class="text-left"><img data-src="/1.jpg"><img src="/2.jpg"></div></div>"#,
	] {
		let html = Html::parse_with_url(markup, BASE_URL).unwrap();
		let pages = helpers::parse_page_list(&params, &html, BASE_URL).unwrap();
		assert_eq!(pages.len(), 2);
		assert!(
			matches!(&pages[0].content, aidoku::PageContent::Url(url, _) if url == "https://example.com/1.jpg")
		);
	}
	for markup in [
		r#"<div class="page-break"><img src="/1.jpg"></div><div class="page-break"><img></div>"#,
		r#"<div class="page-break"></div>"#,
		"<div></div>",
	] {
		let html = Html::parse_with_url(markup, BASE_URL).unwrap();
		assert!(helpers::parse_page_list(&params, &html, BASE_URL).is_err());
	}
	assert_eq!(
		helpers::reader_url(&params, "/manga/x/chapter-1/?token=a#lock"),
		"https://example.com/manga/x/chapter-1/?token=a&style=list"
	);
}

#[aidoku_test]
fn review_chapter_names_and_invalid_identities() {
	assert_eq!(
		helpers::chapter_title("A-B".into(), None).as_deref(),
		Some("A-B")
	);
	assert_eq!(
		helpers::chapter_title("12 Days Later".into(), Some(12.0)).as_deref(),
		Some("12 Days Later")
	);
	assert_eq!(
		helpers::chapter_title("Chapter 12 - A-B".into(), Some(12.0)).as_deref(),
		Some("A-B")
	);
	assert_eq!(helpers::chapter_title("Ch. 12".into(), Some(12.0)), None);
	let html = Html::parse_with_url(
		r#"<img data-backup=" " data-src="" data-lazy-src="/real.jpg">"#,
		BASE_URL,
	)
	.unwrap();
	use helpers::ElementImageAttr;
	assert_eq!(
		html.select_first("img").unwrap().img_attr(false).as_deref(),
		Some("https://example.com/real.jpg")
	);
	assert_eq!(helpers::decode_hex("é"), None);
	assert_eq!(helpers::decode_hex("abz0"), None);
	assert_eq!(
		crate::crypto::decrypt_key_iv(b"Salted__short", b"password", None),
		None
	);
	for (url, title) in [(BASE_URL, "Title"), ("https://example.com/manga/x/", " ")] {
		let html = Html::parse_with_url(alloc::format!("<div class='c-tabs-item__content'><div class='post-title'><a href='{url}'>{title}</a></div></div>"), BASE_URL).unwrap();
		assert!(
			Site.parse_manga_element(
				&Site.params(),
				html.select_first(".c-tabs-item__content").unwrap()
			)
			.is_none()
		);
	}
	let html = Html::parse("<div></div>").unwrap();
	assert!(
		Site.apply_manga_details(
			&Site.params(),
			&mut aidoku::Manga::default(),
			&html,
			BASE_URL
		)
		.is_err()
	);
}

#[aidoku_test]
fn review_home_uses_the_newest_visible_real_chapter() {
	use aidoku::imports::defaults::{DefaultValue, defaults_set};
	let html = Html::parse_with_url(r#"<article><a class="title" href="/manga/x/">X</a>
		<div class="chapter-item premium"><span class="chapter"><a href="/manga/x/chapter-3/">Chapter 3</a></span></div>
		<div class="chapter-item"><span class="chapter"><a href="/manga/x/">Chapter 2</a></span></div>
		<div class="chapter-item"><span class="chapter"><a href="/manga/x/chapter-1/">Chapter 1</a></span></div></article>"#, BASE_URL).unwrap();
	let item = html.select_first("article").unwrap();
	for (shown, expected, locked) in [(false, 1.0, false), (true, 3.0, true)] {
		defaults_set("showLocked", DefaultValue::Bool(shown));
		let entry = home::chapter_entry(&Site.params(), &item, ".title", "img", ".date").unwrap();
		assert_eq!(entry.chapter.chapter_number, Some(expected));
		assert_eq!(entry.chapter.locked, locked);
	}
	defaults_set("showLocked", DefaultValue::Bool(false));
}

#[aidoku_test]
fn review_crypto_keeps_explicit_iv_support() {
	let ciphertext =
		helpers::decode_hex("a173b49a6272c3cd853ab8ab49e5a32df9cc6adb699774696b40f8042a14a6b5")
			.unwrap();
	assert_eq!(
		crate::crypto::decrypt_key_iv(&ciphertext, &[0x11; 32], Some(&[0x22; 16])),
		Some(b"explicit IV retained".to_vec())
	);
}
