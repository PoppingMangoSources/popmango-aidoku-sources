use aidoku::{
	HomeComponent, HomeComponentValue, Listing, Manga,
	alloc::Vec,
	imports::html::{Document, Element},
};
use madara::{Params, home};

fn favorite(params: &Params, item: &Element) -> Option<Manga> {
	Some(Manga {
		description: item
			.select_first(".description p")
			.and_then(|text| text.text()),
		tags: item
			.select(".genres a")
			.map(|genres| genres.filter_map(|genre| genre.text()).collect()),
		..home::card(params, item, ".post-title a", ".item-thumb img")?
	})
}

// The newest chapters are nearly all paid, so the rows show novels alone
pub fn sections(params: &Params, html: &Document) -> Vec<HomeComponent> {
	let mut components = Vec::new();
	for section in html.select(".c-page__content").into_iter().flatten() {
		let favorites: Vec<Manga> = section
			.select(".item-inner")
			.into_iter()
			.flatten()
			.filter_map(|item| favorite(params, &item))
			.collect();
		if !favorites.is_empty() {
			components.push(HomeComponent {
				title: Some("Favorites of the Day".into()),
				subtitle: None,
				value: HomeComponentValue::BigScroller {
					entries: favorites,
					auto_scroll_interval: Some(5.0),
				},
			});
			continue;
		}
		let Some(title) = section.select_first("h4").and_then(|h4| h4.text()) else {
			continue;
		};
		let entries: Vec<_> = section
			.select(".page-item-detail")
			.into_iter()
			.flatten()
			.filter_map(|item| home::card(params, &item, ".post-title a", ".item-thumb img"))
			.map(Into::into)
			.collect();
		if entries.is_empty() {
			continue;
		}
		let listing = match title.as_str() {
			"New Projects" => Some("new-manga"),
			"Latest Releases" => Some("latest"),
			_ => None,
		}
		.map(|id| Listing {
			id: id.into(),
			name: title.clone(),
			..Default::default()
		});
		components.push(HomeComponent {
			title: Some(title),
			subtitle: None,
			value: HomeComponentValue::Scroller { entries, listing },
		});
	}
	components
}
