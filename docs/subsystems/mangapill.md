---
title: MangaPill (en.mangapill)
type: subsystem
created: 2026-12-07
updated: 2026-12-07
sources:
  - code: sources/en.mangapill
  - code: sources/en.mangapill/src/lib.rs
  - code: sources/en.mangapill/src/helpers.rs
  - code: sources/en.mangapill/src/home.rs
  - code: sources/en.mangapill/src/test.rs
  - code: sources/en.mangapill/res/source.json
  - code: sources/en.mangapill/res/filters.json
  - ext: https://mangapill.com
verified_at: 1b5fccc3
---

MangaPill (`mangapill.com`) is server-rendered HTML with no JSON API and no shared WordPress
theme. Plain HTTP requests reach every page from this sandbox, while chapter image hosts on
`readdetectiveconan.com` require `Referer: https://mangapill.com/` (`sources/en.mangapill/src/lib.rs:156`).

## Legacy Aidoku compatibility

`Aidoku-Community/legacy-sources` shipped `en.mangapill` at `version: 2` using the same root-relative
`/manga/<id>/<slug>` series keys and `/chapters/<mangaId>-<chapterId>/<slug>` chapter keys
(`sources/en.mangapill/src/helpers.rs:53`).

> ⚠️ Aidoku offers an update only when the repository `version` exceeds the installed version, so
> the upstream submission starts at `version: 3` (`LEGACY_SOURCE_VERSIONS` in
> `scripts/check-upstream-scope.py:29`; see [[source-checks]]). Because series and chapter keys
> match legacy v2, `breakingChangeVersion` stays unset.

## Discover layout and unpaged feeds

The Discover page follows the owner's four-row order (`sources/en.mangapill/src/home.rs:78`):

1. `Featured Chapters` — `Scroller` from `.featured-grid > div` on `/`
2. `New Chapters` — `MangaChapterList` (`page_size: Some(5)`) from the `New Chapters` grid on `/`, linking the `Recent Chapters` listing (`/chapters`, matching the top navbar label)
3. `Recently Added Mangas` — `Scroller` from `/mangas/new`, linking the `New Mangas` listing (`/mangas/new`, matching the top navbar label)
4. `Trending Mangas` — `MangaList` (`ranking: true`, `page_size: Some(5)`) from the `Trending Mangas` grid on `/` (`listing: None`, since `/trending` returns 404 on the live site)

`/` and `/mangas/new` are fetched concurrently with `Request::send_all` after sending skeleton
placeholders (`sources/en.mangapill/src/home.rs:152`). Both `/chapters` and `/mangas/new` are
fixed single-page feeds with no `Next` button (`?page=2` returns identical items), so
`get_manga_list` returns `MangaPageResult::default()` when `page > 1` (`sources/en.mangapill/src/lib.rs:129`).

> ⚠️ `aidoku-test-runner` uses `scraper`, which rejects `:contains(...)` selectors and returns bare
> `Node` wrappers from `Element::parent()` and `Element::next()`. Home sections match `<h4>` text in
> Rust via `doc.select("div")?.rfind(...)` (`sources/en.mangapill/src/home.rs:35`), and detail cells
> select `cell.select_first("label + div")` rather than `cell.select_first("div")` because
> `scraper` includes `cell` itself in descendant matches (`sources/en.mangapill/src/helpers.rs:170`).

> ⚠️ Home `New Chapters` timestamps sit in `<time-ago datetime="2026-12-07T08:07:36Z">`. Passing
> `chrono`'s `"%+"` format string to `parse_date` passes runner tests while returning `None` on iOS
> (`NSDateFormatter` uses Unicode UTS #35); parse them with `parse_date_with_options` and
> `"yyyy-MM-dd'T'HH:mm:ssXXX"` in `"en_US_POSIX"` / `"UTC"` (`sources/en.mangapill/src/home.rs:61`),
> enforced by [[source-checks]].

## Search, tags, viewer and chapter labels

`/search` combines `q` with `type`, `status` and repeated `genre` parameters in one GET form
(`sources/en.mangapill/src/helpers.rs:362`), so `hidesFiltersWhileSearching` must stay unset.

> ⚠️ All 47 genres on series pages appear verbatim in `sources/en.mangapill/res/filters.json:47`
> with `"isGenre": true` and no duplicate `"ids"` array. Leave `"supportsTagSearch"` unset: setting
> it short-circuits `AidokuRunner`'s `matchingGenreFilter` to `.select(id: "genre", ...)`, bypassing
> the `MultiSelect` arm.

> ⚠️ Series viewer direction comes from the `Type` metadata cell (`manhua`, `manhwa` and `webtoon`
> map to `Viewer::Webtoon`; `oel` maps to `Viewer::LeftToRight`; `manga`, `doujinshi` and `one-shot`
> map to `Viewer::RightToLeft`) alongside strip tags (`sources/en.mangapill/src/helpers.rs:257`).

> ⚠️ Alternate chapter uploads on series such as Berserk use labels like `Group 2 Chapter 386`, and
> home rows use `#142`. `parse_chapter_label` extracts `Group N` into `Chapter.scanlators` before
> parsing the real chapter number and clears `Chapter.title` when only the number remains so the app
> never renders `Ch. 2 - Group 2 Chapter 386` or `Ch. 142 - #142` (`sources/en.mangapill/src/helpers.rs:300`).
