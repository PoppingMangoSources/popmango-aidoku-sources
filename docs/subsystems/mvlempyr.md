---
title: MVLEMPYR (en.mvlempyr)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.mvlempyr/src/lib.rs
  - code: sources/en.mvlempyr/src/helpers.rs
  - code: sources/en.mvlempyr/src/home.rs
  - code: sources/en.mvlempyr/src/models.rs
  - code: sources/en.mvlempyr/src/search.rs
  - code: sources/en.mvlempyr/src/test.rs
  - ext: https://www.mvlempyr.io
verified_at: 4e3c965
---

Novels from a WordPress API on another host (`API_URL`), with the site itself read only for home.

## Search

> ⚠️ There is no search endpoint. The site loads its whole catalogue and filters it in the browser,
> so the source does too: pages of 10,000, kept in a `RefCell` until the app closes. That is about
> 6.5 MB compressed, paid only once something is searched, filtered or opened from a listing that
> needs it. An empty search uses the server's own pages instead.

The sorts are the site's. Ties stay newest first, so `sort_novels` needs a stable sort. Average Rating
is the average times `log10(reviews + 1)`, as the site's search page works it out. Author and Exclude
Author take several names, separated by commas.

> ⚠️ The API ignores `search` and `_fields`, so the catalogue can't be asked for in a lighter form.

> ⚠️ Novels added on the same day come in a different order than on the site's "New On Site". Matching it
> needs the whole catalogue just to browse, so it was left.

## Chapters

A novel's chapters carry a tag whose id is `7^code mod 1999999997`, which saves a lookup.
`chapter_posts` reads the page count from `x-wp-totalpages` and fetches the rest at once.

> ⚠️ The updates feed names a novel without its slug. `name_to_key` derives it, and about 1.5% of
> names don't follow; those fall back to the catalogue when opened.

## Home

Two requests: the site's home page, and the newest chapters. Top Rated, Most Reviewed, Popular,
Trending and Recommended are sorts or rows rather than listings; the last three used to be lists in
orders the source made up.

Chapter text is plain, so `escape_markdown` applies, and `paragraphs` splits on `<br>` as well.

Not checked in the app yet: chapter dates, and how fast the catalogue loads on a phone.
