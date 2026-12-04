#![no_std]

#[cfg(test)]
mod contracts {
	use aidoku::{
		Chapter, DynamicFilters, Home, ImageRequestProvider, Manga, PageContent, Source, alloc::vec,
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
			2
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
		for page in pages {
			let PageContent::Url(url, context) = page.content else {
				panic!("expected image URL")
			};
			assert_eq!(
				source
					.get_image_request(url, context)
					.unwrap()
					.send()
					.unwrap()
					.status_code(),
				200
			);
		}
	}
}
