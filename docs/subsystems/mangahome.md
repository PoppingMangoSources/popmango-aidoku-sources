---
title: MangaHome (en.mangahome)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.mangahome/src/lib.rs
  - code: sources/en.mangahome/src/helpers.rs
  - code: sources/en.mangahome/src/home.rs
  - code: sources/en.mangahome/src/test.rs
  - code: sources/en.mangahome/res/source.json
  - code: sources/en.mangahome/res/filters.json
  - ext: https://www.mangahome.com
verified_at: 4e3c965
---

MangaHome is server-rendered HTML from the same engine as [[mangahere]] and [[mangatown]], on one
host with no cookie or `Referer` needed for covers and pages.

## Reader

> ⚠️ A chapter comes one of two ways. Newer ones print every image in `#viewer`. Older ones print an
> empty `#image` and ask `chapterfun.ashx` for it, which the source missed before v6, so they opened
> empty. That answer is blank without a `Referer` or `X-Requested-With` header.

The answer is a packed script that leaves this page's image and the next one's in `d`.
`get_image_request` runs it in a `JsContext`, as merged `zh.dm5` does, so no unpacker is needed.
Each of those pages costs one small request, made when the page is shown.

## Search and filters

> ⚠️ `/search` ignores the sort, and the directory sorts but takes one filter, so `search_url` picks
> between them and a note filter says so. `rating` and `released` are ignored without their
> `_method`, and `released_method=gt` is ignored even with a year of 2100, so the
> Released select offers only On and Before, beside one year box.

Directory pages are `/{path}/{page}.html?{field}.{az|za}`. `views_w` is the week's views; the sort
bar lacks it, but the source's two "This Week" listings use it.

## Home

The owner's order is in `ROWS`: Featured, Hot Yaoi, Latest Releases, New Shoujo, Completed Shoujo.
All but the latest come from `/`, which cuts visible titles short and keeps the whole one in `rel`.

> ⚠️ The site's "more" link for New Shoujo opens `/new`, which has every genre, so that listing is
> named New Manga. Completed Shoujo opens a search instead of the site's `/completed`, for the same
> reason. The banners date from 2018 and are left out.

## Details

Summaries over about 400 characters are cut by the site on every copy of the page. Some series are
licensed and list no chapters. Nothing on the page tells a strip from a page comic, so `viewer` is
left unset.

> ⚠️ The site answers many requests at once with 502. `checked_html` reports the status, since the
> body would otherwise read as an empty list.

Not checked in the app yet.
