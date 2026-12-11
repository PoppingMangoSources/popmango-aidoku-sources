use crate::{
	Toonkotsu,
	api::{BASE_URL, BrowseParams, TOP_PAGE_SIZE, json_request, parse},
	models::{Card, CardList, LatestList, Rankings, Shown},
	rsc::{self, Flight},
	settings,
};
use aidoku::{
	Chapter, Home, HomeComponent, HomeComponentValue, HomeLayout, HomePartialResult, Link, Listing,
	ListingKind, MangaPageResult, MangaWithChapter, Result,
	alloc::{String, Vec, format, string::ToString, vec},
	imports::{
		net::{Request, Response},
		std::{current_date, send_partial_result},
	},
	prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
	Featured,
	Ranked(i32),
	Chapters,
	Row,
}

/// Home rows from the top.
pub const SECTIONS: [(&str, Layout); 16] = [
	("popular", Layout::Featured),
	("toprated", Layout::Ranked(3)),
	("genre", Layout::Row),
	("publisher", Layout::Row),
	("best", Layout::Row),
	("latest", Layout::Chapters),
	("followed", Layout::Row),
	("fresh", Layout::Row),
	("added", Layout::Row),
	("rated", Layout::Featured),
	("completed", Layout::Row),
	("short", Layout::Row),
	("binge", Layout::Row),
	("views90", Layout::Ranked(4)),
	("week", Layout::Row),
	("gems", Layout::Row),
];

/// Rows that rotate pick from these, a day at a time.
const ROTATING_GENRES: [&str; 15] = [
	"Action",
	"Revenge",
	"Romance",
	"Fantasy",
	"Isekai",
	"Comedy",
	"Martial Arts",
	"Drama",
	"Mystery",
	"Horror",
	"Sci-Fi",
	"Slice of Life",
	"Sports",
	"Thriller",
	"Reincarnation",
];

const ROTATING_PUBLISHERS: [&str; 15] = [
	"Tapas",
	"INKR Comics",
	"Webtoon",
	"WebComics",
	"MANGA Plus",
	"Pocket Comics",
	"Manta",
	"Manga Planet",
	"Manga Up!",
	"Lezhin",
	"Comikey",
	"Kodansha Comics",
	"VIZ Media",
	"Toomics",
	"Seven Seas Entertainment",
];

fn todays<'a>(choices: &[&'a str]) -> &'a str {
	choices[(current_date() / 86_400).rem_euclid(choices.len() as i64) as usize]
}

fn genre() -> String {
	settings::genre_spotlight().unwrap_or_else(|| todays(&ROTATING_GENRES).into())
}

fn publisher() -> String {
	settings::publisher_spotlight().unwrap_or_else(|| todays(&ROTATING_PUBLISHERS).into())
}

fn this_year() -> i64 {
	// An average Gregorian year in seconds; leap days shift the turn of the year by under a day.
	1970 + current_date().div_euclid(31_556_952)
}

/// `this` and `last` count back from the current year.
fn year(choice: &str) -> String {
	match choice {
		"this" => this_year().to_string(),
		"last" => (this_year() - 1).to_string(),
		year => year.into(),
	}
}

pub fn title(id: &str) -> String {
	match id {
		"popular" => format!(
			"Most Popular {}",
			match settings::popular_period().as_str() {
				"day" => "Today",
				"month" => "This Month",
				"all" => "of All Time",
				_ => "This Week",
			}
		),
		"genre" => format!("Most Popular {}", genre()),
		"publisher" => format!("Most Popular on {}", publisher()),
		"best" => format!("The Best of {}", year(&settings::best_of_year())),
		"latest" => "Latest Titles".into(),
		"followed" => format!(
			"Most Read {}",
			match settings::most_read_period().as_str() {
				"this" => "This Year",
				"last" => "Last Year",
				_ => "of All Time",
			}
		),
		"fresh" => "New and Popular Right Now".into(),
		"added" => "Recently Added".into(),
		"toprated" | "rated" => "Top Rated of All Time".into(),
		"completed" => "Finished and Loved".into(),
		"short" => "Short Reads".into(),
		"binge" => "Long and Finished".into(),
		"views90" => "Most Viewed in 90 Days".into(),
		"week" => "Updated This Week".into(),
		_ => "Little Known, Well Rated".into(),
	}
}

