---
title: VyManga (en.vymanga)
type: subsystem
created: 2026-11-17
updated: 2026-12-21
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/src/settings.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/res/settings.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/res/source.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/3d45597cba88c07fcf190e2a9fc6bc51188c75ae/sources/en.vymanga/scripts/update_genres.py
  - ext: https://mangavyvy.com/search
  - ext: https://github.com/keiyoushi/extensions-source/commit/b544f722c4898b8819bcdf33c584a07152c357f4
verified_at: 9d5440d
---

VyManga (`mangavyvy.com`, mirror `mangavyvy.net`) is server-rendered HTML with no API and no
theme template. The sandbox reaches it with plain requests, so everything below was probed
live and the source's live tests run. Both hosts serve the same pages; the reader picks one
through the app's base url select (`urls` in `source.json`). It merged upstream as #913 on
2026-11-21. In December 2026 the site moved to a new design ("v2"), which broke every
selector; the fix (fork v17) restored the crate on `main` from upstream's copy plus the last
fork tests ([[archives]]), merged upstream as #996, and the crate moved to `merged-sources`.

> ⚠️ The v2 pages are served with or without a `design=v2` cookie, and the old markup
> (`.comic-item`, `.slick-detail`, `.pre-title`) is gone even behind the "Switch to classic
> design" link, so the source sends no cookie and reads v2 only.

## Pages

| Use | Request | Notes |
|---|---|---|
| Search, listings, two home rows | `GET /search` | 36 cards a page in `.comic-card > a`; `[rel=next]` is the next-page signal; an empty query stops paging at 277 pages |
| Popular Manga | `GET /` | 16 slides in `article.hero-slide` |
| Series and chapters | `GET /manga/<slug>` | 404 for an unknown slug; the chapter list (`.list-group`) is outside `.div-manga` |
| Reader | the chapter's link | redirects through a rotating host; images are still `.carousel-item > img[data-src]` |

A card links `/manga/<slug>` (relative), with the title in `h3`, the cover in `img.v2-cover`
(`src` for the first few, `data-src` under a placeholder after) and `.cover-adult` on adult
covers. Its `p` is the latest chapter and stays off the card.

## Series page

`.div-manga` holds `h1` (title), `img.manga-cover-main`, `.v2-hero-head` (rating with votes,
views, followers and the status badge) and a `dl` of `Authors`, `Artists`, `Genres` and
`Your vote`, each `dt` followed by a `dd` of links. An unknown credit prints `--` as plain text,
not a link, so it never reaches the credits. Credits keep the site's order without repeats;
genres, on the page and on a home slide, are sorted alphabetically without repeats. A series is
Completed or Ongoing, nothing else.

> ⚠️ `Element::next()` gave no `dd` in `aidoku-test-runner` once whitespace sat between `</dt>`
> and `<dd>`, while a fixture without it passed. `parse_manga` pairs `dt` and `dd` by
> position instead.

