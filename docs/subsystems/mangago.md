---
title: Mangago (en.mangago)
type: subsystem
created: 2027-01-01
updated: 2027-01-02
sources:
  - ext: https://github.com/Aidoku-Community/sources/tree/main/sources/en.mangago
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/tree/feat/en.mangago/sources/en.mangago
  - ext: https://www.mangago.me
verified_at: 53f3d28
---

Mangago (`mangago.me`) is upstream's own source, never kept on `main`. The home page and listings
go up from `feat/en.mangago`, cut from upstream.

> ⚠️ Cloudflare answers this sandbox's own requests with 403, so nothing was tested live. The
> parsers were run over pages saved on 2026-12-31: the desktop layout of every page, and the
> phone layout of the home, top and new pages from the owner.

## Two layouts

The site picks a layout from the user agent, and the app sends the device's own, so an iPhone gets
the phone page and an iPad usually gets the desktop one. Both are read with shared selectors.

| | Phone | Desktop |
|---|---|---|
| Featured | `#popular_manga_list`, 250 series (the first 20 are used) | `#recommand`, 10 series |
| Genre lists | ten series, titled "Top 10" | five series, titled "Top 5" |
| Genre links | a raw space (`School Life`) | `%20` |
| Genres in a list row | separated by `/` | separated by `,` |
| Author on a series page | `Author(s):` in upstream's code, not captured | `Author:` |

> ⚠️ The phone page's Featured row is the desktop page's Popular row. Popular Manga therefore comes
> from `/genre/all/1/?sortby=comment_count`, which the site calls Popularity, on both layouts.

> ⚠️ The genre pages ignore `sortby=random` and answer in A to Z order, so there is no Random sort.

## Home

Five requests at once: new manga, `/topmanga/`, the home page, Popularity and latest updates. The
order is the owner's: New Manga, Week's Top, Featured Manga, Popular Manga, Latest Update, then
each genre's list. Week's Top is on `/topmanga/`, not the site's home page. New Manga's authors, summary, genres and status are all in its list row, the
status only as an icon (`manga_opened` or `manga_closed`) in the title's style.

> ⚠️ Week's Top is found with `div:has(h2)` and its exact title. `div:has(> h2)` passed every test and never
> matched in the app (SwiftSoup 2.13.7), so the row was missing until the owner saw it (2027-01-02).

Chapter keys are the site's own links. Nearly all end in `/pg-1/`, so an opened link is given that
ending, whatever page it was copied from.

> ⚠️ A few chapters (`/nbt/<hash>/Ch0/`, `/bt/<id>/Ch0/`) end in `Ch0` instead, and that ending has to
> be kept. The first version of this page said every link ends in `/pg-1/`, which was wrong.

> ⚠️ Read the genre links with `attr("href")`, not `abs:href`. The phone page's hold a raw space, and the
> app builds `abs:` links with `URL(string:)`, which refuses one before iOS 17, so School Life and its
> like would lose their rows there. `layout` takes the links with or without the site's address.

## Official chapters

Not in the source: the owner took it out of the pull request for now (2027-01-01). The finished code is
`scanlator` in `src/helpers.rs` at `cd0e0a0`, kept on `chore/en.mangago-before-rebuild-cd0e0a0e`.

The site has no official flag. Uploaders write it in the chapter title ("Official Uncensored") or in
their own name, and that code credits a chapter with the whole word as `Cherumi (Official) ✓`. All
1,050 titles with the word in search results used it as a label. A list of label words had to be kept
up by hand, and ticking only titles that start with the word missed 21 of them, mostly "Uncensored
Official".

> ⚠️ Keep it one name. The app's library counts compare the whole joined credit with the saved
> uploader filter (`CoreDataManager+Chapter.swift`), so a second "Official" entry would miscount.

## Earlier fixes to keep

- The image list can end in a comma, so blank entries are skipped.
- The phone page's `imgsrcs` is missing pages, so the reader alone asks for the desktop page.
- One `JsContext` serves a chapter's image keys, and a missing key fails the chapter rather than
  dropping the page.
