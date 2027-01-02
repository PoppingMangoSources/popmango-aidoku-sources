use crate::helpers::{chapter_name, cover};
use aidoku::{
	Chapter, Manga, MangaWithChapter,
	alloc::{String, Vec},
	imports::{
		html::{Document, Html},
		std::parse_date_with_options,
	},
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Rendered {
	pub rendered: String,
}

#[derive(Deserialize)]
struct Media {
	source_url: Option<String>,
}

#[derive(Deserialize)]
struct Term {
	slug: String,
	name: String,
}

#[derive(Deserialize)]
struct Embedded {
	#[serde(rename = "wp:featuredmedia")]
	media: Option<Vec<Media>>,
	#[serde(rename = "wp:term")]
	terms: Option<Vec<Vec<Term>>>,
}

/// A novel's page, or a chapter's post.
#[derive(Deserialize)]
pub struct Entry {
	slug: String,
	title: Option<Rendered>,
	pub content: Option<Rendered>,
	date_gmt: Option<String>,
	jetpack_featured_media_url: Option<String>,
	#[serde(rename = "_embedded")]
	embedded: Option<Embedded>,
}

fn plain(text: String) -> String {
	Html::unescape(&text).unwrap_or(text)
}

impl Entry {
	pub fn html(&self) -> Option<Document> {
		Html::parse_fragment(&self.content.as_ref()?.rendered).ok()
	}

	// Older novels have their cover only in the text
	pub fn into_card(self, html: Option<&Document>) -> Option<Manga> {
		Some(Manga {
			key: self.slug,
			title: plain(self.title?.rendered),
			cover: self
				.embedded
				.and_then(|embedded| embedded.media?.into_iter().next()?.source_url)
				.or_else(|| html?.select_first("img")?.attr("src"))
				.map(|url| cover(&url)),
			..Default::default()
		})
	}

	// A chapter's post is filed under its novel and under the novel's "-chapters", news isn't
	pub fn into_update(self) -> Option<MangaWithChapter> {
		let terms = self.embedded?.terms?.into_iter().flatten();
		let (chapters, novels): (Vec<Term>, Vec<Term>) =
			terms.partition(|term| term.slug.ends_with("-chapters"));
		chapters.first()?;
		let novel = novels.into_iter().next()?;
		let mut chapter = Chapter {
			key: self.slug,
			date_uploaded: self.date_gmt.and_then(|date| {
				parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ss", "en_US_POSIX", "UTC")
			}),
			..Default::default()
		};
		chapter_name(&mut chapter, plain(self.title?.rendered));
		Some(MangaWithChapter {
			manga: Manga {
				key: novel.slug,
				title: plain(novel.name),
				cover: self
					.jetpack_featured_media_url
					.filter(|url| !url.is_empty())
					.map(|url| cover(&url)),
				..Default::default()
			},
			chapter,
		})
	}
}
