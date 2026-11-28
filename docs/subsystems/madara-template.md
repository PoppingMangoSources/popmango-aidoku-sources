---
title: Madara template
type: subsystem
created: 2026-11-28
updated: 2026-11-28
sources:
  - code: templates/madara/src/lib.rs
  - code: templates/madara/src/imp.rs
  - code: templates/madara/src/home.rs
  - code: templates/madara/src/helpers.rs
  - code: templates/madara/src/markdown.rs
  - code: templates/madara/src/settings.rs
  - code: templates/madara/src/test.rs
  - code: sources/en.zinmanga/src/lib.rs
  - code: sources/en.zazamanga/src/lib.rs
  - code: sources/en.bunmanga/src/lib.rs
  - code: sources/en.cocomic/src/lib.rs
  - ext: https://github.com/keiyoushi/extensions-source/tree/main/lib-multisrc/madara
verified_at: 54b2083
---

The Madara template covers WordPress sites on the Madara theme. Consumers on main: Bun Manga,
Cocomic (its own redesigned home and reader), Gourmet Scans, KS Group Scans, MangaFree,
MangaManiacs, MangaOwl.io, Manhua Next, Mangasushi, S2Manga, Tritinia Scans, and Zin Manga and
ZazaManga (a non-WordPress clone of the theme). Each consumer's `src/test.rs` runs one live round
trip: home, two browse pages, every sort, title search, genres, details, chapters, pages and
deep links.

> ⚠️ The home is read in the page's own order: each `.widget-manga-popular-slider` (a hero
> carousel, so a `BigScroller`), the `.page-listing-item` latest column (a chapter list linked to
> the `latest` listing), then each `.widget-manga-recent` chart. A chart whose rows name chapters
> with dates is a chapter list, otherwise a `MangaList`. Headings come from the page.

> ⚠️ Listings and home rows sort with `m_orderby`; the fork had sent `order`, which every site
> ignores. Zin Manga and ZazaManga take `orderby` instead (`order_parameter`). The home's latest
> column is the only listing.

> ⚠️ The `madara_load_more` POST hard-codes query keys that not every Madara version accepts
> (S2read's trending returns nothing through it). New consumers use
> `LoadMoreStrategy::Never`, the GET search form, which sends every filter as the site does.

> ⚠️ Status and lock pages: a 429 or 403 page parses as an empty one, so every fetch checks the
> status. Bun Manga answers a locked chapter with a 403 password page (a sum to solve), reported
> as locked rather than solved. Rows marked `premium`, `.required-login` or a paid `.coin` are
> locked chapters behind `showLocked`.

> ⚠️ Reader pages load `?style=list`, since a paged reader (Tritinia) shows one image otherwise.
> Text chapters (`.chapter-type-text`) become a Markdown text page through the converter merged
> with MangaThemesia, which needs app 0.8.3 for every consumer.

> ⚠️ `srcset` is chosen by its width descriptor; the old string comparison picked Gourmet's
> 9×12 thumbnail. A search card without a cover is kept (MangaOwl's rating sort).

> ⚠️ In `aidoku-test-runner`, `text_with_newlines()` returns `None` (its fragment has no
> `body`), so descriptions cannot be checked in tests; check them in the app.

> ⚠️ Zin Manga and ZazaManga: a query-less search pages badly (ZazaManga repeats page 1, Zin
> overlaps it), so browsing uses their `/manga` archive (`browse_path`, `?page=N`). ZazaManga's
> home is restyled and built in the source. Zin Manga loads chapters from
> `/api/comics/<slug>/chapters`. Keys on both have no trailing slash, and deep links keep the
> slash form of the link they get.

Not built: LinkManga (its WordPress answers "Error establishing a database connection"),
MangaGG (Cloudflare refuses this sandbox), MadaraDex (a custom theme whose image CDN needs
cookies from a web view), Sleepy Translations (left out by the owner). KenScans runs on the Iken
template, not Madara.
