# Patterns from the sources we built

Working code for problems we have already solved, so a new source starts from it instead of a fresh
search. Each block is copied from the source named in its fence. `upstream:` is what is merged now;
a commit id is older code that was replaced but is worth keeping.

- The rules live in [standards.md](standards.md) and win over anything here. When kkantan changes
  one, change that row first, then the block here that breaks it.
- `scripts/check-patterns.py` fails when a quoted block no longer matches its source, and runs weekly
  in **Host reference**. A changed `upstream:` block usually means the merged way moved on.
- For something not listed, `python3 scripts/upstream-usage.py --feature '<regex>'` finds who does it.
- What the app itself can do is in [capabilities.md](capabilities.md).

## Start from how the site is built

`scripts/starter.py <id> <engine>` fills a fresh scaffold with compiling code for the engine: search,
sorts, listings, home, details, chapters, pages, links and tests. Every url, field and selector in it
is a placeholder.

| How to tell | Starter | Merged source to read | Notes |
|---|---|---|---|
| WordPress: `wp-content` in the page | none, use a template | `madara`, `mangathemesia`, `iken`, `keyoapp` consumers | AGENTS.md / CLAUDE.md section 12 lists every template |
| Empty root element, requests returning JSON | `json-api` | `en.lgbtoon`, `en.baetoon`, `en.atsumaru` | Prefer this API over parsing pages, whatever draws them |
| Every request is a POST to one method url (`/rpc/...`) | `json-api` | `multi.onisaga` (`src/api.rs`) | Drop empty lists from the body: its validation refuses them |
| One POST endpoint taking a `query` | `graphql` | `multi.xcomic`, `en.mkissa` | Errors arrive with a 200; one small query for cards, one for details |
| `self.__next_f.push(` in the page's scripts | `nextjs` | `templates/toonz`, `templates/vinetheme`, `en.templescan` | Next.js with server components ("flight" data) |
| Same, and pages answer the `RSC` header | `nextjs` | `en.toonkotsu` (`src/rsc.rs`) | Smaller than the page, and a row per line |
| `<script id="__NEXT_DATA__">` | `json-api`, reading the script | `en.flamecomics`, `templates/mangak` | Never `/_next/data/<build id>/`: the id changes on every deploy |
| `wire:snapshot` or `wire:id` attributes | `html` | `templates/keyoapp` (`src/livewire.rs`) | Laravel Livewire; the first page is plain HTML, more needs `/livewire/update` |
| `__sveltekit` in the page | `json-api` or `graphql` | `en.mkissa` | Look for the API behind it first |
| The data is in the HTML | `html` | `en.mangapill`, `en.mangakatana`, `en.vymanga` | |
| The whole catalogue comes in one response | `json-api` | `templates/dante` on `main` | Filter and page it locally; nothing else to ask |
| The reader builds its page list in script | any, plus `--webview` | `en.webnex`, `en.mkissa` | Last resort, see Readers |

### Next.js flight data

The scripts join into one string of rows; take a value by the property in front of it. A script's text
is `data()` in the app and `html()` in the test runner.

```rust upstream:templates/toonz/src/rsc.rs
fn decode(page: &Document) -> String {
	let mut flight = String::new();
	// A slide record can span several script chunks.
	for data in page
		.select("script:not([src])")
		.into_iter()
		.flatten()
		.filter_map(|script| script.data().or_else(|| script.html()))
	{
		let Some(chunk) = data.trim().strip_prefix("self.__next_f.push(") else {
			continue;
		};
		if let Some(Ok((1, text))) = serde_json::Deserializer::from_str(chunk)
			.into_iter::<(u8, String)>()
			.next()
		{
			flight.push_str(&text);
		}
	}
	flight
}
// ...
fn extract_array<T: DeserializeOwned>(body: &str, property: &str) -> Option<Vec<T>> {
	body.match_indices(property).find_map(|(start, _)| {
		serde_json::Deserializer::from_str(&body[start + property.len()..])
			.into_iter::<Vec<T>>()
			.next()?
			.ok()
			.filter(|items| !items.is_empty())
	})
}
```

