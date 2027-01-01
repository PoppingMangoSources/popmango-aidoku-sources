---
title: MangaHub (en.mangahub)
type: subsystem
created: 2026-12-28
updated: 2027-01-01
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/api.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/models.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/34b65d9/sources/en.mangahub/src/settings.rs
  - ext: https://mangahub.io
verified_at: 34b65d9
---

Merged upstream as #1028 and moved off `main`; the last copy is on `merged-sources`. Start any
change from upstream's crate ([[archives]]).

MangaHub (`mangahub.io`) is a React site over a GraphQL API at `POST /graphql`. It is not
Madara, and no other working site was found on its engine, so it is a standalone source.

> ⚠️ Cloudflare challenges every request from this sandbox, so nothing here was tested live. The
> facts come from the owner's page dump, one plain read each of eight public pages, and the
> owner's screenshots of a working client. The tests are fixtures in the same shapes.

## Queries

- `x:m01` names the site in every query. It is an enum, so it has no quotes.
- `search` takes `q`, `genre` and `excludeGenre` (slugs joined with commas, `"all"` for no genre),
  `genreMode` (`OR` or `AND`), `mod` (the sort), `hideNSFW`, `hideYaoi` and `offset`. A page is 30
  rows and `count` is the total. A page with `AND` and two exclusions was read live and obeyed both.
- When a text search finds nothing, the site asks again with `alt:true`, which searches
  alternative titles. The source does the same.
- `latestPopular` and `latest` were never seen with a genre exclusion. With the excluded genres
  setting on, the home query also asks for `genres` and drops those cards itself. Those are
  names, so each is turned into its slug first. All 148 slugs are the name in lowercase with every
  run of other characters as one hyphen (`Emperor's daughte` is `emperor-s-daughte`), and
  `super-power` and `superpower` are separate genres, so the comparison has to keep the hyphens.
- The four home rows share one request through GraphQL aliases.

## Adult and yaoi

Both switches are off by default, like the site's. The site leaves erotica, hentai, pornographic
and r-18 out of its genre panel while NSFW is off, and boys-love and yaoi while yaoi is off.
The source lists them all, and searching for one lifts only its own switch for that search.

## Reader

- `chapter(x:m01,slug:"…",number:N){pages}` answers `pages` as a JSON string, `{"p": prefix,
  "i": [names]}`. An image is `https://imgx.mghcdn.com/` + prefix + name.
- The chapter page's HTML holds at most ten images, so it can't replace the query.
- The site sends its `mhub_access` cookie as the `x-mhub-access` header on this query only. Loading
  a chapter page with `?reloadKey=1` issues a new key, which is what the site does when a key
  runs out. The source keeps one key and fetches another when the query fails.
- Images and covers load without a `Referer`.

> ⚠️ The site has code for encrypted page lists (`enc:v1:…`, keys from `/api/chapter-crypto`),
> switched off on every page seen (`chapterCryptoEnabled: false`). The source doesn't decrypt, so
> it reports an unknown format if the site switches it on. The site's code also accepts `pages`
> as an object of paths, which no capture showed.

## Chapters

- Keys are the chapter number: the API and the site's urls address a chapter by it, and no series
  among 3,865 sampled chapters repeated a number.
- Links such as `chapter-2855926` on series pages are decoys.
- Titles repeat the number as `Chapter 3`, `Ch.3`, `Chapter3` or `Vol.1 - Chapter 3`.

## To check in the app

Home, a search, a long series, two chapters in a row (the second reuses the key) and upload dates,
which the test runner can't parse.
