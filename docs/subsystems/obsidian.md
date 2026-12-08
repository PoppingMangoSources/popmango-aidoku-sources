---
title: Obsidian template (Ken Scans and Renascans)
type: subsystem
created: 2026-12-04
updated: 2026-12-07
sources:
  - code: templates/obsidian/src/lib.rs
  - code: templates/obsidian/src/imp.rs
  - code: templates/obsidian/src/home.rs
  - code: templates/obsidian/src/models.rs
  - code: templates/obsidian/src/helpers.rs
  - code: templates/obsidian/src/rsc.rs
  - code: templates/obsidian/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.kenscans
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.renascans
  - ext: https://kencomics.com
  - ext: https://renascans.net
  - ext: https://github.com/keiyoushi/extensions-source/tree/main/lib-multisrc/renascans
verified_at: dd006b4
---

Ken Scans (`kencomics.com`) and Renascans (`renascans.net`) left the Iken API for one
same-origin `/api/v1` JSON backend with a Next.js front end. The `obsidian` template holds it;
each consumer is a `Params` block with its base URL and its home rows in site order
(`templates/obsidian/src/lib.rs:38`). It replaced the Iken v2 port, which lived in
`templates/iken/src/v2.rs` until 2026-12-04; [[iken-template]] covers the original API only.
Endpoints and home markup come from pages captured in the owner's browser on 2026-12-03,
because both sites answer this server with Cloudflare 403.
Renascans is rated 1 (`sources/en.renascans/res/source.json:7`) on the owner's call, as its
catalogue carries mature series and the site offers no adult toggle.

- **Browse:** `/api/v1/manga` with `limit`, `offset`, `sort` (`newest`, `rating`, `title`,
  `chapters`), `q`, `type`, `status`, comma-joined `genres`/`exclude_genres`,
  `min_chapters`/`max_chapters` and `created_after`/`created_before`; `X-Total-Count` gives the
  page count (`templates/obsidian/src/imp.rs:38`). Genres come from `/api/v1/genres` in site
  order, deduplicated ignoring case (`templates/obsidian/src/imp.rs:195`).
- **Details:** `/api/v1/manga/{slug}` returns the series and every chapter in one response, so
  there is no partial result. Keys are slugs; Ken Scans keeps `breakingChangeVersion` 2 from
  the move off numeric Iken ids.
- **Pages:** `/api/v1/chapters/{id}` returns signed `content/...` paths. Resolve them under
  the site's `/uploads/` directory and keep the query string intact. Root-relative and
  absolute links also work; a blank link fails the chapter rather than leaving a hole (`templates/obsidian/src/imp.rs:30`).