Asking for the payload itself instead of the page:

```rust upstream:sources/en.toonkotsu/src/rsc.rs
/// A page's server component payload, which the site sends for the `RSC` header.
pub fn request(path: &str) -> Result<Request> {
	let separator = if path.contains('?') { '&' } else { '?' };
	Ok(Request::get(format!("{BASE_URL}{path}{separator}_rsc"))?
		.header("RSC", "1")
		.header("Referer", &format!("{BASE_URL}/"))
		// Without it the site answers a script that sets it and reloads.
		.header("Cookie", "tkv=1"))
}
```

A long string is sent once as its own `<id>:T<hex length>,<text>` row and referred to as `$<id>`, so a
description can read `$1f`. The length counts bytes.

```rust upstream:templates/vinetheme/src/rsc.rs
pub fn text<'a>(body: &'a str, value: &'a str) -> Result<Cow<'a, str>> {
	let Some(id) = value
		.strip_prefix('$')
		.filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()))
	else {
		return Ok(Cow::Borrowed(value));
	};
	let (_, row) = rows(body)
		.find(|(key, _)| *key == id)
		.ok_or(error!("Missing chapter text"))?;
	match row {
		Row::Text(text) => Ok(Cow::Borrowed(text)),
		Row::Json(json) => Ok(Cow::Owned(serde_json::from_str(json)?)),
	}
}
```

## Requests a site refuses

Work down this list and stop at the first that answers. Try each with a plain request before writing
any of it into a source.

1. The site's own `Referer` and an `Accept` that fits the request.
2. The headers a browser sends when it opens a page. Temple Scan and Paradise answer a challenge
   without them. Keep them off image requests.
3. The cookie the site sets for a preference (Toonz `reader_prefs`, Toonkotsu `tkv=1`).
4. The cookie a small inline script sets, run in a `JsContext` (Webnex, below).
5. A web view.

```rust upstream:sources/en.templescan/src/helpers.rs
// Without the headers a browser sends when it opens a page, the site redirects to its check page.
pub fn build_request(url: &str) -> Result<Request> {
	Ok(Request::get(url)?
		.header("Referer", &format!("{BASE_URL}/"))
		.header(
			"Accept",
			"text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
		)
		.header("Sec-Fetch-Dest", "document")
		.header("Sec-Fetch-Mode", "navigate")
		.header("Sec-Fetch-Site", "none"))
}
```

Don't set a `User-Agent`: the app adds its web view's own one, and the stored cookies, to every
request that has none. The test runner doesn't, so a 403 seen only in tests is the runner
([testing.md](testing.md)).

A gate that only sets a cookie from a script needs no web view. The script runs in a `JsContext`,
which has no `document`, so give it the few parts it reads:

```rust upstream:sources/en.webnex/src/helpers.rs
// The reader and series gates set their cookies from a script, not a header. The site scrambles
// that script differently for every request, so it is run rather than read.
pub fn script_cookie(script: &str) -> Option<String> {
	JsContext::new()
		.eval(&format!(
			"{DOCUMENT_JS}try {{ {script}\n }} catch (_) {{}} cookies.join('; ')"
		))
		.ok()
		.filter(|cookies| cookies.starts_with("wnx_"))
}
```

A site that rate-limits says so in the body or in `Retry-After`. Wait the time it names a few times,
then fail with its message (`api_pages` in `en.mkissa`):

```rust upstream:sources/en.mkissa/src/reader.rs
		// Quick reads draw a captcha or "try again in N seconds", both gone a moment later
		let captcha = error.message == "NEED_CAPTCHA";
		let wait = if captcha {
			Some(2)
		} else {
			error.message.split("again in ").nth(1).map(|rest| {
				rest.split(' ')
					.next()
					.and_then(|seconds| seconds.parse().ok())
					.unwrap_or(1)
			})
		};
		attempts -= 1;
		match wait {
			Some(wait) if attempts > 0 => sleep(wait),
			_ if captcha => return Ok(None),
			_ => bail!("MKissa: {}", error.message),
```

