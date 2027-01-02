---
title: LNori (en.lnori)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.lnori/src/lib.rs
  - code: sources/en.lnori/src/book.rs
  - code: sources/en.lnori/src/helpers.rs
  - code: sources/en.lnori/src/home.rs
  - code: sources/en.lnori/src/markdown.rs
  - code: sources/en.lnori/src/models.rs
  - code: sources/en.lnori/src/settings.rs
  - code: sources/en.lnori/src/test.rs
  - ext: https://lnori.com
verified_at: 67c6a1d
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

`parse_volume_label` reads the three ways the site names volumes. Each volume is listed as the chapters in its own
contents, which are only on its own page, so a chapter list costs one request per volume (about 150 KB
each, sent together). `book.rs` cuts the page as text and never parses a whole book to list it.

> ⚠️ A whole volume as one chapter crashed the app's Scroll reader on another source, which draws all of a
> chapter at once. Chapters over `CHAPTER_SIZE` are cut between paragraphs into parts, since some books
> list one entry for 300 KB of text.

> ⚠️ The contents can name the same place twice or out of order (4 of 60 books), so `sections` sorts by
> place and keeps the first name. Chapters have no numbers and name their volume, because the app skips
> chapters that share a volume without a chapter number, or a title with the one before.

Most books (39 of 43 sampled) list color inserts, maps and bonus art as entries of their own. `sections`
puts each at the start of the chapter after it, or at the end of the last chapter when none follows. An
entry named a comic or manga is something to read, so it stays a chapter.

Whole Volumes (off by default) lists the volumes as they are, with no request for each. Its note warns
about the Scroll reader. A chapter key without `#` opens the whole volume either way.

> ⚠️ A sequel restarts at Volume 1 under the same label (Classroom of the Elite Year 2, and SS, SP and
> SH volumes). Only the slug tells them apart, so `volumes` titles them from it when a number repeats.

The site gives no status and no dates.

## Reading

> ⚠️ The app opens its text reader only for a chapter that is a single text page, so a chapter is one
> page of Markdown. An image page beside it would open the comic reader, which cuts long text off.
> Only a comic inside a book opens there. The heading the site hides counts as text, so `is_pictures`
> skips it.

Illustrations are Markdown images inside the text, as the merged Chinese novel sources have them. The
scrolling text reader draws them; the paged one skips pictures from the network.

> ⚠️ Each chapter starts with an `h2.chapter-title` the site adds and hides, since the book prints its own
> heading. The converter skips only the added one, a direct child of `.chapter`.

Most bold and italic text is styled inline instead of tagged, which `markdown.rs` reads.

> ⚠️ The site empties a styled span that held only a space ("I" and "was" run together on its own page).
> In 72 books an empty styled span was never anything else, so the converter writes a space for it.

Not checked in the app yet: the joined pictures, a comic inside a book and a whole volume in the paged
style.
