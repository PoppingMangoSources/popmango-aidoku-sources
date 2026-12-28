use crate::{
	helpers::{BASE_URL, absolute_url, fetch},
	models::{PageData, PageKeys, Reader},
};
use aes::{
	Aes256, Block,
	cipher::{BlockCipherEncrypt, KeyInit},
};
use aidoku::{
	Page, PageContent, PageContext, Result,
	alloc::{String, Vec, string::ToString},
	imports::{
		js::{WebView, WebViewUserScript},
		net::Request,
		std::sleep,
	},
	prelude::*,
};
use base64::{Engine, prelude::BASE64_STANDARD};
use core::array::from_fn;
use hmac::{Hmac, Mac};
use sha2::Sha256;

// Keeps the key the site's reader asks for. The web view is never on screen, so it draws no
// frames, and the page starts its reader on one.
const CAPTURE_SCRIPT: &str = r#"{
	window.requestAnimationFrame = (run) => setTimeout(() => run(performance.now()), 16);
	const json = Response.prototype.json;
	Response.prototype.json = function () {
		return json.call(this).then((value) => {
			if (value?.chapterKeyB64) window.__aidokuKeys ??= JSON.stringify(value);
			return value;
		});
	};
}"#;

// Encrypted files start with this, then the width and height as two 16-bit numbers
const MAGIC: [u8; 2] = [0xff, 0x04];
const SIZE_LEN: usize = 4;

const BLOCK_LEN: usize = 16;
const BATCH: usize = 8;

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let reader: Reader = fetch(&format!("manga/{manga_key}/chapters/{chapter_key}"))?;
	if !reader.has_access {
		bail!("This chapter is locked; unlock it on the Philia Scans website to read it");
	}
	let mut pages = reader.chapter.pages;
	drop_banners(&mut pages);
	let key = if pages.iter().any(PageData::is_encrypted) {
		Some(captured_key(manga_key, chapter_key)?)
	} else {
		None
	};
	Ok(pages
		.into_iter()
		.map(|page| {
			let context = key.as_ref().filter(|_| page.is_encrypted()).map(|key| {
				let mut context = PageContext::new();
				context.insert("key".into(), key.clone());
				context.insert("position".into(), page.position.to_string());
				context
			});
			Page {
				content: PageContent::Url(absolute_url(page.url), context),
				..Default::default()
			}
		})
		.collect())
}

fn captured_key(manga_key: &str, chapter_key: &str) -> Result<String> {
	let view = WebView::new();
	view.add_user_script(WebViewUserScript {
		source: CAPTURE_SCRIPT.into(),
		for_main_frame_only: true,
		..Default::default()
	})?;
	// The blocking load never returns if the navigation fails; the poll has a deadline.
	view.load(Request::get(format!(
		"{BASE_URL}/series/{manga_key}/{chapter_key}"
	))?)?;
	for _ in 0..20 {
		// An eval can fail while the page is busy.
		if let Ok(keys) = view.eval("window.__aidokuKeys ?? 'pending'")
			&& keys != "pending"
		{
			return Ok(serde_json::from_str::<PageKeys>(&keys)?.chapter_key);
		}
		sleep(1);
	}
	bail!("Philia Scans did not open this chapter; try again in a moment")
}

// The site opens and closes most chapters with its own banner. It never encrypts them, but some
// story pages aren't encrypted either, so an outer page counts only beside an encrypted one.
pub fn drop_banners(pages: &mut Vec<PageData>) {
	let banner = |outer: &PageData, inner: &PageData| {
		outer.is_promo() || (!outer.is_encrypted() && inner.is_encrypted())
	};
	if let [.., inner, outer] = pages.as_slice()
		&& banner(outer, inner)
	{
		pages.pop();
	}
	if let [outer, inner, ..] = pages.as_slice()
		&& banner(outer, inner)
	{
		pages.remove(0);
	}
}

// AES-256 in counter mode from zero, with a key made from the chapter's key and the position.
// `None` for a file that isn't encrypted.
pub fn decrypt(data: &[u8], chapter_key: &str, position: &str) -> Option<Vec<u8>> {
	let mut image = data.strip_prefix(&MAGIC)?.get(SIZE_LEN..)?.to_vec();
	let chapter_key = BASE64_STANDARD.decode(chapter_key).ok()?;
	let mut mac = Hmac::<Sha256>::new_from_slice(&chapter_key).ok()?;
	mac.update(b"aesctr4:");
	mac.update(position.as_bytes());
	let cipher = Aes256::new_from_slice(&mac.finalize().into_bytes()).ok()?;
	for (batch, chunk) in image.chunks_mut(BATCH * BLOCK_LEN).enumerate() {
		let mut blocks: [Block; BATCH] =
			from_fn(|index| ((batch * BATCH + index) as u128).to_be_bytes().into());
		cipher.encrypt_blocks(&mut blocks);
		for (byte, key) in chunk.iter_mut().zip(blocks.iter().flatten()) {
			*byte ^= key;
		}
	}
	Some(image)
}
