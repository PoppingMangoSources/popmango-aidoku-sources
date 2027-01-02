use aidoku::{
	Chapter,
	alloc::{String, Vec},
	prelude::*,
};

// "LATEST MANGA UPDATES"
pub fn title_case(text: &str) -> String {
	text.split_whitespace()
		.map(|word| {
			let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
			format!("{first}{}", rest.to_lowercase())
		})
		.collect::<Vec<_>>()
		.join(" ")
}

// "Vol.3 Chapter 9 Part 1" and "Chap 73 END" into volume, number and "Part 1" or "END"
pub fn chapter_name(chapter: &mut Chapter, text: &str) {
	let (volume, name) = text
		.strip_prefix("Vol.")
		.and_then(|rest| rest.split_once(' '))
		.map_or((None, text), |(volume, name)| (volume.parse().ok(), name));
	chapter.volume_number = volume;
	let numbered = name
		.strip_prefix("Chapter ")
		.or_else(|| name.strip_prefix("Chap "))
		.and_then(|rest| {
			let (number, title) = rest.split_once(' ').unwrap_or((rest, ""));
			Some((number.parse().ok()?, title))
		});
	let title = match numbered {
		Some((number, title)) => {
			chapter.chapter_number = Some(number);
			title
		}
		None => {
			chapter.chapter_number = None;
			name
		}
	};
	chapter.title = (!title.is_empty()).then(|| title.into());
}
