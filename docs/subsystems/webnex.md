---
title: WebNex (en.webnex)
type: subsystem
created: 2026-11-20
updated: 2026-12-26
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/reader.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/rsc.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/2e52acec2d185e608a3f3f390f5566d91fd7e715/sources/en.webnex/res/filters.json
  - ext: https://webnex.cc/browse
  - ext: https://github.com/keiyoushi/extensions-source/tree/main/src/en/webnex
verified_at: 1d84622
---

WebNex (`webnex.cc`) is a Next.js app without a general catalogue JSON API: every page is server-rendered HTML
with React streaming chunks (`div[id^='S:']` filling `template[id^='P:']`), which
`helpers::expand` splices back before parsing. Everything below was probed live on
2026-11-20 with plain requests and Chromium.

> ⚠️ The site spells itself "Webnex" (page titles, the logo's label), so `source.json`'s name and
> the struct follow it (v15); the id stays `en.webnex`.

> ⚠️ `Element::html()` is `None` for an empty element, and the site streams empty `S:` chunks,
> so `rsc::expand` treats a missing html as empty rather than failing
> (`sources/en.webnex/src/rsc.rs:22`).

## Home

The source reads the home page's own shelves. The owner's order is Popular This Week,
Readers Favourites, New in 2026, Recently Popular, Latest Updates, Manhwa, Manga,
Manhua, Finished and Just Added (`sources/en.webnex/src/home.rs:21`). Latest Updates
uses five rows per carousel page. The site itself puts Latest Updates before Recently
Popular and New in 2026; the source order is an explicit owner override.
Reader shelves, Busiest groups and Latest comments are not series lists and are skipped.

> ⚠️ Readers Favourites is found by its "Readers…" heading, not by `taste-heading`: a
> personalised page gives "Your taste" that id, while a plain curl request streams Readers'
> favourites under it and "Your taste" is only the loading skeleton
> (`sources/en.webnex/src/home.rs:41`). The owner got Your taste in the app without signing
> in, so the site personalises on something other than an account (unverified what; a reading
> history in curl set no cookie, and the site's scripts write no taste cookie, so likely by
> IP). The site fills one slot with either row, never both: the owner's app showed Your
> taste and no Readers' favourites (v25 screenshot), and no other route or Browse sort lists
> Readers' favourites, so the source can't add the missing one. Each row keeps its own
> Sections switch, as merged MangaDotNet keeps Most Tracked beside its For You row (v22).
> Both are ranked lists of three straight below Popular This Week (owner's order, v26).

> ⚠️ Rows with a site "View all" link (Latest Updates, New in 2026, Recently Popular, Manhwa,
> Manga, Manhua) carry it as their `Listing` id, as VineTheme does, and `ListingProvider` reads
> its `sort`, `kind` and `from` back into browse filters so the catalogue settings still apply
> (`sources/en.webnex/src/lib.rs:159`). An unknown parameter fails the list rather than
> widening it. The site's View all pages do not start with the row's titles (Latest Updates
> and `/browse?sort=updated` differ on the site itself), so the live test compares the listing
> with the site's View all page, not with the row.

> ⚠️ Readers Favourites and Finished are ranked lists of three per page (owner's choice, v16).

> ⚠️ Popular This Week is a plain `Scroller`, as the site shows it: a row of cards. It was a
> `BigScroller` filled with genres from Browse's table view (`/browse?view=list&sort=popular`),
> and kkantan asked on the upstream PR why, since it had no author or description and didn't
> match the site. The home page gives the Popular cards only cover, title and type (checked in
> its HTML and flight data on 2026-11-21), and descriptions exist only on series pages, one
> request per card, so don't bring the hero back without a feed that carries them
> (`sources/en.webnex/src/home.rs:22`, v31).

> ⚠️ Browse's Popular sort is the same weekly chart as home's Popular shelf; the shelf's
> Today and This month tabs are `/?popular=day` and `/?popular=month`, and `/browse` ignores
> a `popular` parameter.

> ⚠️ The home page only takes a rating ceiling, and its cards carry no rating, so they
> can't be filtered by rating locally the way Toonkotsu filters its rows. When the chosen
> ratings skip one (Safe, Suggestive and Pornographic), Discover keeps the rows whose View
> all pages Browse can rebuild with every chosen rating, one parallel request each, as
> MangaDex sends its ratings with every row's request: Popular This Week, New in the
> current year, Latest Updates, Manhwa, Manga and Manhua
> (`sources/en.webnex/src/home.rs:161`). Browse cards name no chapter to open, so Latest
> Updates is a plain row there. A row's `kind` filter replaces the Types setting for that
> request, so the Manhwa, Manga and Manhua rows are dropped for hidden types first, as the
> site's hide-types cookie drops them from the home page (v27). Readers Favourites, Your Taste, Recently Popular, Finished
> and Just Added have no Browse version and are left out (owner's choice, v23, replacing a
> single Filtered Catalogue row).

> ⚠️ Sections is a static multi-select like Atsumaru/Toonkotsu. An unset value enables
> every section; a cleared value returns before making a request. Disabling a
> shelf skips its parsing, but enabled shelves share one home request. Latest Updates
> carries no group metadata, so hidden/preferred groups apply to the full chapter list,
> not home previews. Never add per-card detail requests to compensate.

## Browse parameters

> ⚠️ `tag=` and `genre=` match the same series (and `xtag=` and `xgenre=`), so genres,
> formats, themes and tag taps all send `tag`/`xtag` (`sources/en.webnex/src/helpers.rs:218`).
> "User Created" matches nothing and is not offered.

> ⚠️ The site reads only the first `chapters` value and ignores one that is not a number,
> so the source sends one: a typed Minimum Chapters, else the Chapters preset. Typed values
> must be integers from 1 through 10,000, matching the site input; invalid values return
> an error instead of broadening the search. The year
> presets are client-side: This year is `from=<year>`, Last 5 years `from=<year - 4>`,
> 2010s `from=2010&to=2019`, 2000s `from=2000&to=2009`, Before 2000 `to=1999`; a typed
> Release Year end overrides the preset's.

> ⚠️ The app omits a select's default. Chapters and Released have no visible Any option,
> so their explicit default is the empty string, which is not one of their real preset IDs.
> Removing it silently makes Readable Now and This Year unsendable. Both use tag style;
> Chapters follows Minimum Chapters. Reset Filters clears the presets.

> ⚠️ The genre panel's list (with counts and ~10,000 tags) comes from a Next.js server
> action, a POST to `/browse` with a build-specific `next-action` id, so it is not fetched;
> the static genres, formats and themes in `filters.json` matched the panel exactly.

## Details

> ⚠️ Each author or artist link is one credit as the site defines it: its `href` searches that
> whole string. Some hold separators, but `/` joins one person's native and romanized names
> (`오솟 / Osot` on A Painter Who Draws Dungeons) and commas mix with them
> (`겨울잎 / Jeokbal, purik`), so splitting would duplicate people. Credits stay whole and are
> only deduplicated (checked on 166 links across 25 popular series, 2026-11-21).

> ⚠️ The site types many long strips "Manga": of five popular Manga titles three had pages
> 800 wide and 3,000 to 4,000 tall (2026-11-21), Korean ones and Japanese ones alike. Each of
> those carries a "Long Strip"/"Longstrip" (or "Webtoon") tag, and the paged one carried none,
> so `details` opens a title as a webtoon when its tags say so or its original language is
> Korean or Chinese, and otherwise keeps the type's viewer (v17). Merged MKissa uses the same
> tags but its country only when a title has no type; here the origin overrides "Manga",
> because an untagged Korean "Manga" title measured 800 by 14,941. An untagged Japanese strip
> (800 by 5,000) still opens right to left: nothing on its page tells it from the paged ones.

> ⚠️ The reader's fallback uses `add_user_script`, so `minAppVersion` is 0.8.4 again (v33). Without
> it the newest imports are `child_nodes`, `kind` and `get_url`, which need 0.8.3 (v17 to v32).

## Chapters

> ⚠️ Chapter `datetime` attributes are UTC (`2026-09-19T23:40:35.000Z`), parsed with
> `parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")` as
> kkantan asked on #916 and merged `ja.rawdevart` and `ja.soraraw` do. The test runner drops
> quoted literals and returns `None` for that format, so chapter dates are checked in the app,
> not asserted (v29; the earlier reshaped form existed only for the runner)
> (`sources/en.webnex/src/models.rs:220`).

> ⚠️ The site lists every upload of a chapter number in that number's single row (the main
> link plus its sources menu), and a group appears at most once in a row: across 144 series
> (popular and updated, up to 8 chapter pages each, 13,438 rows, 2026-11-22) no number
> repeated across rows and no group repeated inside one. `uploads` still keeps one upload per
> group per row (`sources/en.webnex/src/models.rs:285`), so a group's re-upload can't reach
> One per Chapter as two entries. `select_chapters` keeps the winning group's other rows with
> the same number only for parts, which that sample never showed (kkantan's question on the
> upstream PR).

## Reader

> ⚠️ `/read/<key>/pages` answers 403 "Open this chapter on webnex.cc to read." without the
> `wnx_reader_v3` cookie, and an unknown chapter 404 with an empty list. Until December 2026 the
> cookie stood in the page as a plain string; now the site scrambles the script that writes it
> differently for every request (names, constants and the order of its steps), so
> `helpers::script_cookie` runs it in a `JsContext` instead of searching it
> (`sources/en.webnex/src/helpers.rs`). That context has no `document`, so `DOCUMENT_JS` supplies
> what the script reads: `createElement`, `innerHTML` to `textContent`, `href` to `pathname`, and
> the `cookie` setter. All 48 scripts sampled on 2026-12-26 used only those.

> ⚠️ The script comes from `/read/<key>/open`, the route the site's own reader calls after a 403.
> It needs the chapter page as `Referer` (403 without) and is about 2 KB against the page's 59 KB.
> Reading it as text also matters for tests: the runner HTML-escapes `Element::html()` of a script
> and has no `data()`, so a script holding `<u>` or `&#x77;` cannot run there.

> ⚠️ The list is `{"v":3,"s":salt,"d":base64}`, XORed with a mulberry32 stream seeded by the FNV-1a
> hash of `<salt>|/read/<key>` (`sources/en.webnex/src/models.rs`, `decode_pages`), as the site's
> bundle does. The site asks for it with `?f=3`. `pagesUrl` was `/read/<key>/pages` on 25 chapters
> of 25 series, and the site's preloader builds it from the chapter link the same way.

> ⚠️ When the cookie script can't be run, the list can't be read or the site answers 403,
> `captured_pages` (`sources/en.webnex/src/reader.rs`) opens the real chapter in a web view and
> copies the list as the site's own reader decodes it through `JSON.parse`, as merged MKissa does.
> It shares neither the cookie nor the decoding with the plain way, so one site change can't break
> both. A 404 or a connection error skips it. It is a user script on a real load rather than a
> script put into fetched HTML, because the series gate below reloads the page, which would drop the
> latter. The page reveals its reader with `requestAnimationFrame`, which never fires in a web view
> that is never on screen, so v33 waited out its deadline on every chapter in the app; v34 runs
> frames from a timer. Hidden WebKitGTK reproduced it: v33 loaded 0 of 2 chapters and v34 12 of 12, in
> 1 to 2 s. In Chromium it matched the plain way's list on 9 of 9 chapters, 3 of them after a forced
> reload, in 0.5 to 1.2 s (2026-12-26). The test runner stubs web views, so try a
> change with `scripts/check-webview.py` and then in the app; the owner confirmed v34's web view there.

> ⚠️ The "Opening series" interstitial set a `wnx_` cookie from its own script and reloaded;
> `helpers::parse_response` still retries with it, now by running that script. It could not be
> reproduced on 2026-11-20 or 2026-12-26.

## Review evidence (20 November 2026)

Browser inspection confirmed 16 cards per main shelf, 15 Latest Updates cards and eight
entries in each side tab. The combined `/browse?from=2010&to=2019&chapters=50` request
showed 3,746 matches; clearing returned to `/browse`. Firecrawl independently read the
browse control labels. Genres, Formats and Themes support inclusion and exclusion. The owner removed the
typed Tags advanced-search control; arbitrary tags remain tappable on series details.
Reader shelves, groups, comments and grid/table presentation have no corresponding
series-reading control to port. Popular also offers Today and This Month on the site;
the source deliberately retains the owner's Popular This Week selection.

The read-only instruction audit checked every source/resource file against AGENTS,
both workflow skills and every shared reference, including standards row by row.
The feature-usage survey covered all 180 merged sources at `ed872ff0`. Concrete
comparisons and the reason for retaining site-specific code:

| WebNex area | Merged comparison / decision |
|---|---|
| `Source`, partial updates, keys and deep links | MangaBall, Flame Comics, Atsumaru: traits in lib, compact cards, keys sufficient for reading; send partial details only before extra chapter-page requests. |
| `Catalogue`, `Groups`, section settings | XCOMIC, Atsumaru, Toonkotsu: settings reads in settings.rs; preserve cleared lists, search overrides preferences, section defaults include all choices. |
| `search_params`, `browse`, `card` | MangaBall, MangaK, EternalMangas: QueryParameters and compact cards. Current site controls win over Keiyoushi's older coverage sort and User Created tag. |
| `layout` | MangaBall, Kagane, Atsumaru: real home chapters, compact links, five-row page size. No description/genre fan-out. |
| `chunks`, `expand`, `chapter_list` | Paperback's streamed placeholders are HTML fragments. Reassemble them in place; a generic Next.js JSON extractor cannot replace these. |
| `rsc.rs` (`chunks`, `expand`, `chapter_list`, `extract`) | VineTheme is the closest merged build (Next.js App Router flight data) and keeps this parsing in its own `rsc.rs`; `extract` finds an object by its required keys, as Vine's `rsc::extract` does, rather than by key order. WebNex needs neither Vine's text references nor build-ID requests. |
| `details`, `markdown` | Flame Comics' paired text-node/element traversal, FreeWebNovel: escape prose, retain bold/italic, breaks, links and paragraph boundaries; omit empty descriptions. |
| `uploads`, `priority`, `select_chapters` | MangaBall/Atsumaru and the reference clients: remove hidden groups first, keep winning-group parts, deterministic key tie-breaker and official display marker without changing raw group matching. |
| `date`, `parse_relative_date` | VineTheme, EternalMangas: UTC parsing through the host; site-specific compact suffixes include `mo`. Chrono only supplies the current year for presets. |
| `get_html`, `parse_response`, `script_cookie`, reader | Keiyoushi/Paperback agree on chapter navigation plus script cookie and pages endpoint. Keep plain requests, explicit image Referer and complete-page validation. A failed gate retry preserves its HTTP status. |

`review_` regressions cover requested order, headings, real chapter keys/dates, streamed
fragments, page size, preset ordering/defaults, section defaults/clearing, catalogue
clearing/overrides, tags/exclusions, official credits, complete page lists, prose markup
and reversed-input deduplication ties. Live tests also exercise every sort and enabled
genre/format/theme exclusion through the source decoder. App filter layout and image
rendering still require device verification.


The complete attachment/source coverage recheck is recorded in [[webnex-audit]].

## Merge and archive (23 November 2026)

PR #926 merged into canonical upstream at `9171c4a` on 2026-11-23 with no reviewer commits
pushed to the branch. On approval, kkantan noted on `sources/en.webnex/src/home.rs:82` that
`Listing { id, name: title.clone().unwrap_or_default(), .. }` should normally avoid
`.unwrap_or_default()` on strings in Aidoku data models; that rule is now recorded in section 3
and enforced by `scripts/check-sources.py`. The complete crate and tests now live on
`merged-sources` (archived from `main` at `2e52ace`).

## Reader update (26 December 2026)

The site's new reader cookie and encoded page list broke every chapter with "Webnex did not open
the chapter". The crate is back on `main` from upstream's copy at `9171c4a` plus the archived
tests (v32) until the fix is merged upstream. v33 adds the web view fallback and
v34 makes it work off screen, which the owner confirmed in the app. `fix/en.webnex` carries v34 as
one commit on upstream (version 2, app 0.8.4).