- **Home:** one page request and one API request, sent together (`templates/obsidian/src/home.rs:263`).
  Each `Row` is named after the markup that draws it, and the template owns its selectors, so a
  consumer lists rows and headings only, as upstream Toonz consumers do
  (`templates/obsidian/src/lib.rs:28`). Renascans uses `Carousel`, `Trending` and
  `MostPopular`; Ken Scans uses `HeroSlides` and `Tiles` by section id; both use `Latest` (the
  API's newest list as a chapter list) and Ken adds `Picks` from the page's flight data. The
  engine's own style settings (`slider_theme`, `sec_popular`) do not predict the markup: Ken
  reports `classic` popular rows and serves `#s-trend article.tile`.
  `review_home_rows_in_site_order` in each consumer pins the owner's order.
- **Slides:** a slide's status badge sets the series status and stays out of its tags
  (`templates/obsidian/src/home.rs:110`).

> ⚠️ Do not put the status badge back in the slide's tags to fill the big scroller's missing
> status slot. kkantan asked on #948 why it was a tag instead of the manga status.

  Renascans cuts slide descriptions at 400 characters mid-word; one of that length ends at its
  last whole word with "…" (`templates/obsidian/src/home.rs:43`). Details replace it with the
  full text.
- **Descriptions:** HTML with `<p>` and `<br>` only. As merged `en.mkissa` does, `<br>` becomes a
  Markdown hard break and `</p>` a paragraph (`templates/obsidian/src/helpers.rs:109`).
- **Credits:** captured credits separate people with `,` (`Juicy Rinsy , Subing`) and `/`
  (`CHT / Yir`), never `&` (`templates/obsidian/src/helpers.rs:153`).

> ⚠️ Page links carry a 30-minute `exp=` signature. Pages keep the chapter id in their
> `PageContext`, and `get_image_request` refetches the chapter once when a link has expired,
> caching the fresh links for the remaining pages (`templates/obsidian/src/imp.rs:219`).
> Without that, a chapter left open past the expiry fails mid-read. Normalize both the
> initial and renewed URLs before matching them, including relative URLs cached by v7.

> ⚠️ `browse_query` pushes `q` only inside `if query.is_some()`: `QueryParameters::push` with
> `None` writes a bare `q`, which the API reads as a search for nothing. The home's latest
> request goes through the same builder so it cannot drift from the listing
> (`templates/obsidian/src/imp.rs:38`).

> ⚠️ Dates are UTC with a varying number of fraction digits (`2026-10-13T02:00:15.62998Z`,
> `2026-09-01T00:00:00Z`), so `timestamp` tries a fraction pattern, then one without
> (`templates/obsidian/src/models.rs:86`), as merged OniSaga does. kkantan asked for the built-in
> parser over chrono on #948. It is `parse_date_with_options` with `en_US_POSIX` and UTC:
> `parse_date` passes no locale, so the app's formatter would use the device's calendar.
> The test runner drops quoted literals and returns `None` for these patterns, so the template
> tests do not assert dates; check them in the app.

> ⚠️ An unset `released_at` comes as `0001-01-01T00:00:00Z`, not null, so a chapter falls back
> to `created_at` when the release date is not after 1970 (`templates/obsidian/src/models.rs:168`).

> ⚠️ Renascans v6 returned HTTP 403 in the app despite its fetch headers. Controlled
> browser calls on 2026-12-04 returned 403 with a root referrer and 200 with a full series
> referrer, including with cookies omitted. API requests now use `/series` as their referrer,
> matching the reference client's browse context. The portable Obsidian contract rejects
> the root referrer across browse, home, genres, details and key-only reading. Image requests
> also use `/series`: uncached browser checks returned 403 with the root referrer and 200
> with `/series` or the chapter path, with cookies omitted. On-device behavior still needs confirmation.

> ⚠️ Renascans' style classes carry a build hash, so its rows match on the end of the class
> name (`[class$=_t]`, `a[class*=_slide]`). Its covers sit inside `<noscript>`; a parser that
> runs scripts reads that as text, so the fallback reads `text()` before `html()`
> (`templates/obsidian/src/home.rs:63`).

> ⚠️ Ken's Top Rated headings hold a screen-reader "Rank N:" prefix, so `Tiles` take the
> title from the cover's alt text (`templates/obsidian/src/home.rs:220`).

> ⚠️ Editor's Choice picks name their genres by reference to another flight record, so the
> template copies tags, rating and status from the featured slide of the same series
> (`templates/obsidian/src/home.rs:221`).

> ⚠️ The test runner escapes a script's text (`&amp;`) where the app reads it as data; the
> template test normalises the pick cover rather than the parser.

Both sites list a Novel type, which the filter keeps, but the owner found it returns no
novels (2026-12-04), so the template has no novel reading; add it once a site serves one.
Compared with keiyoushi's client for the same engine: it also offers an availability (sale
price) filter, which this fork's rules leave out, and a `popular` sort where the site's own
browse page sends `rating`, which the template follows.

Browser evidence confirms the public listing, details and free chapter APIs. Native live
runner requests from this server remain blocked by Cloudflare, and device verification is
still pending. [[obsidian-kkantan-rows]] holds the verdict for each kkantan row. The upstream
submission is the `fix-ken` branch, which `scripts/check-upstream-scope.py` maps to this
template.
