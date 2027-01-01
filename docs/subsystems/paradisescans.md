---
title: Paradise Scans (en.paradisescans)
type: subsystem
created: 2026-12-28
updated: 2027-01-01
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/f9c056d/sources/en.paradisescans/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/f9c056d/sources/en.paradisescans/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/f9c056d/sources/en.paradisescans/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/f9c056d/sources/en.paradisescans/res/filters.json
  - ext: https://paradisescans.com
verified_at: f9c056d
---

Paradise Scans (`paradisescans.com`) is its own site over a JSON API at `/api`. Everything here was
read from the live API.

It merged upstream as #1031 on 2027-01-01, and the crate with its tests moved to `merged-sources`
([[archives]]). kkantan approved it with one suggestion that is not in the merged code: filter locked
chapters before converting them. Include it in the next update.

## API

- `GET /api/series` takes `type`, `sort`, `dir`, `status`, `access`, `genres`, `tropes`,
  `age_ratings`, `per_page` and `page`. Sorts run downward unless `dir=asc` is sent, and the title sort
  needs it.
- `GET /api/series/{slug}` and `/api/series/{slug}/chapters` are separate, so details arrive first.
- `GET /api/chapters/{id}` holds `images`, or `content` for a novel, which is plain text. A locked
  chapter still answers 200, with `locked` set and no images. A chapter key is the site's id.
- The home page has no feed of its own; each row is one of those lists, so home makes five
  requests. Featured Now is the first four series of the featured, new and latest lists.

## What the data looks like

- Genres are typed by hand (`yaoi`, `YAOI`, `Yaoi`), so tags are put in title case and deduplicated.
- All but one of 338 series had no age rating on 2026-12-28. The Content Level setting sends nothing
  while all four levels are chosen, and choosing Explicit alone finds almost nothing. That is the
  site's data, not a fault in the filter.
- New chapters start locked, so Latest Updates marks them locked instead of hiding them. The Hide
  Locked Chapters setting works on the chapter list.
