---
title: Toonkotsu (en.toonkotsu)
type: subsystem
created: 2026-11-20
updated: 2026-12-19
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/api.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/models.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/reader.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/src/filters.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/1dae65025d181048b12b314971da38e89361f7a5/sources/en.toonkotsu/scripts/update_tags.py
  - ext: https://github.com/Aidoku-Community/sources/tree/main/sources/en.toonkotsu
verified_at: 1dae650
---

Toonkotsu rebuilt its site in December 2026 (a Next.js app over a JSON API). The old
`/cdn/v1/` catalogue, `hid` keys and encrypted reader are gone, so the source was rewritten
from upstream's crate; the rework and its follow-ups merged upstream (last fork change
2026-12-14) and the crate left main after snapshot `1dae650`, so the paths below name files on
`merged-sources` ([[archives]]). Facts
below come from a browser capture of the new site and Firecrawl reads; the sandbox itself
gets Cloudflare 403 on every request, so the live tests in `src/test.rs` cannot run here.

- **Keys** are the site's manga ids (`/manga/{id}`). Chapter ids start with the manga id
  and a `~` (`/read/{id}~...`), so a chapter url deep-links on its own
  (`sources/en.toonkotsu/src/lib.rs`, `keys_from_url`).
- **Tags** are static lists refreshed by `sources/en.toonkotsu/scripts/update_tags.py`: the
  tag filters in `filters.json` from `/api/tags`, and `src/baka.rs` (about 2,000 detailed
  tags with ids and ratings) from the 19 `/tags/{id}-{slug}` kind pages. The site has no
  endpoint for detailed tags, so fetching them at runtime would cost 19 page requests; a
  site with one JSON endpoint for them (merged `en.atsumaru`, `/explore/availableFilters`)
  fetches them in `DynamicSettings` instead.
- **Browse** `/api/browse` returns 36 cards, `pages` and a 0-based `page`. Tags go by name
  (`tags`, `without`); MangaBaka detailed tags only by numeric id (`btags`, `bwithout`,
  with `bweight` and `bspoil` only alongside `btags`). Author and artist search send `by`, the
  creator's slug (`BrowseParams::creator` in `sources/en.toonkotsu/src/api.rs`).
- **Home rows** use the requests the site's own rows use, checked by first titles against
  the live homepage: Top rated, Most read and Recently added are `/api/top?kind=rated|followed|new`
  (the `/rankings` pages render the same list); New and popular "right now" is browse
  `added=30&sort=follows`; Most viewed in 90 days is `/api/most-viewed?days=90`; the genre and
  platform spotlights are browse `tags=`/`publisher=` with `sort=follows`, from the lists the
  site's row selectors offer (`sources/en.toonkotsu/src/home.rs`). Updated this week and
  Little known, well rated are browse presets from the site's For You page.
- **Home feeds** that are not browse (`/api/home/popular`, `/api/top`, `/api/latest`,
  `/api/most-viewed`) ignore ratings, types and blocked tags, so `Shown` filters their cards
  locally (`sources/en.toonkotsu/src/models.rs`).
- **Details** come from the `/manga/{id}` server component (`RSC: 1`), searched by keys
  rather than position (`sources/en.toonkotsu/src/rsc.rs`, `Card::on_page` in
  `sources/en.toonkotsu/src/models.rs`). Chapters are
  `/api/chapters/{id}`, oldest first; an `alt` entry is another group's upload of a
  chapter the site lists once. Official uploads come as groups named `"<Publisher> (Official)"`,
  which the site's own code strips; the source shows them as `"<Publisher> ✓"`, as merged
  Kagane ticks official sources (`From<ChapterEntry> for Chapter` in `models.rs`).
- **Pages** are `/api/page/{chapter id}/data/{index}`. Tall pages arrive as SVG made of
  base64 slices plus `<use>` copies, stitched on a canvas in
  `sources/en.toonkotsu/src/reader.rs`.

> ⚠️ The slices are AVIF whatever the request's `Accept` says (`test_slices_are_avif_for_any_accept`,
> run in CI on 2026-12-12 against Overgeared ch.150), so a header cannot ask for an easier format.
> On a device, sliced pages showed black until Reload, most often on reopening a chapter or
> starting it partway. A page read back from Nuke's disk cache has no `URLResponse`
> (`decodeCachedData` in Nuke's `TaskLoadImage.swift` passes none), so `process_page_image` got
> no `content-type`, passed the SVG through undecoded, and the empty image was then kept in the
> memory cache. Pages are now told by their bytes (`is_svg` in `reader.rs`) when the header is
> missing. The app's canvas also ignores a slice it fails to decode or draw (`newImage`/`drawImage`
> in AidokuRunner's `Imports/Canvas.swift`), so a bad slice would still leave a gap.

> ⚠️ Cards flag only `adult` (erotica and pornographic alike) or `suggestive`, and the
> server writes unset flags as `"$undefined"` and shared values as `"$..."` references.
> `present` in `models.rs` reads both as missing; a plain `Option<bool>` fails the card.

> ⚠️ A rated MangaBaka tag shows only by the site's own rule (`shows_rated` in
> `filters.rs`): rated 1 needs Suggestive, rated 2 needs Erotica or Pornographic. The
> Blocked Detailed Tags lists and detail tags both go through it.

> ⚠️ A tag the search includes overrides the same tag blocked in settings
> (`BrowseParams::url`); sending both makes the site return nothing.

> ⚠️ With a page processor registered the app skips image decoding, so SVG pages reach
> `process_page_image` as raw bytes. The app decodes what it can before the call
> (`PageInterceptorProcessor.processAsync`), so a page it could not decode has no width;
> only that and a content type naming svg are read as bytes, everything else passes through.

