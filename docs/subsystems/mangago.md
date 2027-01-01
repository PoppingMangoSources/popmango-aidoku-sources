---
title: Mangago (en.mangago)
type: subsystem
created: 2027-01-01
updated: 2027-01-01
sources:
  - ext: https://github.com/Aidoku-Community/sources/tree/main/sources/en.mangago
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/tree/feat/en.mangago/sources/en.mangago
  - ext: https://www.mangago.me
verified_at: 5260cf0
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
each genre's list. New Manga's authors, summary, genres and status are all in its list row, the
status only as an icon (`manga_opened` or `manga_closed`) in the title's style.

Every chapter key ends in `/pg-1/`, as all 714 chapter links in the saved pages do, so an opened
link is given that ending as well.
