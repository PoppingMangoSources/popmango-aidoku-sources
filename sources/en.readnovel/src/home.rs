use crate::{
	helpers::next_data,
	models::{HomeProps, Novel, Sections},
};
use aidoku::{
	HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, Manga, Result, alloc::Vec,
};

fn listing(id: &str, name: &str) -> Listing {
	Listing {
		id: id.into(),
		name: name.into(),
		..Default::default()
	}
}

fn links(novels: Vec<Novel>) -> Vec<Link> {
	novels
		.into_iter()
		.map(|novel| Manga::from(novel).into())
		.collect()
}

pub fn get_home() -> Result<HomeLayout> {
	let Sections {
		hero,
		latest,
		popular,
		fresh,
	} = next_data::<HomeProps>("/")?.0.home;
	let rows = [
		(
			"Featured",
			HomeComponentValue::BigScroller {
				entries: hero.into_iter().map(Novel::into_featured).collect(),
				auto_scroll_interval: Some(8.0),
			},
		),
		(
			"Latest Updates",
			HomeComponentValue::MangaChapterList {
				page_size: Some(5),
				entries: latest.into_iter().filter_map(Novel::into_update).collect(),
				listing: Some(listing("latest", "Latest Updates")),
			},
		),
		(
			"Popular",
			HomeComponentValue::MangaList {
				ranking: true,
				page_size: Some(5),
				entries: links(popular),
				listing: Some(listing("popular", "Popular")),
			},
		),
		(
			"New Novels",
			HomeComponentValue::Scroller {
				entries: links(fresh),
				listing: Some(listing("new", "New Novels")),
			},
		),
	];
	Ok(HomeLayout {
		components: rows
			.into_iter()
			.map(|(title, value)| HomeComponent {
				title: Some(title.into()),
				subtitle: None,
				value,
			})
			.collect(),
	})
}
