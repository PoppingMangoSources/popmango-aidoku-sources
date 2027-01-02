use crate::{
	BASE_URL, Cyrisia,
	helpers::merge_labels,
	models::{Picks, Series, Updates, library},
	settings,
};
use aidoku::{
	Home, HomeComponent, HomeComponentValue, HomeLayout, Manga, MangaWithChapter, Result,
	alloc::{Vec, vec},
	imports::net::Request,
	prelude::*,
};
use core::cmp::Reverse;

const ROW_SIZE: usize = 20;

pub fn layout(library: &[Series], picks: &Picks, updates: Updates) -> HomeLayout {
	let show_mature = settings::show_mature();
	let hide_mtl = settings::hide_mtl();
	let label_novels = settings::label_novels();
	let visible: Vec<&Series> = library
		.iter()
		.filter(|series| series.is_visible(show_mature, hide_mtl))
		.collect();
	let find = |name: &str| visible.iter().find(|series| series.name == name);
	let scroller = |series: &[&Series]| HomeComponentValue::Scroller {
		entries: series
			.iter()
			.take(ROW_SIZE)
			.map(|series| series.manga(label_novels).into())
			.collect(),
		listing: None,
	};

	let picks: Vec<Manga> = picks
		.series
		.iter()
		.filter_map(|name| {
			let series = find(name)?;
			Some(Manga {
				tags: Some(merge_labels(
					series.metadata.genres.clone(),
					series.metadata.tags.clone(),
				)),
				..series.manga(label_novels)
			})
		})
		.collect();
	let updates: Vec<MangaWithChapter> = updates
		.series
		.into_iter()
		.filter_map(|update| {
			let series = find(&update.name)?;
			update.with_manga(series, label_novels)
		})
		.collect();
	let mut trending = visible.clone();
	// Stable, so a tie stays in order of popularity
	trending.sort_by_key(|series| Reverse(series.week));

	let components = vec![
		(
			"Cyrisia's Picks",
			picks.is_empty(),
			HomeComponentValue::BigScroller {
				entries: picks,
				auto_scroll_interval: Some(6.0),
			},
		),
		("Popular", visible.is_empty(), scroller(&visible)),
		(
			"Trending This Week",
			trending.is_empty(),
			scroller(&trending),
		),
		(
			"Latest Updates",
			updates.is_empty(),
			HomeComponentValue::MangaChapterList {
				page_size: Some(4),
				entries: updates,
				listing: None,
			},
		),
	];
	HomeLayout {
		components: components
			.into_iter()
			.filter(|(_, is_empty, _)| !is_empty)
			.map(|(title, _, value)| HomeComponent {
				title: Some(title.into()),
				subtitle: None,
				value,
			})
			.collect(),
	}
}

impl Home for Cyrisia {
	fn get_home(&self) -> Result<HomeLayout> {
		let mut responses = Request::send_all([
			Request::get(format!("{BASE_URL}/api/bookshelf"))?,
			Request::get(format!("{BASE_URL}/api/metadata-all"))?,
			Request::get(format!("{BASE_URL}/api/monthly-picks"))?,
			Request::get(format!(
				"{BASE_URL}/api/account/catalog/recent?days=60&limit=30"
			))?,
		])
		.into_iter();
		let (Some(shelf), Some(metadata)) = (responses.next(), responses.next()) else {
			bail!("Cyrisia didn't answer");
		};
		let picks = responses
			.next()
			.and_then(|response| response.ok())
			.and_then(|response| response.get_json_owned().ok())
			.unwrap_or_default();
		let updates = responses
			.next()
			.and_then(|response| response.ok())
			.and_then(|response| response.get_json_owned().ok())
			.unwrap_or_default();
		// Opening the home page is also what refreshes the library that search reads
		*self.library.borrow_mut() = library(&shelf?, &metadata?)?;
		Ok(layout(&self.library.borrow(), &picks, updates))
	}
}
