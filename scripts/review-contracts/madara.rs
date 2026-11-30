#![no_std]

#[cfg(test)]
mod contracts {
	use aidoku::{
		Chapter, FilterKind, FilterValue, Manga, PageContent,
		alloc::{format, vec},
	};
	use aidoku_test::aidoku_test;
	use madara::{Impl, Params};

	struct Site;

	impl Impl for Site {
		fn new() -> Self {
			Self
		}

		fn params(&self) -> Params {
			Params {
				base_url: env!("AIDOKU_REVIEW_BASE_URL").into(),
				genre_endpoint: "/madara/genres".into(),
				search_page: |page| format!("madara/search?page={page}").into(),
				..Default::default()
			}
		}
	}

	#[aidoku_test]
	fn review_contract_genres_skip_blank_names_and_ids() {
		let filters = Site.get_dynamic_filters(&Site.params()).unwrap();
		let FilterKind::MultiSelect { options, ids, .. } = &filters[0].kind else {
			panic!("expected genres");
		};
		assert_eq!(options, &vec!["Action"]);
		assert_eq!(ids.as_ref().unwrap(), &vec!["action-id"]);
	}

	#[aidoku_test]
	fn review_contract_genre_taps_use_the_dynamic_id_and_preserve_paging() {
		let result = Site
			.get_search_manga_list(
				&Site.params(),
				None,
				2,
				vec![FilterValue::Select {
					id: "genre".into(),
					value: "Action".into(),
				}],
			)
			.unwrap();
		assert_eq!(result.entries.len(), 1);
		assert_eq!(result.entries[0].key, "/manga/title/");
		assert_eq!(result.entries[0].description, None);
		assert_eq!(result.entries[0].authors, None);
	}

	#[aidoku_test]
	fn review_contract_key_only_readers_preserve_all_pages() {
		let pages = Site
			.get_page_list(
				&Site.params(),
				Manga::default(),
				Chapter {
					key: "/madara/images?token=a#lock".into(),
					..Default::default()
				},
			)
			.unwrap();
		assert_eq!(pages.len(), 2);
		for (page, number) in pages.iter().zip([1, 2]) {
			assert!(
				matches!(&page.content, PageContent::Url(url, _) if url == &format!("{}/{number}.jpg", Site.params().base_url))
			);
		}
		let pages = Site
			.get_page_list(
				&Site.params(),
				Manga::default(),
				Chapter {
					key: "/madara/novel".into(),
					..Default::default()
				},
			)
			.unwrap();
		assert!(
			matches!(&pages[0].content, PageContent::Text(text) if text == "***FirstSecond***\n\nThird")
		);
	}

	#[aidoku_test]
	fn review_contract_missing_images_and_http_failures_are_errors() {
		for key in ["/madara/missing-image", "/madara/blocked"] {
			assert!(
				Site.get_page_list(
					&Site.params(),
					Manga::default(),
					Chapter {
						key: key.into(),
						..Default::default()
					}
				)
				.is_err()
			);
		}
		let error = Site
			.get_manga_update(
				&Site.params(),
				Manga {
					key: "/madara/blocked".into(),
					..Default::default()
				},
				true,
				false,
			)
			.unwrap_err();
		assert!(format!("{error:?}").contains("429"));
	}

	#[aidoku_test]
	fn review_contract_details_and_chapter_only_updates_work_from_keys() {
		for (details, chapters) in [(true, false), (false, true), (true, true)] {
			let manga = Site
				.get_manga_update(
					&Site.params(),
					Manga {
						key: "/madara/details".into(),
						..Default::default()
					},
					details,
					chapters,
				)
				.unwrap();
			assert_eq!(manga.key, "/madara/details");
			if details {
				assert_eq!(manga.title, "Title");
			}
			if chapters {
				assert_eq!(manga.chapters.unwrap()[0].key, "/manga/title/chapter-1/");
			}
		}
		assert!(
			Site.get_manga_update(
				&Site.params(),
				Manga {
					key: "/madara/blank-title".into(),
					..Default::default()
				},
				true,
				false
			)
			.is_err()
		);
	}
}