> ⚠️ Every paged endpoint counts from 0: `/api/browse`, `/api/top` and `/api/latest` all take
> `page = aidoku page - 1`. Sending the app's page as is skipped the first page of every
> ranking (Top Rated opened on its 51st title) and the newest Latest batch.

> ⚠️ On a title page the `{manga, collections, groups}` object writes `authors`, `artists` and
> `editions` as `"$row:path"` references to a fuller copy of the same card elsewhere in the
> payload. Decoding that object failed every title ("did not return this title");
> `Card::on_page` takes the copy whose id matches and whose `authors` is an array. The
> `/rankings` pages' `first` lists use the same references, so rows read JSON endpoints instead.

> ⚠️ `/api/top` only knows `rated`, `followed` and `new`; `views90`, `month` and the other
> rankings kinds answer 400.

> ⚠️ `/api/publishers` lists some names twice; the Blocked Publishers multi-select sorts and
> dedups them, since repeated values break a settings list.

> ⚠️ "Looked at lately" on the site is the reader's own history, so the home row in that
> slot is Top Rated of All Time (ranked) instead, at the owner's request. The owner also
> asked for Most Read and Long and Finished as BigScrollers, with Most Read swapped into
> Recently Added's slot, dropped the second Top Rated row, and wants settings to refresh
> `listings` as well as `content` (`check-sources.py` notes it; kept on purpose).

> ⚠️ A server component text row is `id:T<hex byte length>,<text>` with no newline after it,
> so the next row starts on the same line. Splitting the payload on newlines dropped that row
> (84 of 265 rows on one title page), which could lose the English edition cover;
> `Flight::from` in `rsc.rs` skips text rows by their byte length instead.

> ⚠️ `/api/chapters/{id}` gives some chapters a `thumb` value. The image is
> `/api/chapter-thumb/{chapter id}?w=160&v=<hash>`, where `v` is the site's djb2 hash of the
> thumb in base 36; matching it keeps requests on the site's cached copies. A chapter
> without `thumb` has no image (the site draws an empty frame).

> ⚠️ The Content Ratings setting offers Safe, Suggestive and Adult (Erotica & Pornographic),
> at the owner's request; `settings::content_ratings` expands `adult` into the site's two ids
> and drops any other stored value, so a selection from before the change can't leave adult
> titles showing while Adult reads unchecked. The Content Rating filter keeps all four.

> ⚠️ Blocked Scanlation Groups follows the site's own rule (`ChapterEntry::blocked_by` in
> `models.rs`): a chapter goes only when every group on it is blocked, and a joint
> `"A & B"` credit counts when it splits into blocked names. Names match without case and
> without `(Official)` or the `✓` the source shows. Blocking runs before deduplication, so a
> blocked listed upload gives way to another group's. It can't be a search filter: `group`
> takes ids that `/api/groups` (names and counts only) doesn't give, and the site has no
> exclude parameter for it.

> ⚠️ The site's reader preloads pages ahead (1, 2 or 4 at a time) and opens the next chapter
> by itself; both are reader settings the app owns. It asks only for `data` pages and falls
> back to `data-saver` after two failed retries, which the source doesn't do.

> ⚠️ `by` takes a slug and ignores a display name, returning the whole catalogue. Slugs keep
> only ASCII letters and digits within each word and join words split on spaces or `-` with
> `-` ("Man☆Gatarou" is `mangatarou`), checked against eight `/author/` links. `by` matches
> artists too. A name with no ASCII letters has no slug and matches nothing; accented letters
> are dropped, which no captured name confirmed.

> ⚠️ `group` takes a group id (`kaynscans`), not a name, and matches every title the group
> uploaded a chapter to: `group=kaynscans` returned 417 titles against 101 for
> `publisher=Kayn Scans`. Publishers do not stand in for groups. The site's browse form has
> no group filter.

> ⚠️ The site's reader loads pages from `img.toonkotsu.com` and retries with `?r=1`, `?r=2`.
> The source reads `toonkotsu.com`, which served SVG pages directly where the img host
> redirected to a signed third-party CDN; raster pages redirect to that CDN on both hosts.
> Some networks cannot reach that CDN at all. `toonkotsu.com/...?r=1` is served by
> `img.toonkotsu.com` without the CDN (checked 2026-12-13); `img.toonkotsu.com/...?r=1`
> still redirected to it without the reader's cookie. A page that fails to load reaches
> `process_page_image` as a 404 placeholder, in the reader and in downloads alike, and
> `reader::retry` asks for it again with `r=1`; after one such success, `reader::page_url`
> asks every later page with `r=1` from the start, so each does not first wait out the CDN.
> A Paperback reader on a VPN confirmed `?r=1` loads the pages where the CDN failed.

> ⚠️ Only reader pages take that fallback. Covers and chapter thumbnails keep the host the API
> gives them: sending them through `r=1` on `toonkotsu.com` broke them (fixed in `d4cb81e`).

> ⚠️ Tall pages read back from the app's disk cache arrive without headers, so the stitcher tells
> an SVG page by its bytes, not by `Content-Type`; going by the header drew them black (`7ab3b9b`).

> ⚠️ Older chapters carry a date with no time. Parse the date-only form as well as the full
> timestamp, or those chapters show no date (`9685d01`).

> ⚠️ The daily genre and publisher spotlights pick from fixed lists (18 genres, 20 publishers as
> of `20926da` and `a6ed4d5`) taken from the site's row selectors; a name the API doesn't know as
> a slug returns the whole catalogue, so add one only after checking its browse result.

## Reference implementations

- keiyoushi `src/en/toonkotsu` (updated for the new site) for the page url and the
  sliced SVG pages. Treat as a lead, not evidence.
