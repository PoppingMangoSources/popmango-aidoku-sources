#![no_std]

#[cfg(test)]
mod contracts {
	use aidoku::{
		Chapter, DynamicFilters, Home, ImageRequestProvider, Manga, PageContent, PageContext,
		Source,
		alloc::{format, vec},
	};
	use aidoku_test::aidoku_test;
	use obsidian::{Impl, Obsidian, Params, Row};

	struct Site;

	impl Impl for Site {
		fn new() -> Self {
			Self
		}

		fn params(&self) -> Params {
			Params {
				base_url: env!("AIDOKU_REVIEW_BASE_URL"),
				home_rows: &[Row::Latest("Latest Releases")],
			}
		}
	}

	#[aidoku_test]
	fn review_contract_api_requests_use_browse_referrer() {
		let source = Obsidian::<Site>::new();
		assert_eq!(
			source
				.get_search_manga_list(None, 1, vec![])
				.unwrap()
				.entries[0]
				.key,
			"title"
		);
		assert_eq!(source.get_dynamic_filters().unwrap().len(), 1);
		assert_eq!(source.get_home().unwrap().components.len(), 1);
		for (details, chapters) in [(true, false), (false, true), (true, true)] {
			let manga = source
				.get_manga_update(
					Manga {
						key: "title".into(),
						..Default::default()
					},
					details,
					chapters,
				)
				.unwrap();
			if details {
				assert_eq!(manga.title, "Title");
			}
			if chapters {
				assert_eq!(manga.chapters.unwrap()[0].key, "1");
			}
		}
		assert_eq!(
			source
				.get_page_list(
					Manga::default(),
					Chapter {
						key: "1".into(),
						..Default::default()
					}
				)
				.unwrap()
				.len(),
			3
		);
	}

	#[aidoku_test]
	fn review_contract_image_requests_use_browse_referrer() {
		let source = Obsidian::<Site>::new();
		let pages = source
			.get_page_list(
				Manga::default(),
				Chapter {
					key: "1".into(),
					..Default::default()
				},
			)
			.unwrap();
		for (index, page) in pages.into_iter().enumerate() {
			let PageContent::Url(url, context) = page.content else {
				panic!("expected image URL")
			};
			let expected = aidoku::alloc::format!(
				"{}/uploads/obsidian-image/{}?exp=9999999999&sig=one%2Btwo",
				env!("AIDOKU_REVIEW_BASE_URL"),
				index + 1
			);
			assert_eq!(url, expected);
			let request = source.get_image_request(url, context).unwrap();
			assert_eq!(request.url(), Some(&expected));
			let response = request.send().unwrap();
			assert_eq!(response.status_code(), 200);
			assert_eq!(
				response.get_header("Content-Type").as_deref(),
				Some("image/png")
			);
			assert!(
				response
					.get_data()
					.unwrap()
					.starts_with(b"\x89PNG\r\n\x1a\n")
			);
		}
	}

	#[aidoku_test]
	fn review_contract_cached_relative_images_renew() {
		let source = Obsidian::<Site>::new();
		let mut context = PageContext::new();
		context.insert("chapter".into(), "1".into());
		for number in [1, 2] {
			let request = source
				.get_image_request(
					format!("obsidian-image/{number}?exp=1&sig=expired"),
					Some(context.clone()),
				)
				.unwrap();
			assert_eq!(
				request.url().unwrap(),
				&format!(
					"{}/uploads/obsidian-image/{number}?exp=9999999999&sig=one%2Btwo",
					env!("AIDOKU_REVIEW_BASE_URL")
				)
			);
			assert_eq!(request.send().unwrap().status_code(), 200);
		}
	}
}
