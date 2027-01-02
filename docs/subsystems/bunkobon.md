---
title: Bunkobon (multi.bunkobon)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/multi.bunkobon/src/lib.rs
  - code: sources/multi.bunkobon/src/home.rs
  - code: sources/multi.bunkobon/src/models.rs
  - code: sources/multi.bunkobon/src/helpers.rs
  - code: sources/multi.bunkobon/src/settings.rs
  - code: sources/multi.bunkobon/src/epub.rs
  - code: sources/multi.bunkobon/src/markdown.rs
  - code: sources/multi.bunkobon/src/test.rs
  - ext: https://bunkobon.moe/api/documentation
verified_at: 67c6a1d
---

About 10,900 light novels behind a documented read-only JSON API, which the owner lets anyone use within its
limits. There are three categories: `en` official English, `ut` unofficial English and `jp` Japanese. A series
is keyed `ID/CATEGORY`, since each edition has its own title, volumes and text.

## Categories

The app's Languages setting decides between English and Japanese, and English Translations between official and
unofficial. The Category filter replaces both for its search. `/api/catalog` takes one `cat` or any number of
`exclude_cat`, so the source always excludes what isn't wanted, and sends nothing when that is everything.

The home page's classics are eight ids in the site's own script, looked up with one `metadata-batch` request in
the first category that is on. A series the category doesn't have comes back null and is left out.

> ⚠️ `ranobedbId` is a number for every series but "489-sh", a spin-off the site adds to another series. Reading
> it as a number would fail every list with that series in it.

## Volumes

> ⚠️ `/api/reader-epub` sends only whole books (12 MB for an illustrated one) and ignores `Range`. It allows
> five at once and then one every ten seconds, and answers 429 with `Retry-After` beyond that. So the chapter
> list can't read a volume's contents the way [[cyrisia]] does.

Every volume is listed as five parts and an Illustrations chapter without being opened. The parts are equal cuts
by the size of its pages, moved to the next paragraph, and the count is in the key (`BOOK/PART-COUNT`) so that
changing it later keeps old keys working. The last two volumes opened stay in memory, because the app
opens the next one while the pictures of the last are still loading.

> ⚠️ A picture has no address of its own, and giving it as an image froze the app with Upscale Images on (v1,
> owner's log). Each picture page has the address of the site's icon, and `process_page_image` swaps in the
> picture its context names.

Pages that belong to the publisher (copyright, contents, newsletter, welcome) are left out by file name.

Japanese books print readings above words. Plain hiragana ones are dropped, and the rest are kept in brackets
after the word, since those are often a different word.

## Dates

`c_release_date` is the Japanese release and `c_release_dates` has one for each language. The day is 00 or 99
when only the month is known. The test runner can't read a date without a time, so `release_day` is tested alone.
