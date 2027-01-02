use crate::{BASE_URL, KnoxT};
use aidoku::{DeepLinkHandler, Source, alloc::format};
use aidoku_test::aidoku_test;
use lightnovel::LightNovel;

#[aidoku_test]
fn review_other_links() {
	let source = LightNovel::<KnoxT>::new();
	for path in ["", "/", "/genre/action/", "/series/page/2/"] {
		assert!(
			source
				.handle_deep_link(format!("{BASE_URL}{path}"))
				.unwrap()
				.is_none()
		);
	}
}
