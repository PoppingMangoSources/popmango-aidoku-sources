---
title: MangaHere (en.mangahere)
type: subsystem
created: 2027-01-01
updated: 2027-01-02
sources:
  - code: sources/en.mangahere/src/lib.rs
  - code: sources/en.mangahere/src/helpers.rs
  - code: sources/en.mangahere/src/home.rs
  - code: sources/en.mangahere/src/reader.rs
  - code: sources/en.mangahere/src/test.rs
  - code: sources/en.mangahere/res/source.json
  - code: sources/en.mangahere/res/filters.json
  - ext: https://www.mangahere.cc
verified_at: 4e3c965
---

MangaHere is server-rendered HTML with no JSON API, and a sister site of [[mangatown]]. Three hosts
serve it: `www.` for search, details and the desktop reader, `m.` for the scrolling reader, and
`newm.` for the home page.

## Access

> ⚠️ Adult series show an age page without the `isAdult=1` cookie, so `request` sends it with every
> page. Covers and pages answer 403 without `Referer: https://www.mangahere.cc/`.

## Home

The owner's order is in `ROWS` (`src/home.rs`): Hot, Recommended, New,
Latest Updates, Trending, Ranking (Weekly), with four a page for the last and for the updates.

> ⚠️ The site's banners are left out. On 2027-01-01 all seven series behind the five on `newm.` and
> the five on `www.` answered 404 ("According to the requirement of the Copyright Party"), and the
> owner hit it in the app. Their images date from 2019. The source's first version had them; open
> each one before adding them back. `live_home_series_open` opens every series the home rows show.

The ranking carousel holds the week's ten in its first two slides, then the month's and the total's.
`/ranking/` opens with the same ten, so it is the row's "see all" list.

## Search and filters

> ⚠️ As on MangaTown, `/search` ignores the sort and the directory takes one genre, so `search_url`
> picks between them and a note filter says so. Genre ids hold both forms the site uses,
> `{search number}-{directory path}`. Several genres match any of them, not all.

> ⚠️ The form's "after" (`released_method=gt`) is ignored here too, even with a year of 2100, so the
> Released select offers only On and Before (kkantan on #1045). It does nothing without a year.

## Reader

`get_page_list` tries the scrolling reader, `m.mangahere.cc/roll_manga/{series}/{chapter}/`, which
prints a whole chapter but is missing for many series. The desktop reader comes next: webtoons carry
a packed `newImgs` list, and other chapters ask `chapterfun.ashx` for each page, with an empty key
and the `X-Requested-With` header. `unpack` in `src/reader.rs` undoes the packed scripts. A `newImgs`
list with nothing in it counts as missing, so the chapter still falls through to `chapterfun.ashx`.

A phone that switches to the scrolling reader gets a `/roll_manga/` address, so `split_path` takes both
paths. MangaTown and MangaHome have no such page (404 on 2027-01-02).

> ⚠️ Chapters the site withholds (Vinland Saga and Omniscient Reader among them, seen from a US
> address) answer with `images/war.jpg` for every page. The source says so instead of showing it.

Not checked in the app yet.
