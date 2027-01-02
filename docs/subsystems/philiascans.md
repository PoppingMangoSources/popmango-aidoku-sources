---
title: Philia Scans (en.philiascans)
type: subsystem
created: 2026-12-28
updated: 2027-01-02
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/models.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/reader.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/rsc.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.philiascans/src/settings.rs
  - ext: https://philiascans.org
verified_at: aff923a
---

Merged upstream as #1033 and moved off `main`; the last copy is on `merged-sources`. Start any
change from upstream's crate ([[archives]]).

Philia Scans (`philiascans.org`) is a Next.js site with a JSON API at `/api` for details, chapters
and the reader. Browsing has no working API, so it reads the page's flight data (`RSC: 1`).

## Browsing

- `/all-mangas?page=1` answers without its list; the first page needs `page` left out.
- Filters are repeated keys with encoded brackets, `filter_genre%5B%5D=`.
- More than one genre works only with the cookie `philia_catalog_pass=1`, which the site's own
  script sets when a visitor opens the filters.
- Home needs five requests: three lists, the front page for Opened Today and Finished and Loved,
  and `/api/home-feed/near-you`.
- The site's script turns `views` into `trending`, which its menu names Hot This Week. Send `trending`.
- New chapters start in early access, so Just Updated marks them locked instead of hiding them.
- A page that no longer holds a row's data counts as an error (`cards` in `src/helpers.rs`). Home shows
  the rows that loaded and returns the error only when none did.

## Reader

- `/api/manga/{slug}/chapters/{chapter}` lists the pages. A page whose name ends in `_s` is
  encrypted: two marker bytes, the width and height, then AES-256 in counter mode from zero. The page
  key is an HMAC-SHA256 of `aesctr4:{position}` with the chapter's key.
- The site hands out a chapter key only to a browser that passed its own check. The source
  opens the chapter in the app's hidden web view, lets the site's reader run as it is, and keeps the
  key that reader receives, the way merged `en.webnex` does. A hidden web view draws no frames, so
  the script replaces `requestAnimationFrame`; without that the reader never starts.
- Plain requests don't get the key: `/api/reader/access-token` answers with a token, but
  `/api/chapters/{id}/page-keys` answered 404 with it, and again with a second token (2026-12-28).
- Every chapter tried on 2026-12-28 was encrypted, so every chapter needs the web view.
- The web view stays open between chapters, as merged `en.mkissa` keeps its own. The next chapter,
  of any series, is opened with the site's own router (`window.next.router.push`), and keys are
  kept by chapter id because the site asks for each only once per page load. If the open page gives
  no key in 8 seconds, a new web view loads the chapter from scratch.
- Timed in a hidden WebKit view on Linux: about 3 seconds for the first chapter, 2 for later ones,
  none for a chapter opened before.
- Most page links are on `media.philiascans.org`, the rest on the main host. The source uses each
  link as the site gives it, like the site's own reader. The media host refuses requests from this
  sandbox, so only pages on the main host were read here.

> ⚠️ The key capture was checked in a hidden WebKit view on Linux, not in the app. The test
> runner has no web view, so no test covers it; decryption is tested against openssl output.

## Banners

The artwork has no watermark. The site adds its own banner pages, one or two at either end of a
chapter. **Hide Watermark**, under Experimental and off by default like the merged `en.chikari`
setting, removes them. Only the outer two pages at each end are checked:

- An unencrypted page is dropped when the third page in from that end is encrypted, or when it is
  under `/media/promo/`. In 220 chapters every page this drops was an ad, a credits or recruiting
  page, or blank.
- Some banners are encrypted like the story. Their width and height are readable without the key,
  so the source asks for the first six bytes and compares them with the site's banner sizes. A new
  banner in another size would stay until its size is added.
