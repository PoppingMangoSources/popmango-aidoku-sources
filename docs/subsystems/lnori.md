---
title: LNori (en.lnori)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.lnori/src/lib.rs
  - code: sources/en.lnori/src/helpers.rs
  - code: sources/en.lnori/src/home.rs
  - code: sources/en.lnori/src/markdown.rs
  - code: sources/en.lnori/src/models.rs
  - code: sources/en.lnori/src/test.rs
  - ext: https://lnori.com
verified_at: d3b3f3a
---

Light novels from plain server HTML, with no API and no protection in the way.

## Search

`/library` is the whole catalogue on one page (about 240 KB compressed), which the site filters in the
browser. `load_library` keeps it until the app closes. A query matches the title or author, every
chosen genre has to match, and the site has no exclusion, so `canExclude` is false.

> ⚠️ `/library/search?q=` is linked from the site and answers 404.

The page is already in order of relevance, which is also the order of Popular Novels on the home page,
so that row's listing is an empty search. Ties keep that order, so the other sorts are stable.
A series without a year has 9999 there, which the source leaves out of the Year filter.
`live_filter_options_match_the_site` fails when the site adds a genre or year.

## Series and volumes

> ⚠️ Both addresses need the slug: `/series/2405` and a wrong slug are 404s, so keys are `id/slug`.

Volumes are the chapters. A table of contents is only on each volume's own page, so splitting volumes
would cost a request for each. `volume_label` reads the three ways the site names them.

> ⚠️ A sequel restarts at Volume 1 under the same label (Classroom of the Elite Year 2, and SS, SP and
> SH volumes). Only the slug tells them apart, so `volumes` titles them from it when a number repeats.

The site gives no status and no dates.

## Reading

> ⚠️ The app opens its text reader only for a chapter that is a single text page, so a volume is one
> page of Markdown. An image page beside it would open the comic reader, which cuts long text off.

Illustrations are Markdown images inside the text, as the merged Chinese novel sources have them. The
scrolling text reader draws them; the paged one skips pictures from the network.

> ⚠️ Each chapter starts with an `h2.chapter-title` the site adds and hides, since the book prints its own
> heading. The converter skips only the added one, a direct child of `.chapter`.

> ⚠️ A whole volume of this length crashed the app's Scroll reader on another source, which draws all of a
> chapter at once. The same is likely here until volumes are split; the Paged style is not affected.

Not checked in the app yet: how fast a whole volume (about 400 KB of text) opens.