## Readers

### Page list out of a web view

For a reader that decodes its page list in the site's own script. Webnex tries the plain requests
first and only opens the web view when they stop working, which keeps chapters fast and survives the
site changing its list.

```rust upstream:sources/en.webnex/src/reader.rs
// Runs before the site's scripts and keeps the page list once the reader has decoded it. The web
// view is never on screen, so it draws no frames, and the page starts its reader on one.
const CAPTURE_SCRIPT: &str = r#"{
	window.requestAnimationFrame = (run) => setTimeout(() => run(performance.now()), 16);
	const keep = (value) => {
		const pages = value?.pages ?? value;
		if (Array.isArray(pages) && pages.length && pages.every((page) => /^(https:\/\/|\/api\/image\/)/.test(page)))
			window.__aidokuPages ??= JSON.stringify(pages);
		return value;
	};
	const parse = JSON.parse;
	JSON.parse = function () {
		return keep(parse.apply(this, arguments));
	};
	const json = Response.prototype.json;
	Response.prototype.json = function () {
		return json.call(this).then(keep);
	};
}"#;
// ...
fn captured_pages(chapter_key: &str) -> Result<Vec<String>> {
	let view = WebView::new();
	view.add_user_script(WebViewUserScript {
		source: CAPTURE_SCRIPT.into(),
		for_main_frame_only: true,
		..Default::default()
	})?;
	// The blocking load never returns if the navigation fails; the poll has a deadline.
	view.load(Request::get(chapter_url(chapter_key))?)?;
	for _ in 0..20 {
		// An eval can fail while the page is busy.
		if let Ok(pages) = view.eval("window.__aidokuPages ?? 'pending'")
			&& pages != "pending"
		{
			return Ok(serde_json::from_str(&pages)?);
		}
		sleep(1);
	}
	bail!("Webnex may have changed how it opens chapters")
}
```

What each part is for, all learnt in the app after Chromium passed:

- The web view is never on screen. It has no size, draws no frames and reports nothing as visible, so
  a page that starts on `requestAnimationFrame` or an `IntersectionObserver` waits forever. Replace
  the frame with a timer before the site's scripts run. `templates/madara/src/web.rs` (`VIEWPORT`)
  adds a size and an observer for lazy images.
- `load`, then poll. `load_blocking` never returns when the page fails to load.
- `eval` gives an error for `undefined`, so return a word such as `'pending'` while waiting.
  `eval_async` crashes the app before 0.9 and gave
  MKissa no result, so no merged source uses it.
- `for_main_frame_only` keeps the script out of the frames a human check runs in.
- Capture what the site parses (`JSON.parse`, `Response.json`) rather than copying its decoder.
- `minAppVersion` is 0.8.4 for a user script.
- Test it with `scripts/check-webview.py` before giving anyone a build.

**Making the next chapter faster.** MKissa keeps the loaded page in a `RefCell` on the source and has
the site's own router open the next chapter in it, so only the first chapter pays for the load. It
starts over when that fails, and for a chapter the page already showed, which parses nothing new.

```rust upstream:sources/en.mkissa/src/reader.rs
// Keeps the last page loaded, so later chapters route inside it instead of reloading
#[derive(Default)]
pub struct Reader {
	web_view: Option<WebView>,
	opened: Vec<String>,
}
// ...
		let mut found = None;
		if let Some(web_view) = self.web_view.take()
			&& !self.opened.contains(&chapter_path)
			&& web_view
				.eval(&format!(
					"window['{RESULT_TOKEN}'].open({}, {})",
					serde_json::to_string(&chapter_path)?,
					serde_json::to_string(chapter)?
				))
				.is_ok() && let Some(result) = wait_for_pages(&web_view, 10)?
		{
			found = Some((web_view, result));
		}
		let (web_view, result) = match found {
```

**A human check** is for the reader to pass, not the source. Offer a web login in `settings.json` that
opens the site; the source's web view shares its cookies. When the check is still up after a wait,
fail with a message naming that setting.

