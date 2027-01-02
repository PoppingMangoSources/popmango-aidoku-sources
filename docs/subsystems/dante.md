---
title: Dante template (en.mythtoons, en.opheliascans)
type: subsystem
created: 2026-12-30
updated: 2027-01-02
sources:
  - code: templates/dante
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mythtoons/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.mythtoons/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.opheliascans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/aff923a/sources/en.opheliascans/src/lib.rs
  - ext: https://mythtoons.org
  - ext: https://opheliascans.com
verified_at: ff514ff
---

Merged upstream as #1035. Both sources moved off `main`; their last copies and the template's tests are on
`merged-sources`, and `main` keeps upstream's copy of the template. Start any change from upstream's crates
([[archives]]).

Myth Toons (`mythtoons.org`) and Ophelia Scans (`opheliascans.com`) run the same Next.js site, whose
footer reads "Made by Dante". Everything here was read from the live sites. A probe for `/PT.json`
on 174 other sources' domains found no third one; 35 of those refused or didn't connect.

## Catalogue

- `GET /api/manga-list` answers every series at once, latest first, with descriptions, genres and
  chapter counts. The site searches, filters and sorts it in the browser, and so does the template.
- Only four sorts and the On Sale Now listing need another request: bookmarks, views, ratings, and
  Trending, which adds views, 50 per bookmark and the update time.
- Genres and Tags on the site are one list, so one Excluded Genres setting covers both. The same
  genre is spelled several ways, some after a zero-width space; `label` in `helpers.rs` and in
  `scripts/update_genres.py` must give the same spelling.
- The site has an Origin filter, but the public catalogue carries nothing to filter it by. Its On Sale
  filter is left out as a price control.
- Eleven Myth Toons series date `createdAt` as `30-08-2025, 09:09 am`, so dates are parsed before
  they are compared.

## Home

- The home page's flight data holds only the latest cards. The other rows join ids from `/PT.json`
  (Pinned Collection) and the ratings, views and sale feeds with the catalogue.
- The top slider has no heading on the site. It shows the ten newest series, so its row is Newest,
  the name of the site's sort.
- View All beside Latest Updates opens the site's list of comics only, so the `latest` listing leaves
  novels out. They have their own listing.
- Most newest chapters are locked. With Hide Locked Chapters on, a card shows its newest free one.

## Keys and pages

- A series key is its path, because `/manga/<id>` and `/novel/<id>` don't answer for each other.
- `RSC: 1` returns a page's flight data without the HTML. Long text sits in its own row, and
  `rsc.rs` puts it back.
- A locked comic chapter still lists its pages, but their images are refused. A locked novel
  chapter has no `document`.
- Novel spans count UTF-16 units.

## Testing

- `/api/` answers 403 to the test runner's default user agent and 200 to a browser one, which the
  app sends by itself. The live tests need a runner that sends the app's
  (`testing.md` in the aidoku-source skill); the source sets none.
