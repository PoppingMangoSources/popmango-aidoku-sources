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
  - code: sources/en.cyrisia/src/auth.rs
  - code: sources/en.cyrisia/src/test.rs
  - ext: https://cyrisia.com
verified_at: a1f65bc
---

Comics, web novels and light novels (about 75,000 series) behind a JSON API, with no bot protection.

## Search

The site has no search request. Its browser downloads the whole library and filters it, so the source
does too: `/api/bookshelf` (13 MB) holds the names, files and counts, and `/api/metadata-all` (7 MB)
the genres, tags and statuses. `load_library` keeps both until the app closes, and opening the home
page fetches them again.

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

`volume_label` reads a light novel's file name, checked over all 5,762 of them. Names differ from the
series in capitals, quotes and punctuation, so they are compared folded.

## Reading

> ⚠️ The comic API answers `auth_required` unless `Referer` is that chapter's own reader page. The site's
> root as the referer, or cookies alone, is refused. It has nothing to do with being signed in.

Most comics come with outside image addresses, which need no header. The rest are served by
`/api/comic/page`, which needs the same `Referer`, so it travels in the page context.

> ⚠️ A volume is 8 to 37 MB, nearly all pictures. `epub.rs` asks for the last 128 KB (the file list),
> then only the stretches holding text, about 100 to 300 KB. A server that ignores `Range` still works,
> since `Part` reads `Content-Range` to learn where it starts.

> ⚠️ An EPUB page's empty `<title/>` makes an HTML parser take the whole page as the title, so parsing
> starts at `<body`.

Illustrations are left out at the owner's request. The app can't show them inside the text: they have
no address of their own, and its text reader doesn't draw `data:` images. They could be a separate
chapter of image pages unpacked from the same file, at several MB a volume.

## Sign-in

`/api/account/csrf` gives a token and a cookie, and the login needs both. The app keeps the cookies
itself. Nothing tested so far needs an account.

> ⚠️ The test runner has no cookie jar, so a login there always answers `csrf_required`.

Not checked in the app yet: a successful sign-in, the dates on Latest Updates, and how fast a phone
loads the library.
