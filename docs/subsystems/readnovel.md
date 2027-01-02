---
title: ReadNovel (en.readnovel)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.readnovel
  - ext: https://readnovel.eu
verified_at: 95730eb
---

A Next.js site whose pages embed their data in `__NEXT_DATA__`. Home is one request with all four rows.

## Lists

`/browse` takes every filter, several values joined with commas and exclusions under `x` and the parameter's name.

> ⚠️ `/search/<query>` ignores filters and sort, so a typed search leaves them out.

The site offers "Hide novels I've read" only to accounts, and its "Not MTL" box changes nothing. Both are left out, as
are the "Loli", "Lolicon" and "Shota" tags.

## Chapters

The novel's page holds the first hundred chapters. The rest come from the site's data route
(`/_next/data/<build id>/novel/<slug>.json?page=N`), all pages at once; 33 together were answered. The build id
changes with each release of the site, so it is read from the page every time.