/// Where a row's titles come from. Only browse filters by the settings; the rest are
/// filtered here.
#[derive(Clone, Copy)]
enum Feed {
	Browse { page: i32 },
	Cards { paged: bool },
	Latest,
	Rankings,
}

fn feed(id: &str, page: i32) -> Result<Option<(Feed, Request)>> {
	let mut params = BrowseParams::sorted(page, "follows");
	if params.matches_nothing() {
		return Ok(None);
	}
	let api = |path: String, paged: bool| -> Result<Option<(Feed, Request)>> {
		Ok(Some((
			Feed::Cards { paged },
			json_request(format!("{BASE_URL}{path}"))?,
		)))
	};
	let top = |kind: &str| api(format!("/api/top?kind={kind}&origin=all&page={page}"), true);
	// Lists without paging have only the one page.
	if page > 1 && matches!(id, "popular" | "fresh" | "views90") {
		return Ok(None);
	}
	match id {
		"popular" => {
			return api(
				format!("/api/home/popular?period={}", settings::popular_period()),
				false,
			);
		}
		"fresh" => return api("/api/home/popular?period=month".into(), false),
		"added" => return top("new"),
		"toprated" | "rated" => return top("rated"),
		"followed" => match settings::most_read_period().as_str() {
			"all" => return top("followed"),
			period => params.year = Some(year(period)),
		},
		"latest" => {
			return Ok(Some((
				Feed::Latest,
				json_request(format!("{BASE_URL}/api/latest?page={page}"))?,
			)));
		}
		"views90" => {
			return Ok(Some((
				Feed::Rankings,
				rsc::request("/rankings?kind=views90")?,
			)));
		}
		"genre" => params.tags = vec![genre()],
		"publisher" => params.publisher = Some(publisher()),
		"best" => {
			params.sort = Some("rating".into());
			params.year = Some(year(&settings::best_of_year()));
		}
		"completed" => {
			params.sort = Some("rating".into());
			params.statuses = vec!["completed".into()];
		}
		"short" => {
			params.sort = Some("rating".into());
			params.statuses = vec!["completed".into()];
			params.chapters = (None, Some(30));
		}
		"binge" => {
			params.sort = None;
			params.statuses = vec!["completed".into()];
			params.chapters = (Some(100), None);
		}
		"week" => {
			params.sort = Some("updated".into());
			params.updated = Some("7".into());
		}
		"gems" => {
			params.score = Some("8".into());
			params.ascending = true;
		}
		_ => bail!("Unknown listing"),
	}
	Ok(Some((Feed::Browse { page }, json_request(params.url())?)))
}

fn cards(feed: Feed, response: Response) -> Result<(Vec<Card>, bool)> {
	Ok(match feed {
		Feed::Browse { page } => {
			let list: CardList = parse(response)?;
			let has_next_page = list.pages.is_some_and(|pages| page < pages);
			(list.items, has_next_page)
		}
		Feed::Cards { paged } => {
			let items = parse::<CardList>(response)?.items;
			let has_next_page = paged && items.len() == TOP_PAGE_SIZE;
			(items, has_next_page)
		}
		Feed::Latest => {
			let items: Vec<Card> = parse::<LatestList>(response)?
				.items
				.into_iter()
				.map(|item| item.manga)
				.collect();
			let has_next_page = !items.is_empty();
			(items, has_next_page)
		}
		Feed::Rankings => (
			Flight::new(response)?
				.find::<Rankings>(|object| {
					object.contains_key("kinds") && object.contains_key("first")
				})
				.ok_or_else(|| error!("Toonkotsu did not return this ranking"))?
				.first,
			false,
		),
	})
}