```json upstream:sources/en.mkissa/res/settings.json
				"type": "login",
				"method": "web",
				"key": "verify",
				"title": "Pass Human Check",
				"logoutTitle": "Reset Session",
				"url": "https://mkissa.to/",
				"clearCookiesOnLogOut": true
```

### Signed requests and encrypted pages

Toonkotsu's first site signed every read with a key it served masked, and encrypted each page. The
site has dropped both, so this is the only copy to read: `git show c47b763:sources/en.toonkotsu/src/reader.rs`.
It has the masked key (`Signer::new`), the HMAC header, requests made inside the web view for its
session cookie (`Site::get`) and one decision per kind of refusal (`retry_for`). Philia Scans on
`main` decrypts pages the same way today.

The key and nonce travel to the image step in the page's context:

```rust c47b763:sources/en.toonkotsu/src/reader.rs
					let mut context = PageContext::new();
					context.insert("key".into(), key);
					context.insert("nonce".into(), nonce);
					PageContent::url_context(url, context)
// ...
/// Pages are AES-CTR encrypted, with the first eight bytes of the nonce followed by a
/// 64-bit block counter.
pub fn decrypt_page(data: &mut [u8], key: &str, nonce: &str) -> Result<()> {
	let key = decode(key)?;
	let nonce = decode(nonce)?;
	if nonce.len() < 8 {
		bail!("Toonkotsu sent a page nonce shorter than eight bytes");
	}
	let mut counter = [0u8; 16];
	counter[..8].copy_from_slice(&nonce[..8]);
	match key.len() {
		16 => ctr::Ctr64BE::<aes::Aes128>::new(key.as_slice().into(), &counter.into())
			.apply_keystream(data),
		24 => ctr::Ctr64BE::<aes::Aes192>::new(key.as_slice().into(), &counter.into())
			.apply_keystream(data),
		32 => ctr::Ctr64BE::<aes::Aes256>::new(key.as_slice().into(), &counter.into())
			.apply_keystream(data),
		length => bail!("Toonkotsu sent a {length}-byte page key, which is not an AES key size"),
	}
	Ok(())
}
```

Mangago encrypts the page list instead, with AES-CBC and keys read out of its script:

```rust upstream:sources/en.mangago/src/crypto.rs
type Aes128CbcDec = Decryptor<Aes128>;
// ...
pub fn decrypt_key_iv(message: &[u8], key: &[u8], iv: &[u8]) -> Option<Vec<u8>> {
	Aes128CbcDec::new_from_slices(key, iv)
		.ok()
		.and_then(|cipher| cipher.decrypt_padded_vec_mut::<NoPadding>(message).ok())
}
```

### Images that arrive in pieces

A `PageImageProcessor` gets the image after the request and returns the one to show. Tiles shuffled in
a grid are copied back one rectangle at a time (`process_page_image` in `en.mangago/src/lib.rs`):

```rust upstream:sources/en.mangago/src/lib.rs
			let src_rect = Rect::new(sx, sy, unit_width, unit_height);
			let dst_rect = Rect::new(dx, dy, unit_width, unit_height);

			canvas.copy_image(&response.image, src_rect, dst_rect);
		}

		Ok(canvas.get_image())
```

A page sent as an SVG of stacked slices is drawn slice by slice (`stitch` in
`en.toonkotsu/src/reader.rs`). The app can't decode an SVG, so tell it by its bytes: a page out of the
app's disk cache has no headers. Leave an image alone when there is nothing to undo, and never drop
one that fails.

### Links that expire

Give the page its chapter in `PageContext` and fetch the list again when a link is past its time, once
for the whole chapter. OniSaga does the same with a url fragment.

