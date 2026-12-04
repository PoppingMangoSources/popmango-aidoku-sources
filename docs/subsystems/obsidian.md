---
title: Obsidian template (Ken Scans and Renascans)
type: subsystem
created: 2026-12-04
updated: 2026-12-04
sources:
  - code: templates/obsidian/src/lib.rs
  - code: templates/obsidian/src/imp.rs
  - code: templates/obsidian/src/home.rs
  - code: templates/obsidian/src/models.rs
  - code: templates/obsidian/src/helpers.rs
  - code: templates/obsidian/src/rsc.rs
  - code: templates/obsidian/src/test.rs
  - code: sources/en.kenscans
  - code: sources/en.renascans
  - ext: https://kencomics.com
  - ext: https://renascans.net
verified_at: eb6ed27
---

Ken Scans (`kencomics.com`) and Renascans (`renascans.net`) left the Iken API for one
same-origin `/api/v1` JSON backend with a Next.js front end. The `obsidian` template holds it;
each consumer is a `Params` block with its base URL and its home rows in site order
(`templates/obsidian/src/lib.rs:50`). It replaced the Iken v2 port, which lived in
`templates/iken/src/v2.rs` until 2026-12-04; [[iken-template]] covers the original API only.
Endpoints and home markup come from pages captured in the owner's browser on 2026-12-03,
because both sites answer this server with Cloudflare 403.

- **Browse:** `/api/v1/manga` with `limit`, `offset`, `sort` (`newest`, `rating`, `title`,
  `chapters`), `q`, `type`, `status`, comma-joined `genres`/`exclude_genres`,
  `min_chapters`/`max_chapters` and `created_after`/`created_before`; `X-Total-Count` gives the
  page count (`templates/obsidian/src/imp.rs:39`). Genres come from `/api/v1/genres` in site
  order, deduplicated ignoring case (`templates/obsidian/src/imp.rs:196`).
- **Details:** `/api/v1/manga/{slug}` returns the series and every chapter in one response, so
  there is no partial result. Keys are slugs; Ken Scans keeps `breakingChangeVersion` 2 from
  the move off numeric Iken ids.
- **Pages:** `/api/v1/chapters/{id}` returns absolute signed links.
- **Home:** one page request and one API request, sent together (`templates/obsidian/src/home.rs:196`).
  `Row::Featured` reads slides, `Row::Scroller` reads cards, `Row::Picks` reads a series array
  from the page's flight data and `Row::Latest` is the API's newest list as a chapter list
  (`templates/obsidian/src/lib.rs:38`). `review_home_rows_in_site_order` in each consumer
  pins the owner's order.

> ⚠️ Page links carry a 30-minute `exp=` signature. Pages keep the chapter id in their
> `PageContext`, and `get_image_request` refetches the chapter once when a link has expired,
> caching the fresh links for the remaining pages (`templates/obsidian/src/imp.rs:220`).
> Without that, a chapter left open past the expiry fails mid-read.

> ⚠️ Renascans' style classes carry a build hash, so its rows match on the end of the class
> name (`[class$=_t]`, `a[class*=_slide]`). Its covers sit inside `<noscript>`; a parser that
> runs scripts reads that as text, so the fallback reads `text()` before `html()`
> (`templates/obsidian/src/home.rs:30`).

> ⚠️ Ken's Top Rated headings hold a screen-reader "Rank N:" prefix, so Ken's tiles take the
> title from the cover's alt text (an empty title selector).

> ⚠️ Editor's Choice picks name their genres by reference to another flight record, so the
> template copies tags, rating and status from the featured slide of the same series
> (`templates/obsidian/src/home.rs:121`).

> ⚠️ The test runner escapes a script's text (`&amp;`) where the app reads it as data; the
> template test normalises the pick cover rather than the parser.

Unverified: whether the Novel type returns anything, and every live request; the review tests
run on captured pages and a device check is still needed. The upstream submission is the
`fix-ken` branch, which `scripts/check-upstream-scope.py` maps to this template.
