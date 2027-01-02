---
title: ReiManga (en.reimanga)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.reimanga/src/lib.rs
  - code: sources/en.reimanga/src/helpers.rs
  - code: sources/en.reimanga/src/home.rs
  - code: sources/en.reimanga/src/models.rs
  - code: sources/en.reimanga/src/reader.rs
  - code: sources/en.reimanga/src/test.rs
  - ext: https://reimanga.net
verified_at: 0e3a3dc
---

Search, details and home read the site's JSON API. Chapter lists and the reader nonce are only in
the page's server component payload, which `flight` in `src/helpers.rs` reads.

## Reader

`page_list` makes four requests: the chapter page for its nonce, `/api/reader/guard` for a signing
key, `/api/reader/chapter-token`, then the images. The last two carry an HMAC made with that key,
which the site hands to every visitor.

> ⚠️ Newer chapters are packed: a few files hold many images back to back. `into_urls` turns the
> index into one url per page with the byte range after `#`, and `get_image_request` sends it as a
> `Range` header. The range stays on the url because the app caches images by url, and without it
> every page of a file would show the first one.

## Home

> ⚠️ The latest updates feed has chapter numbers but no chapter ids, so those rows open the series.

That feed sends the score as a string where the others send a number, and trending sends genre names where the series endpoint sends
objects; `src/models.rs` reads both.

Not checked in the app yet.