```rust upstream:templates/obsidian/src/imp.rs
		if let Some(chapter) = context.as_ref().and_then(|context| context.get("chapter"))
			&& is_expired(&url, now)
		{
			let path = url_path(&url).to_string();
			let fresh = |urls: &[String]| {
				urls.iter()
					.find(|u| url_path(u) == path && !is_expired(u, now))
					.cloned()
			};
			let cached = renewed
				.borrow()
				.as_ref()
				.filter(|(id, _)| id == chapter)
				.and_then(|(_, urls)| fresh(urls));
			url = match cached {
				Some(url) => url,
				None => {
					let urls = chapter_urls(params, chapter)?;
					let url = fresh(&urls).ok_or_else(|| error!("Page not found in chapter"))?;
					*renewed.borrow_mut() = Some((chapter.clone(), urls));
					url
				}
			};
		}
		Ok(Request::get(url)?.header("Referer", &format!("{}/series", params.base_url)))
```

### An empty page list

Refuse it, along with a list holding a blank url, so the reader sees a message instead of nothing.

```rust main:scripts/starters/common/src/lib.rs
		let pages = reader::pages(&manga.key, &chapter.key)?;
		if pages.is_empty() {
			bail!("This chapter has no pages");
		}
		Ok(pages)
```

## Home

### Featured rows

`BigScroller` is the one component that shows details. It draws the author, the description and the
tags as pills, as many as fit the width, so the score goes first:

```rust upstream:sources/en.vymanga/src/helpers.rs
	let mut pills = Vec::new();
	for stat in slide.select("li").into_iter().flatten() {
		if stat.select_first(".fa-star").is_some() {
			let rating = stat.text().unwrap_or_default();
			if let Some((score, votes)) = rating.split_once("/10")
				&& votes.trim_matches([' ', '(', ')']) != "0"
			{
				pills.push(format!("★ {score}"));
			}
		} else if stat.select_first(".fa-eye").is_some() {
			pills.extend(stat.text().map(|views| format!("{views} views")));
		} else if stat.select_first(".fa-user-edit").is_some() {
			manga.authors = stat
				.untrimmed_text()
				.and_then(|authors| credits(authors.split(",  ").map(|name| name.trim().into())));
		} else if let Some(status) = status(stat.text()) {
			manga.status = status;
		}
	}
	pills.extend(manga.tags.take().into_iter().flatten());
	manga.tags = (!pills.is_empty()).then_some(pills);
```

- The status goes in `manga.status`, not in a pill.
- The rating badge sits in the pill row, so a featured series with no tags loses it. Fall back to its
  type.
- The description is drawn as it is. Strip HTML, and don't escape Markdown.
- When the feed leaves these out, ask for all the featured series in one lookup, not one each
  (`fill` in `en.atsumaru/src/home.rs`).

### Loading rows together

Send the empty layout, ask for every row at once, and return only the rows that loaded. A row that
fails is left out; the last error is shown only when none load.

```rust upstream:sources/en.atsumaru/src/home.rs
		let mut last_error = None;
		// Returning the final layout removes failed-section placeholders.
		let components = sections
			.into_iter()
			.zip(Request::send_all(requests))
			.filter_map(|((id, name), response)| {
				let value = response
					.map_err(Into::into)
					.and_then(|response| fill(id, &name, response))
					.map_err(|error| last_error = Some(error))
					.ok()?;
				Some(HomeComponent {
					title: Some(name),
					subtitle: None,
					value,
				})
			})
			.collect::<Vec<_>>();
		if components.is_empty()
			&& let Some(error) = last_error
		{
			return Err(error);
		}
		Ok(HomeLayout { components })
```

### Rows the reader can turn off or time

Atsumaru lists its rows in one table of id and title, hides those missing from a `homeSections`
multi-select, and adds the chosen period to the title of a ranked row ("Popular This Week"). A row
that is off sends no request.

## Settings and ratings

**Unset is not cleared.** `defaults_get` gives `None` until the reader touches a list and an empty one
once they clear it. Take the default only for `None`; a cleared list shows nothing.