> ⚠️ The page has no adult marker on its own cover any more: every `cover-adult` on it belongs
> to the same-author tray. Ratings come from genres alone: Erotica, Pornographic, R-18 or Smut
> is NSFW, Ecchi or Mature Suggestive. The source is rated 2 (the owner's call); Excluded
> Genres stands in for an adult switch the site doesn't have.

## Search parameters

Probed one at a time; a missing parameter is the site's default.

| Parameter | Values | Result |
|---|---|---|
| `q`, `search_po` | text; `0` contain, `1` begin, `2` end | v2 honours the match: "love" begins with 27 pages, ends with 32 |
| `check_search_desc` | `1` | also matches descriptions |
| `author`, `author_po` | text; `0` contain, `1` begin, `2` end | all three positions change the results |
| `completed` | `2` all, `1` completed, `0` ongoing | |
| `has_chapter` | `0` | includes series without chapters: "love" has 163 pages without it, 182 with it; absent and `1` agree |
| `sort` | `viewed`, `scored`, `created_at`, `updated_at` | the form ticks `updated_at`; the source keeps `viewed` first |
| `sort_type` | `desc` (default), `asc` | |
| `genre[]`, `exclude_genre[]` | the whole `data-value`, such as `Action-1-action` | |
| `page` | from 1 | |

> ⚠️ The form sends `has_chapter=0` from a hidden input and then `1` from a checkbox ticked by
> default. The app never sends an unticked check, so the filter is the opposite box, "Include
> series without chapters", sending `0` when ticked.

> ⚠️ Earlier notes said `search_po` changed nothing; that was the old design. The source now
> has it as Title Match.

> ⚠️ A genre both included and excluded answers nothing, so `search_url` drops a genre from
> the exclusions when the search includes it. That is also how a search overrides the
> Excluded Genres setting.

> ⚠️ `filters.json` and `settings.json` hold the same 226 genres, written together by
> `sources/en.vymanga/scripts/update_genres.py` from the search page's
> `.checkbox-genre[data-value]`; `review_genre_lists_match` fails when they differ. The ids
> stay exactly as the form sends them, line breaks included.

> ⚠️ Some genre labels carry line breaks (`Shounen\nType`, `MONSTERS\nACTION`), which the
> app's filter grid drew as tall chips floating over the next row. The script collapses
> whitespace in the names and title cases the ones the site gives all in lowercase or all in
> capitals (keeping acronyms such as BL, NTR and OEL), as the merged Keyoapp capture does.

> ⚠️ The search matches a genre by the slug after its last hyphen, so two ids with one slug
> return the same series (`Adventure\n'` and `Adventure`, `Official Colored` and
> `Full Colored`); the script keeps the first. Fourteen genres the form lists (`3D`, `AI`,
> `Demon`, `ladies` among them) return nothing even with series without chapters included,
> so the script probes each genre and leaves those out.

## Chapters

Each chapter is `a.list-chapter` with an optional `.v2-ch-vol` ("Vol.15"), `.v2-ch-name`
(`<b>Chapter 136</b>: Hometown Song`, or a bare `<b>Extra</b>`), `.v2-ch-date` and, on some
series, `title="Uploaded by <name>"`, read as the scanlator.

> ⚠️ A chapter's link is encrypted anew on every load and expires within hours, and the
> `id="chapter-<n>"` attributes repeat (`chapter-0`, `chapter-false`, two `chapter-74` on
> Ennead). The key is the volume and name joined ("Vol.15 Chapter 136: Hometown Song"), with
> `#2`, `#3` counted from the oldest when a name repeats. `get_page_list` reads the series page
> again and follows the fresh link for that key.

> ⚠️ v2 renamed many chapters: "Chapter 212 : Ch 212 : S2 Finale" is now "Chapter 212: S2
> Finale", and Oishinbo's "Fifth Course" volumes became "Fifth Flight … (Part One)". Those keys
> changed with the site. Volume chapters whose text didn't change ("Vol.15 Chapter 136:
> Hometown Song") keep their old key because the volume is joined back on.

> ⚠️ Four genre ids carry the site's raw whitespace (`Adventure\n'`, `MONSTERS\nACTION`,
> `Shounen\nType`, `Sci-fi  Shounen`), while a slide's genre text is normalised. The Popular
> Manga filter compares names word by word; an exact comparison never hid those genres.

Dates print as "Dec 09, 2025", or "N hours ago" and "N minutes ago" for the last day.

> ⚠️ The runner parses no date-only format, so the absolute dates are only checked in the app.

## Home

Three sections, as on the site: Popular Manga, Latest Update and New Release.

Popular Manga is a `BigScroller` from the home page's slides. A slide has the cover link, the
title (`p > a`), an alternative title, a `ul` of rating ("7.78/10 (12,478)", the count being
votes), views, the status badge and authors, the genres (`ul + div > span`) and `.v2-desc`.
Tags are a `★ 7.78` rating pill (left out at 0 votes), a `18,634,033 views` pill, then the
genres; ratings and viewer come from the genres before the pills go on. The status goes into
`manga.status`, which `HomeBigScrollerView` doesn't draw (kkantan on #948 wants it there, not
in the tags).

> ⚠️ A slide joins authors with ",  " (comma, two spaces) while one name can hold ", "
> ("Kariya, Tetsu"). `text()` collapses the two spaces, so the source splits
> `untrimmed_text()` on the two-space joiner.

Latest Update and New Release are the first page of the search sorted by `updated_at` and
`created_at`, so the Excluded Genres setting applies to them on the server. The home page's
own New Release row also lists series without chapters (first was "10 Years"), which the
search leaves out even with `has_chapter=0`. The slides are filtered by genre name, read from
the id's first part.

## Icon

The site's logo is `icon-green.png` on its image host, 60px, and no larger copy exists on
either mirror or on vymanga.site. The icon is that logo scaled to 88px on white.

> ⚠️ `icon.png` beside it is 256px but is an older, different mark. It shipped for one version
> and the owner rejected it; a larger file is not the site's logo just because it is larger.
