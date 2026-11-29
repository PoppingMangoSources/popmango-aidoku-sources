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
> 9×12 thumbnail. A search card without a cover is kept (MangaOwl's rating sort). A relative
> `data-src` (Zin Manga's `thumb/x.webp`, served from its CDN) is skipped for `data-backup` or
> `src`, and `data-backup` wins over `src` because ZazaManga repeats `src` with a lazy placeholder
> that a parser may keep (`helpers.rs`, `img_attr`). Reader pages pad `data-src` with tabs and
> newlines before the URL, so the absolute-URL check trims first; without it every page of
> Mangasushi and KSGroupScans read "No pages found".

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
> `/api/comics/<slug>/chapters`. Keys on both have no trailing slash, and deep links keep the
> slash form of the link they get.

Not built: LinkManga (its WordPress answers "Error establishing a database connection"),
MangaGG (Cloudflare refuses this sandbox), MadaraDex (a custom theme whose image CDN needs
cookies from a web view), Sleepy Translations (left out by the owner). KenScans runs on the Iken
template, not Madara.