```rust upstream:sources/en.atsumaru/src/settings.rs
fn stored_list(key: &str, default: &[&str]) -> Vec<String> {
	defaults_get::<Vec<String>>(key)
		.unwrap_or_else(|| default.iter().map(|value| (*value).into()).collect())
}
// ...
// A saved value the site no longer offers is dropped.
pub fn content_types() -> Vec<String> {
	let mut types = stored_list("contentTypes", &CONTENT_TYPES);
	types.retain(|kind| CONTENT_TYPES.contains(&kind.as_str()));
	types
}
```

**Ratings as steps.** OniSaga lets the site's own adult confirmation follow one setting, where each
choice adds to the one before. There is no rating filter, since a filter can't give the confirmation:

```rust upstream:sources/multi.onisaga/src/settings.rs
// Each choice adds to the one before, as on the site. There is no Content rating search filter
// to override this: OniSaga only shows Mature and Explicit titles after its 18+ confirmation,
// which this setting gives, so a filter could not reach them on its own.
pub fn content_ratings() -> Vec<String> {
	let count = match defaults_get::<String>("contentRating").as_deref() {
		Some("safe") => 1,
		Some("adult") => 4,
		_ => 2,
	};
	["safe", "suggestive", "mature", "explicit"][..count]
		.iter()
		.map(|&rating| rating.into())
		.collect()
}
```

A site that only flags adult series says nothing about the rest: map an unset flag to
`ContentRating::Unknown`, not `Safe`. When the site has no rating at all, derive it from the genres.

**A search beats a setting.** A tag included in the search is taken off the excluded list for that
search only:

```rust upstream:sources/en.lgbtoon/src/lib.rs
		// An included tag in search overrides its exclusion in settings.
		let included = &search.included_tags;
		search.excluded_tags.retain(|tag| !included.contains(tag));
```

**Genres from the site, once.** OniSaga fills a filter and a setting from one request, kept in a
`RefCell` on the source (`src/filters.rs`). A list that doesn't change goes in `filters.json`, written
by a script in the source's `scripts/`.

**Novels beside comics.** Keep the kind in the key, since the same id can exist for both, and label the
title behind a `labelNovels` switch:

```rust upstream:sources/en.flamecomics/src/helpers.rs
pub fn novel_title(title: String, novel: bool) -> String {
	if novel && crate::settings::label_novels() && !title.ends_with("(Novel)") {
		format!("{title} (Novel)")
	} else {
		title
	}
}
```

## Where each source's traps are written down

| Trap | Read |
|---|---|
| Whole catalogue filtered locally, feeds joined by id | [dante](../../../../docs/subsystems/dante.md) |
| Livewire search, VIP chapters, two generations of one theme | [keyoapp-template](../../../../docs/subsystems/keyoapp-template.md) |
| Content cookie, challenged pages, streamed rows | [toonz](../../../../docs/subsystems/toonz.md) |
| JSON RPC limits, age cookie on images, signed manifests | [onisaga](../../../../docs/subsystems/onisaga.md) |
| Cookie gates, hidden web view, chapter uploads that share a number | [webnex](../../../../docs/subsystems/webnex.md) |
| Web view reader, pinned `JSON.parse`, waiting out limits | [mkissa](../../../../docs/subsystems/mkissa.md) |
| Encrypted pages, banner pages, web view key | [philiascans](../../../../docs/subsystems/philiascans.md) |
| Search by Typesense, group order, duplicate chapters | [atsumaru](../../../../docs/subsystems/atsumaru.md) |
| Server component details, SVG pages, tag groups | [toonkotsu](../../../../docs/subsystems/toonkotsu.md) |
| Mirrors, chapter index, upload sources | [kagane](../../../../docs/subsystems/kagane.md) |
| Editions of one title, feeds by GraphQL | [xcomic](../../../../docs/subsystems/xcomic.md) |
| Load-more requests, text chapters, cloned sites | [madara-template](../../../../docs/subsystems/madara-template.md) |
| Keys kept from an older version of a source | [mangapill](../../../../docs/subsystems/mangapill.md), [mangakatana](../../../../docs/subsystems/mangakatana.md) |
| Any other source | [docs/index.md](../../../../docs/index.md) |
