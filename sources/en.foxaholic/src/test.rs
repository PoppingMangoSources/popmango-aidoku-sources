use crate::{BASE_URL, Foxaholic, home::sections};
use aidoku::{HomeComponentValue, alloc::vec, imports::html::Html};
use aidoku_test::aidoku_test;
use madara::Impl;

const HOME: &str = r##"
<div class="c-page__content"><div class="item-inner">
	<div class="item-thumb"><a href="/novel/a/"><img data-src="https://www.foxaholic.com/a.jpg"></a></div>
	<div class="post-title"><h3><a href="/novel/a/">A</a></h3></div>
	<div class="genres"><a>Chinese Novel</a></div>
	<div class="description"><p>Long ago…</p></div></div></div>
<div class="c-page__content"><h4>New Projects</h4><div class="page-item-detail">
	<div class="item-thumb"><img data-src="https://www.foxaholic.com/b.jpg"></div>
	<div class="post-title"><a href="/novel/b/">B</a></div>
	<div class="chapter-item premium"><span class="chapter"><a href="#">Chapter 2</a></span></div></div></div>
<div class="c-page__content"><h4>Latest Releases</h4><div class="page-item-detail">
	<div class="post-title"><a href="/novel/c/">C</a></div></div></div>"##;

// The site blocks the test runner, so this reads a page shaped like its own
#[aidoku_test]
fn review_home_rows() {
	let html = Html::parse_with_url(HOME, BASE_URL).unwrap();
	let mut rows = vec![];
	for component in sections(&Foxaholic.params(), &html) {
		let listing = match component.value {
			HomeComponentValue::BigScroller { entries, .. } => {
				assert_eq!(entries[0].key, "/novel/a/");
				assert_eq!(entries[0].description.as_deref(), Some("Long ago…"));
				assert_eq!(entries[0].tags, Some(vec!["Chinese Novel".into()]));
				None
			}
			HomeComponentValue::Scroller { entries, listing } => {
				assert_eq!(entries.len(), 1);
				listing.map(|listing| listing.id)
			}
			_ => None,
		};
		rows.push((component.title.unwrap(), listing));
	}
	assert_eq!(
		rows,
		[
			("Favorites of the Day".into(), None),
			("New Projects".into(), Some("new-manga".into())),
			("Latest Releases".into(), Some("latest".into())),
		]
	);
}
