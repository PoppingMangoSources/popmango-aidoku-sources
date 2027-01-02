---
title: HeanCMS template (en.wetriedtls, en.luacomic, en.omegascans)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: templates/heancms
  - code: sources/en.luacomic
  - code: sources/en.omegascans
  - ext: https://github.com/Aidoku-Community/sources/pull/824
  - ext: https://luacomic.org
  - ext: https://omegascans.org
verified_at: 53f3d28
---

The JSON API behind HeanCMS sites (`api.<site>`). The template replaces a closed upstream submission with
the same name, whose review asked for the sources to come with it, tag search, `None` for an empty
description and `canExclude: false` where exclusion does nothing. We Tried TLs has its own page for what
only it does: [[wetriedtls]].

## What a source gives

`Params` names the two hosts, the sorts in the order of the sort filter, the home rows, whether covers go
through the site's resizer, a fixed rating, and the tags that mark an adult series. Filters are sent by
their own id (`series_type`, `status`, `year_from,year_to`), and every multi-select joins one `tags_ids`
list, so a new filter needs no code.

Genres and tags are static lists. `templates/heancms/scripts/update_tags.py` writes them from `/tags`. Two options matter:

- `--series` for Omega Scans, whose `/tags` leaves most of its 49 tags out, so every series is read.
- `--saved` for Lua Comic, which answers scripts with a Cloudflare page. Save `/tags` from a browser first.
  Tags on fewer than four series are left out, so R-18 stays in.

## Home

A row's feed is an API path or a section of the site's own home page, which answers its data alone when
asked with `RSC: 1`. Rows that share an answer share the request: Lua Comic's nine rows take two.

A consumer writes each row as one call, such as `Row::scroller("Top New", Api("/rankings#/new"))`: the part
after `#` is where in the answer the series are, and `.opens("latest")` links the row to a listing.

> ⚠️ A text row of that data ends after its byte length, with no newline before the next row. `rsc.rs`
> counts the bytes; splitting on lines loses the section after every long description.

> ⚠️ Section titles end in an emoji on some rows and two sections have no title, so rows match by the
> start of the title and by the lists they hold.

## Adult content

Lua Comic accepts an `adult` parameter and ignores it, and its lists carry no tags. With Show Adult
Content off, the source asks for the series tagged Adult, Smut or R-18 (8 on 2027-01-02) beside each
list and drops them. Searching for one of those tags shows them whatever the setting. Home fails rather
than show rows it could not check.

## Chapters and reader

`/chapter/all/<slug>` lists everything, and `price` above 0 marks a locked chapter. Omega Scans sends no
`index`, so the number is read from the name.

> ⚠️ Lua Comic sends a novel's text encrypted. The source opens the chapter in a hidden web view and reads
> what the site's reader draws (`#reader-container`). The reader waits for animation frames, which an
> off-screen view never gets, so a user script runs them on a timer. Needs app 0.8.4.

## Testing

Omega Scans and We Tried TLs are tested live. Cloudflare blocks the test runner on Lua Comic, so the
template's `review_` tests read a page shaped like its home, and its real answers were decoded once by hand.

Not checked in the app yet: anything on Lua Comic, above all its novel text, and banner sizes.

> ⚠️ Omega Scans replaces a legacy source at v3 with the same series and chapter slugs, so its first
> version is 4 here and upstream, with no `breakingChangeVersion`.
