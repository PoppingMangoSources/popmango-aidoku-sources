use crate::{
	helpers::{chapter_name, chapters, cover, details},
	home::picks,
};
use aidoku::{Chapter, ContentRating, Manga, MangaStatus, alloc::vec, imports::html::Html};
use aidoku_test::aidoku_test;

#[aidoku_test]
fn review_details_and_chapters() {
	let html = Html::parse_fragment(
		r#"<h1>Name</h1><p>by Mo Qiu</p><p>Genres: BL, smut / m-preg,</p><p>Translation status: Finished</p>
		<p>TRIGGER WARNING: gore</p><h1>Adapted SUMMARY:</h1><p>One <em>day</em></p><p>CHAPTERS:</p><p>After</p>
		<p><a href="https://exiledrebelsscanlations.com/a-chapter-1/">A Chapter 1: One</a>
		<a href="https://exiledrebelsscanlations.com/a-chapter-2/">A V2 Chapter 2</a>
		<a href="https://exiledrebelsscanlations.com/a-chapter-2/">A V2 Chapter 2</a>
		<a href="https://exiledrebelsscanlations.com/novels/b/">B</a></p>"#,
	)
	.unwrap();
	let mut manga = Manga::default();
	details(&mut manga, &html, true);
	assert_eq!(manga.authors, Some(vec!["Mo Qiu".into()]));
	assert_eq!(
		manga.tags,
		Some(vec!["BL".into(), "Smut".into(), "M-preg".into()])
	);
	assert_eq!(manga.content_rating, ContentRating::NSFW);
	assert_eq!(manga.status, MangaStatus::Completed);
	assert_eq!(
		manga.description.as_deref(),
		Some("TRIGGER WARNING: gore\n\nOne *day*")
	);
	let chapters = chapters(&html);
	assert_eq!(chapters.len(), 2);
	assert_eq!(
		(
			chapters[0].volume_number,
			chapters[0].chapter_number,
			&chapters[0].title
		),
		(Some(2.0), Some(2.0), &None)
	);
}

#[aidoku_test]
fn review_chapter_names() {
	for (text, number, title) in [
		("IFOWP Chapter 40.5", Some(40.5), None),
		(
			"Under Clear Skies Chapter 27 and 28",
			Some(27.0),
			Some("Chapter 27 and 28"),
		),
		(
			"Under Clear Skies Chapter 88/89: Here",
			Some(88.0),
			Some("Chapter 88/89: Here"),
		),
		("BS138 Chapter 1: 99 Days", Some(1.0), Some("99 Days")),
		("GATSD END", None, Some("GATSD END")),
	] {
		let mut chapter = Chapter::default();
		chapter_name(&mut chapter, text.into());
		assert_eq!(
			(chapter.chapter_number, chapter.title.as_deref()),
			(number, title)
		);
	}
}

#[aidoku_test]
fn review_picks_and_covers() {
	let html = Html::parse_fragment(
		r#"<ul class="sub-menu"><li><a href="https://exiledrebelsscanlations.com/novels/a/">A &amp; B</a></li></ul>
		<div class="fl-photo-content"><a href="https://exiledrebelsscanlations.com/novels/a/"><img alt="A Cover by C" src="https://i0.wp.com/exiledrebelsscanlations.com/a.jpg?w=1170"></a></div>
		<div class="fl-photo-content"><a href="https://exiledrebelsscanlations.com/store/"><img src="/s.jpg"></a></div>"#,
	)
	.unwrap();
	let picks = picks(&html);
	assert_eq!(picks.len(), 1);
	assert_eq!(picks[0].title, "A & B");
	assert_eq!(
		picks[0].image_url.as_deref(),
		Some("https://i0.wp.com/exiledrebelsscanlations.com/a.jpg?w=480")
	);
	assert_eq!(
		cover("https://exiledrebelsscanlations.com/绝.jpg"),
		"https://i0.wp.com/exiledrebelsscanlations.com/%E7%BB%9D.jpg?w=480"
	);
}
