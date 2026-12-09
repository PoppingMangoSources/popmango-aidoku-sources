---
title: MangaKatana (en.mangakatana)
type: subsystem
created: 2026-12-07
updated: 2026-12-09
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/src/settings.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/res/source.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/7b146223bce1457b83f32eb4ab895a20b36bea74/sources/en.mangakatana/res/settings.json
  - ext: https://mangakatana.com
verified_at: 5e7de78a
---

MangaKatana merged upstream as [956](https://github.com/Aidoku-Community/sources/pull/956)
(`a2fb75a`) and left main after snapshot `7b14622`; the crate and its tests are on
`merged-sources`, and the paths below name files in that snapshot (see [[archives]]).

MangaKatana (`mangakatana.com`) is a custom PHP/UIkit site with server-rendered HTML listings and
inline JavaScript page arrays. The sandbox reaches it directly; chapter images require
`Referer: https://mangakatana.com/` (`sources/en.mangakatana/src/lib.rs:182`).

## Legacy Aidoku migration and rate limiting

`Aidoku-Community/legacy-sources` shipped `en.mangakatana` at `version: 3` with numeric series keys
(`"18224"` instead of `"/manga/berserk.18224"`), bare chapter keys (`"c1"` instead of
`"/manga/berserk.18224/c1"`) and an `"imageServer"` reader preference.

> ⚠️ Upstream submissions start at `version: 4` (`LEGACY_SOURCE_VERSIONS` in
> `scripts/check-upstream-scope.py:31`) with `"breakingChangeVersion": 4` in
> `sources/en.mangakatana/res/source.json:15` so installed legacy v3 users see the update and get a
> library migration prompt (while fork `main` v4→v5 updates do not re-prompt). Keep the setting key
> named `"imageServer"` (`sources/en.mangakatana/res/settings.json:9`).

> ⚠️ Rapid bursts (such as a 302 single-result search redirect followed immediately by another fetch)
> can trigger an empty HTTP 200 throttle body in addition to non-2xx responses. The source sets
> `set_rate_limit(2, 2, TimeUnit::Seconds)` (`sources/en.mangakatana/src/lib.rs:40`), rejects blank
> 2xx bodies in `checked_html` (`sources/en.mangakatana/src/helpers.rs:29`), and retries an empty
> 2xx response once after a 1-second pause (`sources/en.mangakatana/src/helpers.rs:16`).

## Discover layout

The Discover page follows the owner's three-row order (`sources/en.mangakatana/src/home.rs:68`),
fetching `/` and `/new-manga` concurrently via `Request::send_all`:

1. `Hot Updates` — `MangaList` (`ranking: true`, `page_size: Some(3)`, `listing: None`) deduplicating `#hot_update .item` cards from `/`
2. `New Manga` — `Scroller` from `/new-manga`, linking the `New Manga` listing
3. `Latest Updates` — `MangaChapterList` (`page_size: Some(5)`) from `#book_list > .item` on `/`, parsing relative `.date` timestamps (`"4 minutes ago"`) before falling back to `MMM-dd-yyyy` (`sources/en.mangakatana/src/helpers.rs:341`)

## Search, single-select status, tag casing and author taps

MangaKatana splits text search (`/page/<n>?search=<q>&search_by=m_name|author`) from filtered
browsing (`/manga/page/<n>?filter=1&...`), documented by a trailing `note` entry in
`sources/en.mangakatana/res/filters.json:202`. When a search matches one series (or reaches the
final page of a narrow query), the site 302-redirects straight to `#single_book`; `single_book_card`
recovers the canonical `/manga/<slug>` key from `link[rel=canonical]` or `meta[property='og:url']`
(`sources/en.mangakatana/src/helpers.rs:138`).

> ⚠️ Although `/manga` renders three `<input type="checkbox" name="status">` boxes in HTML, its
> inline jQuery unchecks sibling status boxes on click and the PHP backend reads scalar
> `$_GET['status']` (`?status=1&status=2` silently drops Ongoing `1`). Keep `status` as a single
> `"select"` filter (`sources/en.mangakatana/res/filters.json:156`).

> ⚠️ Six detail-page genre badges lowercase their second word (`4 koma`, `Award winning`, `One shot`,
> `Sci-fi`, `Sexual violence`, `Super power`). `normalize_tag` maps them to match the 52 static
> `isGenre` options in `filters.json` (`sources/en.mangakatana/src/helpers.rs:169`), and
> `"supportsTagSearch"` stays unset so `AidokuRunner` resolves tapped tags to their `4-koma`-style
> slugs. `"supportsAuthorSearch": true` routes tapped author names (`FilterValue::Text { id: "author" }`)
> to `?search=<author>&search_by=author` (`sources/en.mangakatana/src/helpers.rs:407`).

## Details and inline reader scripts

> ⚠️ Scope detail selectors (`div.cover`, `.authors a.author`, `.summary > p`, `.value.status`,
> `.genres > a`) to `#single_book` (`sources/en.mangakatana/src/lib.rs:85`) so sidebar widgets cannot
> leak into series metadata, and omit alternate titles from `description_text`
> (`sources/en.mangakatana/src/helpers.rs:217`).

> ⚠️ Reader pages store image URLs in an inline `<script>` variable referenced by
> `data-src',<varName>` (alongside decoy arrays filled with `'about:blank'`). Because SwiftSoup in
> `AidokuRunner` stores `<script>` bodies as `DataNode` (`Element::text()` returns `None` in-app,
> while `Element::data()` is empty in `aidoku-test-runner`), read script bodies through
> `el.data().filter(|s| !s.is_empty()).or_else(|| el.html()).or_else(|| el.text())`
> (`sources/en.mangakatana/src/helpers.rs:483`; see [[source-checks]]).

> ⚠️ kkantan approved the merge with one comment on the free `chapter_request_url` in
> `sources/en.mangakatana/src/lib.rs:25`: "I would personally put this inline in `get_page_list`, or
> in `helpers.rs`." Upstream merged it unchanged, so a later update from upstream's crate should
> move it; `check-sources.py` now notes a free function in `lib.rs` that is called once.
