#![no_std]
use aidoku::{
	FilterValue, HomeComponent, HomeComponentValue, HomeLayout, Listing, MangaPageResult, Result,
	Source, Viewer,
	alloc::{Vec, vec},
	imports::net::Request,
	prelude::*,
};
use madara::{Impl, LoadMoreStrategy, Madara, Params, helpers, home};

#[cfg(test)]
mod test;

const BASE_URL: &str = "https://gourmetsupremacy.com";

struct GourmetScans;

impl GourmetScans {
	fn completed(&self, params: &Params, page: i32) -> Result<MangaPageResult> {
		self.get_search_manga_list(
			params,
			None,
			page,
			vec![FilterValue::MultiSelect {
				id: "status[]".into(),
				included: vec!["end".into()],
				excluded: Vec::new(),
			}],
		)
	}
}

impl Impl for GourmetScans {
	fn new() -> Self {
		Self
	}

	fn params(&self) -> Params {
		Params {
			base_url: BASE_URL.into(),
			source_path: "project".into(),
			use_load_more_request: LoadMoreStrategy::Never,
			default_viewer: Viewer::Webtoon,
			..Default::default()
		}
	}

	fn get_manga_list(
		&self,
		params: &Params,
		listing: Listing,
		page: i32,
	) -> Result<MangaPageResult> {
		match listing.id.as_str() {
			"completed" => self.completed(params, page),
			"latest" => self.get_search_manga_list(
				params,
				None,
				page,
				vec![FilterValue::Sort {
					id: params.order_parameter.clone().into(),
					index: 1,
					ascending: false,
				}],
			),
			_ => bail!("Unknown listing"),
		}
	}

	// The page has no completed row, so its Completed status search adds one under latest.
	fn get_home(&self, params: &Params) -> Result<HomeLayout> {
		let mut layout = home::parse(params, &helpers::get_html(Request::get(BASE_URL)?)?);
		let result = self.completed(params, 1);
		let entries: Vec<_> = match result {
			Ok(result) => result.entries.into_iter().map(Into::into).collect(),
			Err(error) if layout.components.is_empty() => return Err(error),
			Err(_) => Vec::new(),
		};
		if !entries.is_empty() {
			let after_latest = layout
				.components
				.iter()
				.position(|c| matches!(c.value, HomeComponentValue::MangaChapterList { .. }))
				.map_or(layout.components.len(), |index| index + 1);
			layout.components.insert(
				after_latest,
				HomeComponent {
					title: Some("Completed".into()),
					subtitle: None,
					value: HomeComponentValue::Scroller {
						entries,
						listing: Some(Listing {
							id: "completed".into(),
							name: "Completed".into(),
							..Default::default()
						}),
					},
				},
			);
		}
		if layout.components.is_empty() {
			bail!("The home page had no sections");
		}
		Ok(layout)
	}
}

register_source!(
	Madara<GourmetScans>,
	ListingProvider,
	Home,
	DynamicFilters,
	DeepLinkHandler,
	ImageRequestProvider
);
