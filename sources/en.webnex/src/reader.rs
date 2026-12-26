use crate::{
	helpers::{chapter_url, checked, script_cookie},
	models::ReaderPages,
};
use aidoku::{Page, Result, alloc::Vec, imports::net::Request, prelude::*};

pub fn pages(chapter_key: &str) -> Result<Vec<Page>> {
	let url = chapter_url(chapter_key);
	// The page list needs the cookie this script writes, and both need the chapter as referer.
	let response = Request::get(format!("{url}/open"))?
		.header("Referer", &url)
		.send()?;
	checked(&response)?;
	let cookie = script_cookie(&response.get_string()?)
		.ok_or_else(|| error!("Webnex did not open the chapter"))?;
	let data: ReaderPages = Request::get(format!("{url}/pages?f=3"))?
		.header("Cookie", &cookie)
		.header("Referer", &url)
		.json_owned()?;
	data.into_pages(&format!("/read/{chapter_key}"))
}
