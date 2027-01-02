---
title: MangaTown (en.mangatown)
type: subsystem
created: 2027-01-01
updated: 2027-01-02
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mangatown/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mangatown/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mangatown/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mangatown/src/lib.rs
  - ext: https://www.mangatown.com
verified_at: aff923a
---

Merged upstream as #1044 and moved off `main`; the last copy is on `merged-sources`. Start any
change from upstream's crate ([[archives]]).

> ⚠️ Upstream merged before the year filter was changed, so it still has two year boxes, Released In and
> Released Before. The one Released choice and the merged request code are only in the archived copy.

MangaTown is server-rendered HTML with no JSON API. Its sister site is covered in [[mangahere]]:
both share keys (`v01/c001.5`), the search form and the "directory sorts, search filters" split.

## Home

The owner's order is in `ROWS` (`src/home.rs`): Hot, New, Featured (ranked, four a page), Romance,
Shounen, Latest Releases, Seinen, Shoujo, Hot This Week (ranked, four a page). Three requests load
it: the mobile home page, `/latest/` and `/hot/?wviews.za`.

> ⚠️ The desktop home page cuts its titles short. The mobile one keeps the whole title in the cover
> link's `rel`, so the rows are read from there.

> ⚠️ Each row's "see all" list was compared with the row on 2027-01-01. `/latest/shounen/`,
> `/latest/seinen/` and `/latest/shoujo/` hold other series than their rows, while the directory
> sorted by latest chapter matches all 15. New matches only `m.mangatown.com/new/`. The Hot row
> has six series and shares about half of them with `/hot/`. `live_listings` checks the others.

## Search and filters

> ⚠️ `/search` ignores the sort, and the directory takes one genre and no typed filters, so
> `search_url` uses the directory until a query, a second genre, an exclusion, a rating or a typed
> filter needs the search. A note filter tells readers.

> ⚠️ The search takes genre names (`genres[Slice Of Life]`) and the directory takes slugs
> (`slice_of_life`). The filter keeps names, and `slug` turns one into the other; no genre in the
> list breaks that rule.

> ⚠️ "Released after" (`gt`) returns the same results as no filter, so the Released select
> offers only On and Before, beside one year box (kkantan on #1044). The search also ignores the series type.

## Reader

> ⚠️ Chapters are read from the mobile reader. It prints every image of a webtoon at once. Other
> chapters show one image a page, whose file name can't be worked out ahead, so each page keeps its
> own address and `get_image_request` finds the image when the page is opened.

Not checked in the app yet.
