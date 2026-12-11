---
title: Toonkotsu (en.toonkotsu)
type: subsystem
created: 2026-11-20
updated: 2026-12-11
sources:
  - code: sources/en.toonkotsu/src/lib.rs
  - code: sources/en.toonkotsu/src/api.rs
  - code: sources/en.toonkotsu/src/home.rs
  - code: sources/en.toonkotsu/src/models.rs
  - code: sources/en.toonkotsu/src/reader.rs
  - code: sources/en.toonkotsu/src/filters.rs
  - ext: https://github.com/Aidoku-Community/sources/tree/main/sources/en.toonkotsu
verified_at: 120048e
---

Toonkotsu rebuilt its site in December 2026 (a Next.js app over a JSON API). The old
`/cdn/v1/` catalogue, `hid` keys and encrypted reader are gone, so the source was rewritten
from upstream's crate and is back on `main` while `fix/en.toonkotsu` waits upstream. Facts
below come from a browser capture of the new site and Firecrawl reads; the sandbox itself
gets Cloudflare 403 on every request, so the live tests in `src/test.rs` cannot run here.

- **Keys** are the site's manga ids (`/manga/{id}`). Chapter ids start with the manga id
  and a `~` (`/read/{id}~...`), so a chapter url deep-links on its own
  (`sources/en.toonkotsu/src/lib.rs`, `keys_from_url`).
- **Browse** `/api/browse` returns 36 cards, `pages` and a 0-based `page`. Tags go by name
  (`tags`, `without`); MangaBaka detailed tags only by numeric id (`btags`, `bwithout`,
  with `bweight` and `bspoil` only alongside `btags`). Author and group filters take site
  slugs that cannot be derived from names, so the source has neither.
- **Home feeds** that are not browse (`/api/home/popular`, `/api/top`, `/api/latest`, the
  `/rankings?kind=views90` server component) ignore ratings, types and blocked tags, so
  `Shown` filters their cards locally (`sources/en.toonkotsu/src/models.rs`).
- **Details** come from the `/manga/{id}` server component (`RSC: 1`), searched by keys
  rather than position (`sources/en.toonkotsu/src/rsc.rs`). Chapters are
  `/api/chapters/{id}`, oldest first; an `alt` entry is another group's upload of a
  chapter the site lists once.
- **Pages** are `/api/page/{chapter id}/data/{index}`. Tall pages arrive as SVG made of
  base64 slices plus `<use>` copies, stitched on a canvas in
  `sources/en.toonkotsu/src/reader.rs`.

> ⚠️ Cards flag only `adult` (erotica and pornographic alike) or `suggestive`, and the
> server writes unset flags as `"$undefined"` and shared values as `"$..."` references.
> `present` in `models.rs` reads both as missing; a plain `Option<bool>` fails the card.

> ⚠️ A rated MangaBaka tag shows only by the site's own rule (`shows_rated` in
> `filters.rs`): rated 1 needs Suggestive, rated 2 needs Erotica or Pornographic. The
> Blocked Detailed Tags lists and detail tags both go through it.

> ⚠️ A tag the search includes overrides the same tag blocked in settings
> (`BrowseParams::url`); sending both makes the site return nothing.

> ⚠️ With a page processor registered the app skips image decoding, so SVG pages reach
> `process_page_image` as raw bytes; only responses whose content type names svg are
> stitched, everything else passes through.

> ⚠️ "Looked at lately" on the site is the reader's own history, so the home row in that
> slot is Top Rated of All Time (ranked) instead, at the owner's request.

## Reference implementations

- keiyoushi `src/en/toonkotsu` (updated for the new site) for the page url and the
  sliced SVG pages. Treat as a lead, not evidence.
