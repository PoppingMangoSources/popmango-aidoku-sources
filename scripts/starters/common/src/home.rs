use crate::{
	StarterSource,
	api::{SORTS, search_page, search_request},
};
use aidoku::{
	Home, HomeComponent, HomeComponentValue, HomeLayout, HomePartialResult, Listing, ListingKind,
	Result,
	alloc::Vec,
	imports::{net::Request, std::send_partial_result},
};

// In the site's order, under the site's own titles.
const SECTIONS: [(&str, &str); 2] = [(SORTS[1], "Most Popular"), (SORTS[0], "Latest Updates")];

fn component(title: &str, value: HomeComponentValue) -> HomeComponent {
	HomeComponent {
		title: Some(title.into()),
		subtitle: None,
		value,
	}
}

impl Home for StarterSource {
	fn get_home(&self) -> Result<HomeLayout> {
		send_partial_result(&HomePartialResult::Layout(HomeLayout {
			components: SECTIONS
				.iter()
				.map(|(_, title)| component(title, HomeComponentValue::empty_scroller()))
				.collect(),
		}));

		let requests = SECTIONS
			.iter()
			.map(|(sort, _)| search_request(None, sort, 1))
			.collect::<Result<Vec<_>>>()?;
		let mut last_error = None;
		// Returning the final layout removes failed-section placeholders.
		let components = SECTIONS
			.iter()
			.zip(Request::send_all(requests))
			.filter_map(|((sort, title), response)| {
				let page = response
					.map_err(Into::into)
					.and_then(search_page)
					.map_err(|error| last_error = Some(error))
					.ok()?;
				Some(component(
					title,
					HomeComponentValue::Scroller {
						entries: page.entries.into_iter().map(Into::into).collect(),
						listing: Some(Listing {
							id: (*sort).into(),
							name: (*title).into(),
							kind: ListingKind::Default,
						}),
					},
				))
			})
			.collect::<Vec<_>>();
		if components.is_empty()
			&& let Some(error) = last_error
		{
			return Err(error);
		}
		Ok(HomeLayout { components })
	}
}