pub fn listing_page(id: &str, page: i32) -> Result<MangaPageResult> {
	let Some((feed, request)) = feed(id, page)? else {
		return Ok(MangaPageResult::default());
	};
	let (items, has_next_page) = cards(feed, request.send()?)?;
	let shown = Shown::new();
	Ok(MangaPageResult {
		entries: items
			.into_iter()
			.filter(|card| shown.allows(card))
			.map(Card::into_manga)
			.collect(),
		has_next_page,
	})
}

fn fill(
	(id, layout): (&str, Layout),
	name: &str,
	feed: Feed,
	response: Response,
) -> Result<HomeComponentValue> {
	let shown = Shown::new();
	let listing = Some(Listing {
		id: id.into(),
		name: name.into(),
		kind: ListingKind::Default,
	});
	if layout == Layout::Chapters {
		let entries = parse::<LatestList>(response)?
			.items
			.into_iter()
			.filter(|item| shown.allows(&item.manga))
			.filter_map(|item| {
				let chapter = item.chapters.into_iter().next()?.into_chapter();
				Some(MangaWithChapter {
					manga: item.manga.into_manga(),
					chapter: Chapter {
						url: None,
						..chapter
					},
				})
			})
			.collect();
		return Ok(HomeComponentValue::MangaChapterList {
			page_size: Some(5),
			entries,
			listing,
		});
	}
	let items = cards(feed, response)?
		.0
		.into_iter()
		.filter(|card| shown.allows(card));
	if layout == Layout::Featured {
		return Ok(HomeComponentValue::BigScroller {
			entries: items
				.map(|card| card.into_full_manga(None, Vec::new()))
				.collect(),
			auto_scroll_interval: Some(8.0),
		});
	}
	let entries: Vec<Link> = items.map(|card| card.into_manga().into()).collect();
	Ok(match layout {
		Layout::Ranked(page_size) => HomeComponentValue::MangaList {
			ranking: true,
			page_size: Some(page_size),
			entries,
			listing,
		},
		_ => HomeComponentValue::Scroller { entries, listing },
	})
}

impl Home for Toonkotsu {
	fn get_home(&self) -> Result<HomeLayout> {
		let shown = settings::home_sections();
		let mut sections = Vec::new();
		let mut requests = Vec::new();
		for section @ (id, _) in SECTIONS {
			if shown
				.as_ref()
				.is_some_and(|shown| !shown.iter().any(|value| value == id))
			{
				continue;
			}
			if let Some((feed, request)) = feed(id, 1)? {
				sections.push((section, title(id), feed));
				requests.push(request);
			}
		}

		send_partial_result(&HomePartialResult::Layout(HomeLayout {
			components: sections
				.iter()
				.map(|((_, layout), name, _)| HomeComponent {
					title: Some(name.clone()),
					subtitle: None,
					value: match layout {
						Layout::Featured => HomeComponentValue::empty_big_scroller(),
						Layout::Ranked(_) => HomeComponentValue::empty_manga_list(),
						Layout::Chapters => HomeComponentValue::empty_manga_chapter_list(),
						Layout::Row => HomeComponentValue::empty_scroller(),
					},
				})
				.collect(),
		}));

		// Returning the final layout removes failed-section placeholders.
		let mut error = None;
		let components = sections
			.into_iter()
			.zip(Request::send_all(requests))
			.filter_map(|((section, name, feed), response)| {
				match response
					.map_err(Into::into)
					.and_then(|response| fill(section, &name, feed, response))
				{
					Ok(value) => Some(HomeComponent {
						title: Some(name),
						subtitle: None,
						value,
					}),
					Err(err) => {
						error = Some(err);
						None
					}
				}
			})
			.collect::<Vec<_>>();
		match error {
			Some(error) if components.is_empty() => Err(error),
			_ => Ok(HomeLayout { components }),
		}
	}
}
