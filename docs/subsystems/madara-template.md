---
title: Madara template
type: subsystem
created: 2026-11-28
updated: 2026-11-29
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
verified_at: 52cc405a92c73712cdc96ac847a70823d37e5123
---

The Madara template covers WordPress sites on the Madara theme. Consumers on main: Bun Manga,
Cocomic (its own redesigned home and reader), Gourmet Scans, KS Group Scans, MangaFree,
MangaManiacs, MangaOwl.io, Manhua Next, Mangasushi, S2Read, Tritinia Scans, and Zin Manga and
ZazaManga (a non-WordPress clone of the theme). Each consumer's `src/test.rs` runs one live round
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

> ⚠️ Reader pages load `?style=list`, since a paged reader (Tritinia) shows one image otherwise.
> Text chapters (`.chapter-type-text`) become a Markdown text page through the converter merged
> with MangaThemesia, which needs app 0.8.3 for every consumer.

> ⚠️ `srcset` is chosen by its width descriptor; the old string comparison picked Gourmet's
> 9×12 thumbnail. A search card without a cover is kept (MangaOwl's rating sort). A CDN
> `data-backup` wins over lazy attributes when present; otherwise relative lazy paths resolve
> against the page. Check raw attributes before `abs:` resolution, since an empty one can resolve
> to the document URL. ZazaManga repeats `src` with a placeholder; reader lazy URLs can also be
> padded with tabs and newlines (`helpers.rs`, `img_attr`).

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

> ⚠️ Zin Manga and ZazaManga: a query-less search pages badly (ZazaManga repeats page 1, Zin
> overlaps it), so browsing uses their `/manga` archive (`browse_path`, `?page=N`). ZazaManga's
> home is restyled and built in the source. Zin Manga loads chapters from
> `/api/comics/<slug>/chapters`. Both set `trailing_slash: false`: cards, chapter lists and deep
> links share slashless keys.
> WordPress consumers use trailing slashes through the same `url_key` helper. Query strings and
> fragments do not affect identity. The reader still accepts stored slash variants, and details
> updates preserve the incoming manga key. Tortuga now uses the shared deep-link handler. The
> chapter API was captured on 2026-11-29 with `chapter_num`, `chapter_name`,
> `chapter_slug` and UTC `updated_at` values such as `2026-11-29T01:45:54.000000Z`.

Not built: LinkManga (its WordPress answers "Error establishing a database connection"),
MangaGG (Cloudflare refuses this sandbox), MadaraDex (a custom theme whose image CDN needs
cookies from a web view), Sleepy Translations (left out by the owner). KenScans runs on the Iken
template, not Madara.

> ⚠️ Home and full chapter lists share lock detection; home selects the newest real permitted
> chapter. COCOMIC keeps plain chapter keys when access changes, and the reader still accepts
> stored `#lock` fragments. Access errors come from the fetched page, not a stored lock flag.

> ⚠️ A selected image with no URL fails the whole reader instead of disappearing. Both image
> elements and enclosing page containers are supported. Reader suffixes join existing queries
> with `&` and remove fragments. Hex decoding and encrypted payload slices are checked; the
> unused optional-IV and repeated-hash branches were removed.

Dynamic genre tags resolve through the current filter options once per tapped search. Ordinary
searches need no extra request. COCOMIC overrides genre cleanup rather than copying the shared
details parser, while its redesigned home and reader remain local.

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
