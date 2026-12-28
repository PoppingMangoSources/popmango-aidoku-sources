---
title: Madara template
type: subsystem
created: 2026-11-28
updated: 2026-12-19
sources:
  - code: templates/madara/src/lib.rs
  - code: templates/madara/src/crypto.rs
  - code: templates/madara/Cargo.toml
  - code: templates/madara/src/imp.rs
  - code: templates/madara/src/home.rs
  - code: templates/madara/src/helpers.rs
  - code: templates/madara/src/markdown.rs
  - code: templates/madara/src/settings.rs
  - code: templates/madara/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.zinmanga/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.zazamanga/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.bunmanga/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.cocomic/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.cocomic/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.gourmetscans/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.gourmetscans/src/home.rs
  - ext: https://github.com/Aidoku-Community/sources/tree/c2fc2c0ed90e441354d6d9baca4a8d34e069a29c
  - ext: https://github.com/keiyoushi/extensions-source/tree/main/lib-multisrc/madara
verified_at: 1dae650
---

The Madara template covers WordPress sites on the Madara theme. Its consumers were Bun Manga,
Cocomic (its own redesigned home and reader), Gourmet Scans, KS Group Scans, MangaFree,
MangaManiacs, MangaOwl.io, Manhua Next, Mangasushi, S2Read, Tritinia Scans, and Zin Manga and
ZazaManga (a non-WordPress clone of the theme); they merged in #940 and live on
`merged-sources`, as do MadaraDex and Marmota Comics (#981, last copy on main `1dae650`). The
only consumer left on main is ManhuaRMTL ([[archives]]). Each consumer's `src/test.rs` runs one live round
trip: home, two browse pages, every sort, title search, genres, details, chapters, pages and
deep links.

> ⚠️ The home is read in the page's own order: each `.widget-manga-popular-slider`, the
> `.page-listing-item` latest column (a chapter list linked to the `latest` listing), then each
> `.widget-manga-recent` chart. Slider and chart cards carry only a cover and title, so they are
> plain `Scroller`s, never a `BigScroller` (it exists to show a description and tags); a source
> whose charts are the site's ranking sets `ranked_charts` for a ranked `MangaList` of three
> (S2read, ManhuaNext, Bun Manga). Headings come from the page; Zin Manga upper-cases its own and
> drops the formats its popular heading lists (`home.rs`, `sources/en.zinmanga/src/lib.rs`).

> ⚠️ Adult content: Madara's `adult` search value (`0` none, `1` only) works only where series are
> flagged. Gourmet, Mangasushi and KSGroupScans hide a known adult title with `adult=0`, so they
> have an `adultContent` setting (default `0`) that search applies unless its own Adult filter,
> whose default is "Default", picks a value ("all" sends nothing); home cards follow it through
> their `.manga-title-badges.adult` badge (`helpers::with_adult_setting`, `helpers::adult_shown`).
> Zin Manga and ZazaManga still return adult titles with `adult=0`, and MangaOwl flags none of its
> adult titles, so those three are rated 18+ instead (2026-11-28).

> ⚠️ Novels are labelled `(Novel)` from the card's own "Novel (…)" badge, with no setting: the
> owner removed Label Novels because the site already marks them.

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

> ⚠️ Bun Manga's chapter list marks no lock: its MH Chapter Lock plugin script
> (`script#mhcl-frontend-js-extra`) asks `admin-ajax.php` for `mhcl_frontend_status`, which names
> the locked chapter ids, the ones this reader has unlocked, and each id's url or slug. The
> template makes that one request only on pages that load the plugin and marks the matching
> chapters locked (`helpers::plugin_locked_slugs`), so Bun Manga has Show Locked Chapters
> (2026-12-04).

> ⚠️ Match lock entries the way the plugin's own script does: last path segment, lowercased,
> without query, fragment or trailing slash (`helpers::chapter_slug`), on both the `url_map`
> value and the chapter key, and skip ids in `unlocked`. Comparing raw strings misses entries
> the plugin stores as full urls.

> ⚠️ Every template page request goes through `Impl::send_request`. Gourmet Scans redirects
> every page to its Ko-fi for a few days at a time; its override fails with a message naming
> that, where the pages would otherwise parse as empty (`sources/en.gourmetscans/src/lib.rs`).

> ⚠️ Cocomic redirects any `author=` search to its home, so it has no Author filter. Its Artist
> chip can hold several names ("Puddy, 퍼디"), split into one artist each because the site's
> artist search takes one name (`sources/en.cocomic/src/lib.rs`).

> ⚠️ Reader pages load `?style=list`, since a paged reader (Tritinia) shows one image otherwise.
> Text chapters (`.chapter-type-text`) become a Markdown text page through the converter merged
> with MangaThemesia, which needs app 0.8.3 for every consumer.

> ⚠️ `srcset` is chosen by its width descriptor; the old string comparison picked Gourmet's
> 9×12 thumbnail. A search card without a cover is kept (MangaOwl's rating sort). An absolute
> `data-src`/`data-lazy-src` comes first, then `data-backup`: a relative lazy path (Zin Manga's
> `thumb/x.webp`) points at a CDN, so it is skipped rather than resolved against the site.
> ZazaManga repeats `src` with a placeholder; reader lazy URLs can also be padded with tabs and
> newlines, so the check trims first (`helpers.rs`, `img_attr`).

> ⚠️ Descriptions keep only the synopsis `<p>`s when there are any, converted to Markdown with
> their italics and bold (`helpers::description`, `markdown::text`): Gourmet puts "Synopsis" and
> "PV" headings and a YouTube embed in the same block. The old `text_with_newlines()` lost the
> emphasis and returned `None` in the test runner; this path is tested
> (`review_details_description_and_viewer`).

> ⚠️ Viewer: a webtoon, long strip, manhwa or manhua genre picks the webtoon reader before the
> Type, which S2read and others often leave at "Manga"; `viewer_override` (named after
> MangaThemesia's) forces one reader for a site whose types are wrong (Bun Manga).

> ⚠️ Zin Manga's and ZazaManga's reader images carry `referrerpolicy="origin"`, so their pages
> are requested with only the site as referer, as a browser does. Their image host answered every
> referer from the sandbox, so whether this is what fixes pages that stayed blank in the app is
> unconfirmed (2026-11-29). The two sites' shared Params live in `child_theme.rs`, after
> MangaThemesia's module of the same name.

> ⚠️ Zin Manga and ZazaManga: their `/manga` archive repeats series across pages (Zin's latest
> order shifts by one series a page, 11 of 12 shared; 2026-12-05), so both sources set
> `browse_path` back to `""` and browse through the search. ZazaManga's query-less search by
> relevance repeats 16 of 36 series too, so its source sends `orderby=latest` when no other sort is
> chosen; Zin's relevance order pages cleanly. Every explicit sort pages cleanly on both. ZazaManga's
> home is restyled and built in the source. Zin Manga loads chapters from
> `/api/comics/<slug>/chapters`, sending the details as a partial result first.

> ⚠️ Zin's chapter API caps `per_page` at 100 and reports `last_page`, so the source walks every
> page until `last_page` or an empty page (`sources/en.zinmanga/src/lib.rs`), as merged Okutoon
> does. One page cut series past chapter 100 short (#940); `long_series_loads_every_chapter_page`
> pins a 125-chapter series.

> ⚠️ The home's latest column links a `latest` listing, so a consumer that registers `Home`
> must register `ListingProvider` too, or the "see all" link answers unimplemented (#940).
> `check-sources.py` fails a Madara consumer that misses it.

> ⚠️ Keys keep each site's own form as its links print it, slash or not. Forcing a trailing slash
> (an automated rewrite, reverted 2026-11-30) would rewrite saved keys on every consumer already
> upstream without a `breakingChangeVersion`. Details updates keep the incoming manga key. The
> chapter API was captured on 2026-11-29 with `chapter_num`, `chapter_name`,
> `chapter_slug` and UTC `updated_at` values such as `2026-11-29T01:45:54.000000Z`.

Not built: LinkManga (its WordPress answers "Error establishing a database connection"),
MangaGG (Cloudflare refuses this sandbox), Sleepy Translations (left out by the owner).
MadaraDex was built later with a web view reader (below). KenScans runs on the Iken
template, not Madara.

## MadaraDex and Marmota Comics (#981)

Both merged on 2026-12-18; their crates and tests are on `merged-sources` (snapshot `1dae650`).
MadaraDex is a custom theme on Madara: an age gate, paged AJAX chapter lists and an image CDN that
authorizes only inside its own reader page, so pages are drawn in a web view
(`templates/madara/src/web.rs`, shared with ManhuaRMTL). Marmota Comics is a plain Spanish
consumer with an adult filter.

> ⚠️ `chapter_page_parameter` walks `/ajax/chapters?<param>=N` until no link names page N+1, and
> fails with "No new chapters on page N" when a linked page adds nothing, so a site that repeats
> page one cannot loop forever or pass off a short list as complete (`templates/madara/src/imp.rs:101`).

> ⚠️ The reader web view is offscreen with a zero frame. `VIEWPORT` (`templates/madara/src/web.rs:184`)
> fakes a 390px viewport, an always-visible `IntersectionObserver` and a timer-backed
> `requestAnimationFrame`; without them MadaraDex never authorized a page in the app while
> Chromium passed. Render with `eval` and poll a string state, never `eval_async`. Look ahead at
> most four pages and retry a failed one rather than dropping it.

> ⚠️ Type, status and adult content stay in the header (`hideFromHeader` off); only text inputs,
> ranges, the genre match mode and minor selects are hidden. kkantan asked "why are most filters
> hidden from the header?" on #981, and `check-sources.py` notes a hidden main filter. Numeric
> min/max inputs are one `range` filter, not two text fields.

> ⚠️ Home and full chapter lists share lock detection, and `showLocked` sets `refreshes:
> ["content"]` so home latest rows update when toggled; home selects the newest real permitted
> chapter. Home cards and latest rows strip `params.base_url` with `strip_prefix(..)?` so an
> off-site link is skipped instead of keyed by its full URL (`[[source-checks]]` notes
> `strip_prefix_or_self`), and Zin Manga strips a trailing `/` before sending `<slug>` to
> `/api/comics/<slug>/chapters`. COCOMIC keeps plain chapter keys when access changes, and the
> reader still accepts stored `#lock` fragments. Access errors come from the fetched page, not a
> stored lock flag.

> ⚠️ A selected image with no URL fails the whole reader instead of disappearing. Both image
> elements and enclosing page containers are supported. Reader suffixes join existing queries
> with `&` and remove fragments. Hex decoding and encrypted payload slices are checked. The
> upstream optional-IV and generic/repeated-hash branches, plus direct `chrono` and `digest`
> dependencies, are preserved at the owner's request. Bounds checks do not remove those paths.

The owner chose no tag search for Madara consumers (`0b2780e0`), so `supportsTagSearch` stays off
and ordinary searches make no extra genre-list request. Genres are a static `genre[]` filter in
`res/filters.json`, captured with the template's `update_genres.py`, as kkantan asked on #940;
only Gourmet keeps `DynamicFilters`. COCOMIC's redesigned home and reader remain local.

> ⚠️ COCOMIC's first checkbox group files about 200 "Ch.N : ..." chapter labels as genres, so its
> static list drops labels starting `Ch.` plus a number and keeps the remaining 179 genres.

> ⚠️ Gourmet's site redirects every page to its Ko-fi for days at a time, so its genre page could
> not be captured (2026-12-04); it keeps `DynamicFilters` until the site is back.

> ⚠️ Credits split on commas (`helpers::credits`): some sites keep every name in one term
> ("Pome Plums, Hwa Yeon Jae, Monopoly"). Names are trimmed and deduplicated in site order.

Audit evidence (2026-11-29): all 24 submission consumers passed formatting, warning-failing
Clippy, package and SDK verification. The 13 template tests and four portable public-API
contracts passed, as did the COCOMIC and Zin regressions. Twelve new-source live round trips
passed; MangaManiacs failed with HTTP 403. The nine advisory source-check notes in existing
upstream consumers (eight sort positions and GrabberZone's language metadata) were retained.
These checks do not establish device image loading, cookie behavior or rendered novel layout.

Follow-up manual audit (2026-11-29): read all 638 original lines of `standards.md`, plus the
complete `upstream-usage.py`, `check-sources.py` and `AGENTS.md`, against the template, thirteen
new consumers and existing consumer overrides. Merged comparisons use upstream `c2fc2c0e`;
MangaThemesia's child theme also normalizes URL suffixes in its key parser. The submission
retains fourteen commits on that canonical base.

The audit corrected entry-point key disagreement, mapped the clones' `Drop` status to
Cancelled, rejected blank dynamic genre names/IDs, and trimmed COCOMIC's raw title fallback
before validating it. The source checker does not establish these semantic contracts; the
fork tests cover both slash formats, catalogue/deep-link agreement and malformed metadata.
The two captured details pages per clone each had a single story paragraph; no description
truncation was reproduced. Catharsis returned HTTP 522 during the follow-up probe.

Follow-up verification: all fourteen template tests, both COCOMIC regressions and all five
Madara portable contracts passed. The repository's 211 tooling tests passed. All thirteen
fork packages and all twenty-four submission packages passed warning-failing Clippy,
packaging and SDK verification; their packaged manifests match their source JSON. Device
rendering and cookie behavior remain unverified, and this recheck does not re-prove every
live filter. The nine inherited upstream source-check advisories remain unchanged.

Merged-code comparison (completed 2026-11-30): the initial candidate `fix-madara` at
`f7b28c7f` was compared with canonical Aidoku-Community `c2fc2c0e`. Read all 1,843 runtime lines
of its nine template Rust files, all thirteen new consumers' runtime Rust/Cargo/config/resource
JSON, and all eleven existing consumer overrides. Searched merged source Rust with
`upstream-usage.py`, surveyed the declarations of all twenty-three template families, and
read the matching implementations below. This describes candidate coverage, not a claim to
have manually read every line of the entire upstream repository.

| Candidate area | Merged comparison | Decision |
|---|---|---|
| Madara Params and trait forwarding | `templates/madara/src/lib.rs:25`, `templates/mangathemesia/src/imp.rs:20`, `templates/keyoapp/src/imp.rs:18` | Keep Params and Aidoku forwarding in lib, internal Impl in imp. |
| Derived theme defaults | `templates/mangathemesia/src/child_theme.rs:17` and its consumers | Keep cloned-theme Params shared and site-specific methods local. |
| Details, credits, genres and viewer | `templates/mangathemesia/src/imp.rs:102`, `templates/keyoapp/src/helpers.rs:82`, `sources/en.rinkocomics/src/lib.rs:61` | Shared parsing plus small overrides fits merged templates. |
| Home layout and chapter rows | `templates/mangathemesia/src/child_theme.rs:56`, `sources/en.rinkocomics/src/home.rs:72` | Preserve compact cards, real chapters and page order. |
| Checked requests and canonical keys | `sources/en.rinkocomics/src/helpers.rs:27`, `sources/en.rinkocomics/src/helpers.rs:50`, `templates/vinetheme/src/helpers.rs:47` | Keep shared checked requests and key normalization. |
| Reader and image context | Existing Madara reader, `sources/en.rinkocomics/src/lib.rs:107` | Keep key-only reading; missing required pages remain errors. |
| Markdown emphasis walker | `templates/mangathemesia/src/helpers.rs:17`, `templates/iken/src/markdown.rs:24` | Keep merged behavior; shorter alternatives lose required formatting. |
| Crypto and protected-chapter models | `templates/madara/src/crypto.rs:21`, `templates/madara/src/models.rs:5` | Preserve upstream branches/dependencies as requested; retain safe bounds. |
| Dates and settings | Existing Madara helpers, `sources/en.rinkocomics/src/helpers.rs:132`, `sources/en.rinkocomics/src/settings.rs:4` | Keep required multilingual dates and settings-module reads. |
| Nine thin new consumers | `sources/en.kenscans/src/lib.rs`, `sources/en.elftoon/src/lib.rs` | Params-only sources remain thin. |
| Zin API/model and Zaza home | `templates/toonz/src/helpers.rs:336`, `templates/mangathemesia/src/child_theme.rs:56` | Keep backend/markup differences local and reuse shared cards/details. |
| COCOMIC genre override | `templates/toonz/src/helpers.rs:331`, `templates/vinetheme/src/imp.rs:77` | Validate raw IDs in this override too; pure parsing belongs in its existing helpers module. |
| Gourmet home assembly | `sources/en.rinkocomics/src/home.rs:186`, `templates/iken/src/home.rs:47` | Attempt independent sections and retain useful errors; substantial pure assembly belongs in home.rs. |

The nine thin consumers are Bun Manga, KS Group Scans, MangaFree, MangaManiacs, MangaOwl.io,
Mangasushi, Manhua Next, S2Read and Tritinia Scans. COCOMIC, Gourmet, Zin and Zaza retain only
behavior required by their own markup or API. Source fixes stay in their original source
commits; shared crypto restoration folds into the first template commit, retaining fourteen.

> ⚠️ Gourmet's homepage error previously returned before its independent Completed request.
> Both are now attempted; usable shelves survive the other request's failure, and an empty
> Completed result cannot erase the homepage error. Completed stays directly after Latest,
> including when a later chart exists. The existing two sequential operations and search
> decoder remain; no new shared-template hook or duplicate decoder was introduced.

> ⚠️ Preserve the original crypto API and branches even though the current reader passes no
> explicit IV. Its optional-IV path, generic EVP derivation and repeated-hash loop were
> restored after the owner's correction, together with `chrono` and `digest`. A match retains
> the original IV condition without warning suppression. Malformed salted input returns None
> rather than panicking. The explicit-IV fixture was generated independently with OpenSSL.

Retained inherited areas: Aqua's existing hero request fan-out and weak error handling
predate this template update; only its required compatibility changes are bundled. The
upstream load-more detector retains its existing single-threaded global. Catharsis's old
style-image parsing needs reachable markup before a rewrite. Moving a defaults read out of
individual home cards would change the public helper API without evidence of a material
bottleneck, so that optional refactor was left out. These are separate from the nine existing
checker advisories; the audit does not certify every inherited source as defect-free.

MangaFree became Eggplants (`eggplants.net`) in December 2026; its series paths are the same, so
`en.mangafree` keeps its id. Before the move, MangaFree returned HTTP 200 for home, `adult=1` and `adult=0`; adult-only had no catalogue
cards, while `adult=0` had ten. No known adult title was established for an exclusion
comparison, so this does not justify changing the catalogue rating. Device rendering,
cookies and unprobed live filter effects remain outside this code audit.

The affected-source review before restoration passed COCOMIC's three deterministic
regressions, Gourmet's section/error/order regression, both live round trips, both packages'
formatting/Clippy/package/SDK checks, and all five shared contracts. The restored template
passed all fifteen tests, including explicit-IV and password-derived decryption. The
offline repository suite passed all 211 tests. Consumer package gates run on the restored
branch as well; device and cookie behavior are not established by these checks.

Restoration verification: all thirteen fork packages and twenty-four submission packages
passed warning-failing Clippy, packaging and SDK verification. Both gates passed all five
portable Madara contracts; all fifteen template tests passed separately. Nine inherited
upstream checker advisories remain, with no new source warnings. The source-only fixes and
this restoration retain the fourteen-commit submission structure.
