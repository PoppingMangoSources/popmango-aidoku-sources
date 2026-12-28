use crate::{
	helpers::{BASE_URL, absolute_url, fetch, image_request},
	models::{PageData, PageKeys, Reader},
	settings,
};
use aes::{
	Aes256, Block,
	cipher::{BlockCipherEncrypt, KeyInit},
};
use aidoku::{
	HashMap, Page, PageContent, PageContext, Result,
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

// Encrypted files start with this, then the width and height as two 16-bit numbers, unencrypted
const MAGIC: [u8; 2] = [0xff, 0x04];
const SIZE_LEN: usize = 4;

// The site's own banners. It reuses the first three at several scales.
const BANNER_SHAPES: [(u32, u32); 3] = [(3360, 1440), (2912, 1632), (1064, 1684)];
const BANNER_SIZES: [(u32, u32); 5] = [
	(1000, 1300),
	(950, 1236),
	(1200, 1500),
	(1600, 1728),
	(1596, 761),
];

const OUTER: usize = 2;

const BLOCK_LEN: usize = 16;
const BATCH: usize = 8;

pub fn pages(manga_key: &str, chapter_key: &str) -> Result<Vec<Page>> {
	let reader: Reader = fetch(&format!("manga/{manga_key}/chapters/{chapter_key}"))?;
	if !reader.has_access {
		bail!("This chapter is locked; unlock it on the Philia Scans website to read it");
	}
	let mut pages = reader.chapter.pages;
	if settings::hide_watermark() {
		let sizes = outer_sizes(&pages);
		drop_banners(&mut pages, &sizes);
	}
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

fn is_banner_size((width, height): (u32, u32)) -> bool {
	BANNER_SIZES.contains(&(width, height))
		|| BANNER_SHAPES.into_iter().any(|(w, h)| {
			// A scaled copy is off by up to a pixel
			(width * h).abs_diff(height * w) <= w.max(h)
		})
}

pub fn encrypted_size(data: &[u8]) -> Option<(u32, u32)> {
	let [w1, w0, h1, h0] = *data.strip_prefix(&MAGIC)?.first_chunk::<SIZE_LEN>()?;
	Some((
		u16::from_be_bytes([w1, w0]).into(),
		u16::from_be_bytes([h1, h0]).into(),
	))
}

// The sizes of the encrypted pages among the outer two at each end, by position. A page that
// doesn't answer is left out, which keeps it in the chapter.
fn outer_sizes(pages: &[PageData]) -> HashMap<i32, (u32, u32)> {
	let last = pages.len().saturating_sub(OUTER);
	let (positions, requests): (Vec<_>, Vec<_>) = pages
		.iter()
		.enumerate()
		.filter(|(index, page)| (*index < OUTER || *index >= last) && page.is_encrypted())
		.filter_map(|(_, page)| {
			let request = image_request(&absolute_url(page.url.clone()))
				.ok()?
				.header("Range", "bytes=0-5");
			Some((page.position, request))
		})
		.unzip();
	positions
		.into_iter()
		.zip(Request::send_all(requests))
		.filter_map(|(position, response)| {
			let data = response.ok()?.get_data().ok()?;
			Some((position, encrypted_size(&data)?))
		})
		.collect()
}

// Banners sit among the outer two pages at either end. The site leaves most of them unencrypted
// beside an encrypted story; some story pages aren't encrypted either, but then the pages next
// to them aren't. An encrypted banner is told by its size.
pub fn drop_banners(pages: &mut Vec<PageData>, sizes: &HashMap<i32, (u32, u32)>) {
	let mut banners = Vec::new();
	let mut check = |outer: [&PageData; OUTER], inner: &PageData| {
		for page in outer {
			let is_banner = if page.is_encrypted() {
				sizes
					.get(&page.position)
					.is_some_and(|size| is_banner_size(*size))
			} else {
				page.is_promo() || inner.is_encrypted()
			};
			if is_banner {
				banners.push(page.position);
			}
		}
	};
	if let [first, second, inner, ..] = pages.as_slice() {
		check([first, second], inner);
	}
	if let [.., inner, second, last] = pages.as_slice() {
		check([last, second], inner);
	}
	pages.retain(|page| !banners.contains(&page.position));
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
