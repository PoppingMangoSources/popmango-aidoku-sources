---
title: Cyrisia (en.cyrisia)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.cyrisia/src/lib.rs
  - code: sources/en.cyrisia/src/home.rs
  - code: sources/en.cyrisia/src/models.rs
  - code: sources/en.cyrisia/src/helpers.rs
  - code: sources/en.cyrisia/src/epub.rs
  - code: sources/en.cyrisia/src/markdown.rs
  - code: sources/en.cyrisia/src/auth.rs
  - code: sources/en.cyrisia/src/settings.rs
  - code: sources/en.cyrisia/src/test.rs
  - ext: https://cyrisia.com
verified_at: 67c6a1d
---

Comics, web novels and light novels (about 75,000 series) behind a JSON API, with no bot protection.

## Search

The site has no search request. Its browser downloads the whole library and filters it, so the source
does too: `/api/bookshelf` (13 MB) holds the names, files and counts, and `/api/metadata-all` (7 MB)
the genres, tags and statuses. `load_library` keeps both until the app closes, and opening the home
page fetches them again.

> ⚠️ The app once answered every request for the library with an empty body (`EOF while parsing`) after a
> crash, most likely from its own network cache, since `/api/metadata-all` may be reused for 5 minutes.
> `helpers::list` asks again under another address when a body is empty.

Measured in the app's own Wasm3 engine on a server CPU: 1 second to load, 0.4 seconds a search,
67 MB of memory. A phone is slower.

The shelf is in order of popularity. The sorts are stable so that ties keep it. A search puts an exact
name first, then a name starting with the query, one containing it, and last a matching genre. The
site also forgives typing mistakes, which the source does not.

- Genres and tags are static lists with the site's own exclusion. A label in both lists shows under
  genres only, and capitals never matter. `live_filter_options_match_the_site` fails on a new label.
- Series tagged Loli or Shota are left out of everything (`BLOCKED`, 26 of 75,008), and so are those
  labels. Every other genre stays.
- Searching for the MTL tag overrides Hide MTL.

## Home

> ⚠️ The recent feed counts what was added and names no chapter, so Latest Updates rows read
> "+5 Chapters" with the time, as the site's own rows do. The owner asked for that layout. If review
> objects to `MangaChapterList` without a chapter, the fallback is a `Scroller`.

## Details and chapters

Details use `/api/account/catalog/series/NAME`, because the series page drops the synopsis's line
breaks and has no status. Chapters come from the series page: `#ch-data` JSON for comics and web
novels, `#vol-list` for light novels. A series name is its only id, so it is the key.

`parse_volume_label` reads a light novel's file name, checked over all 5,762 of them. Names differ from the
series in capitals, quotes, spaces and punctuation ("Re-ZERO" in "ReZero"), so only letters are compared.

> ⚠️ The site sorts volumes by file name, which puts "Vol 29" before "Volume 01". `sort_volumes` orders
> them by number, each part of a series by itself (Bookworm restarts at 1 in every part), then the extras.

> ⚠️ A whole volume as one chapter crashes the app's Scroll reader, which draws all of it at once (389
> screens, 3.7 GB). Each volume is listed as the chapters in its own contents list instead: one request
> per volume for the file list and one or two for the contents, in two parallel batches (3.6 seconds for
> Mushoku Tensei's 29 volumes). Chapters over `CHAPTER_SIZE` are cut between paragraphs into parts.

> ⚠️ Chapter keys hold the pages they cover and the part (`FILE.epub#5-6-1-1`), so changing
> `CHAPTER_SIZE` or what `reading_order` leaves out changes keys and loses reading progress.

Chapters have no volume or chapter number, because the app skips those that share a volume without a
chapter number. The price is that trackers don't count volumes. Covers, title pages, copyright pages and
contents lists are left out.

## Reading

> ⚠️ The comic API answers `auth_required` unless `Referer` is that chapter's own reader page. The site's
> root as the referer, or cookies alone, is refused. It has nothing to do with being signed in.

Most comics come with outside image addresses, which need no header. The rest are served by
`/api/comic/page`, which needs the same `Referer`, so it travels in the page context.

> ⚠️ A volume is 8 to 37 MB, nearly all pictures. `epub.rs` asks for the last 24 KB (the file list, or
> 128 KB when that falls short), then only the stretches holding text, about 100 to 300 KB. A server that ignores `Range` still works,
> since `Part` reads `Content-Range` to learn where it starts.

> ⚠️ An EPUB page's empty `<title/>` makes an HTML parser take the whole page as the title, so parsing
> starts at `<body`.

Publishers make headings and drop caps bold with inline styles or stylesheet classes more often than with
tags, so `markdown.rs` reads both.

Illustrations inside the text are left out. The app can't show them there: they have no address of their
own, and its text reader doesn't draw `data:` images. Each chapter
with pictures is followed by one that shows them, "TITLE - Illustrations" (`showIllustrations`, on by
default, under Experimental). Pictures on skipped pages, such as an unlisted color insert or title page,
join the next chapter's, without the cover. Pictures under 20 KB are logos and scene breaks and are left
out, and so are J-Novel Club's larger logo and the small cover on Yen Press's "Welcome" page. Sections that are only pictures, such as color inserts, open as
image pages and get no second chapter.

To place them the chapter list downloads each volume's text (about 200 KB) with its contents, in the same
requests. For Mushoku Tensei's 29 volumes that took as long as without it. With the switch off, or with
Whole Volumes on, the text isn't downloaded.

> ⚠️ A page can hold its picture as `<image xlink:href>` in an SVG, which the test runner's parser can't
> read. `Book::pictures` looks through the tags as text instead, which also spares parsing a whole series.

`FRONT_MATTER` names the sections that get no chapter: contents, copyright, and the publishers' sign-up and
welcome pages. In 2,076 volumes read on 2027-01-02 "Welcome" was always such a page, while "Begin Reading" was
sometimes the story, so that one stays.

> ⚠️ Some Yen Press books draw the chapter's title as a picture of 30 to 140 KB, the size of a real
> illustration in others, so a chapter there can have an Illustrations chapter with only that.

Picture pages download only when shown: each asks for its own stretch of the book by `Range`, and
`PageImageProcessor` unpacks it.

> ⚠️ The app caches page pictures by address alone, and every picture of a volume shares one address. Each
> page adds `?picture=START`, which the site ignores, so they don't all show the first one.

Whole Volumes (off by default, beside that switch) lists a light novel's volumes as one chapter each, with
one Illustrations chapter for all its pictures after it (`FILE.epub#illustrations`, which was every
volume's key before version 5 and still opens). Its note warns about the Scroll reader.

## Sign-in

`/api/account/csrf` gives a token and a cookie, and the login needs both. The app keeps the cookies
itself. Nothing tested so far needs an account.

> ⚠️ The test runner has no cookie jar, so a login there always answers `csrf_required`.

Not checked in the app yet: the split chapters in both text reader styles, the picture pages, a
successful sign-in and the dates on Latest Updates.
