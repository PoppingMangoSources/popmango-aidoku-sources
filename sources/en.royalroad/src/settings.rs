use aidoku::imports::defaults::defaults_get;

pub fn show_locked_chapters() -> bool {
	defaults_get::<bool>("showLocked").unwrap_or(false)
}

pub fn show_author_notes() -> bool {
	defaults_get::<bool>("showAuthorNotes").unwrap_or(true)
}
