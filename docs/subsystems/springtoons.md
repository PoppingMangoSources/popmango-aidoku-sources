---
title: Spring Toons (en.springtoons)
type: subsystem
created: 2026-12-28
updated: 2027-01-01
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/src/models.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.springtoons/src/settings.rs
  - ext: https://springtoons.org
verified_at: 34b65d9
---

Merged upstream as #1032 and moved off `main`; the last copy is on `merged-sources`. Start any
change from upstream's crate ([[archives]]).

Spring Toons (`springtoons.org`) is a SvelteKit site over a JSON API at
`https://api.springtoons.org/api/v1`. Everything here was read from the live site.

## Home

- The featured carousel exists only in the site's page data, `GET /__data.json`;
  `comics?collection=featured` answers an empty list. The same file carries four of the other
  rows, so home makes two requests, and the second one is Trending Weekly.
- That file is one flat list. An object or array in it holds the positions of its values, and
  `page_field` in `helpers.rs` puts one named field back together.
- Popular and Completed are the chips under Our Translations: `collection=project` with a sort
  or a status.

## Search

- `genre` and `tag` match all their values, `genreMatch=any` loosens genres, and `excludeGenre` and
  `excludeTag` exclude. An empty value is refused, so an empty list is never sent.
- The tests compare how many series each filter returns with the count the API reports.

## Chapters

- A chapter key is its slug, `{series}-chapter-{n}`, so a pasted link needs no request.
- Side stories are numbered from 1001, specials from 2001 and notices 9999. Those keep their
  title and show no number.
- Reading a premium chapter answers 403.
- Ratings are out of 10.
