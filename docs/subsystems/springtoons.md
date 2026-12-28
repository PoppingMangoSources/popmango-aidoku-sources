---
title: Spring Toons (en.springtoons)
type: subsystem
created: 2026-12-28
updated: 2026-12-28
sources:
  - code: sources/en.springtoons/src
  - code: sources/en.springtoons/res
  - ext: https://springtoons.org
verified_at: 3349c62b
---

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
