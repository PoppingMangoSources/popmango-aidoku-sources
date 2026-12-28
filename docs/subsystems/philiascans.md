---
title: Philia Scans (en.philiascans)
type: subsystem
created: 2026-12-28
updated: 2026-12-28
sources:
  - code: sources/en.philiascans/src
  - code: sources/en.philiascans/res
  - ext: https://philiascans.org
verified_at: 3349c62b
---

Philia Scans (`philiascans.org`) is a Next.js site with a JSON API at `/api` for details, chapters
and the reader. Browsing has no working API, so it reads the page's flight data (`RSC: 1`).

## Browsing

- `/all-mangas?page=1` answers without its list; the first page needs `page` left out.
- Filters are repeated keys with encoded brackets, `filter_genre%5B%5D=`.
- More than one genre works only with the cookie `philia_catalog_pass=1`, which the site's own
  script sets when a visitor opens the filters.
- Home needs five requests: three lists, the front page for Opened Today and Finished and Loved,
  and `/api/home-feed/near-you`.
- New chapters start in early access, so Just Updated marks them locked instead of hiding them.

## Reader

- `/api/manga/{slug}/chapters/{chapter}` lists the pages. A page whose name ends in `_s` is
  encrypted: two marker bytes, the width and height, then AES-256 in counter mode from zero. The page
  key is an HMAC-SHA256 of `aesctr4:{position}` with the chapter's key.
- The site hands out a chapter key only to a browser that passed its own check. The source
  opens the chapter in the app's hidden web view, lets the site's reader run as it is, and keeps the
  key that reader receives, the way merged `en.webnex` does. A hidden web view draws no frames, so
  the script replaces `requestAnimationFrame`; without that the reader never starts.
- Every chapter tried on 2026-12-28 was encrypted, so every chapter opens the web view once.
- Most page links are on `media.philiascans.org`, the rest on the main host. The source uses each
  link as the site gives it, like the site's own reader. The media host refuses requests from this
  sandbox, so only pages on the main host were read here.

> ⚠️ The key capture was checked in a hidden WebKit view on Linux, not in the app. The test
> runner has no web view, so no test covers it; decryption is tested against openssl output.

## Banners

The artwork has no watermark. The site adds its own banner pages at the start or end of a
chapter. They are never encrypted, so an outer page is dropped when it is unencrypted beside an
encrypted one, or when it is under `/media/promo/`. A banner that is encrypted would stay.
