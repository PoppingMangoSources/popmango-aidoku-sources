---
title: We Tried TLs (en.wetriedtls)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.wetriedtls/src/lib.rs
  - code: sources/en.wetriedtls/src/home.rs
  - code: sources/en.wetriedtls/src/models.rs
  - code: sources/en.wetriedtls/src/helpers.rs
  - code: sources/en.wetriedtls/src/reader.rs
  - code: sources/en.wetriedtls/src/markdown.rs
  - code: sources/en.wetriedtls/src/test.rs
  - ext: https://wetriedtls.com
verified_at: bdc98b5
---

About 190 novels and 20 comics behind a JSON API (`api.wetriedtls.com`), with no bot protection and no
headers needed. Eighteen titles exist as both a novel and a comic, which is why Label Novels is on by default.

## Search and lists

`/query` takes every filter at once. Without `orderBy` it sorts by views while the site's own menu starts
on newest, so the source always sends one. Genres are ids in a JSON array (`tags_ids=[13,14]`), with
`excluded_tags_ids` beside it and `tag_match=any` to match any of them. The text box also finds authors.
An `adult` parameter is accepted and changes nothing.

Genres are a static list from `/tags`. Cyberpunk is there three times and only the one with series is kept.
`live_filter_options_match_the_site` fails on a new genre.

Home is six requests sent together. Cards in the feeds carry no tags, so their rating stays unknown.

## Chapters

`/chapters/<slug>` lists the free chapters and `/chapters/<slug>/paid` the ones still sold, newest first and
never the same chapter in both. The second is requested only with Show Locked Chapters on.

> ⚠️ Both answer 400 for a slug that starts with a number ("30-years-have-passed-since-the-prologue"), since
> they also take an id. `chapters` looks the id up first for those. The chapter page is the other way
> round: it takes the slug only, so series are keyed by slug.

> ⚠️ `index` is text in the chapter lists and a number in `/latest`.

All 35,553 chapter dates had the same shape on 2027-01-02. The test runner cannot read its fractional
seconds, so no test asserts one.

## Reader

Novels are HTML, turned into one page of Markdown because the app's text reader opens only for that.
Footnotes become a numbered list with `[1]` left in the text.

> ⚠️ Every comic page is cut into tiles and shuffled. Each page's `k` holds the number of columns and rows
> and a seed, masked with `page_key` and the page's position. Tiles are rounded down to whole 16 pixel JPEG
> blocks, and the strip left at the right and bottom stays in place. `Tiles` reads the token and
> `PageImageProcessor` puts the page back together. `review_tiles` pins values whose pictures were looked at.

## Covers

Covers are uploaded at up to 2 MB, so the source asks the site's own image resizer for them (about 35 KB).

> ⚠️ The resizer always answers with AVIF, which iOS reads from version 16.

Not checked in the app yet: comic pages, covers, chapter dates and footnotes.
