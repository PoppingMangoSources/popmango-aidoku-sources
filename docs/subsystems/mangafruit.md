---
title: The mangafruit template (MangaBerri, MangaCherri, MangaMikan)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: templates/mangafruit/src/lib.rs
  - code: templates/mangafruit/src/imp.rs
  - code: templates/mangafruit/src/helpers.rs
  - code: templates/mangafruit/src/home.rs
  - code: templates/mangafruit/src/test.rs
  - code: sources/en.mangaberri/src/lib.rs
  - code: sources/en.mangacherri/src/lib.rs
  - code: sources/en.mangamikan/src/lib.rs
verified_at: 4e3c965
---

Three English sites on one engine with different skins. The name comes from all three being called
after fruit, and no source crate has it. It is ours and not upstream yet.

All three share `/browse`, `/title/{series}`, `/read/...`, `img[data-page]` pages and card markup
close enough for one set of selectors. What differs is in `Params`: the home path, the rows, whether
there is a big row and what fills it (`Featured`), and `series_in_reader`.

> ⚠️ MangaBerri's reader link is `read/{series}/{chapter}`; the other two are `read/{chapter}`. A
> pasted chapter link on those names no series, so the deep link opens the reader page to find it.

> ⚠️ Each site has its own default order for an unsorted list, so the first entry of `SORTS` is always
> sent. It must match the first option in that source's `filters.json`.

A home row is found by the heading the site prints (`Row::heading`) and shown under `Row::title`.
MangaMikan's big scroller needs no extra request: its slides already carry cover, status, genres,
summary and chapter count.

MangaBerri's big row is Most Read, from `/browse?sort=popular`, because the owner prefers it to the
site's one spotlight series. It takes one extra request for all 24, whose cards give the cover, status,
main genre and chapter count but no summary. Home still shows the rows of whichever page loaded.

> ⚠️ This page used to say the old Most Read row made a request for each title. It never did, and the
> row had been dropped on that mistake. Read the old code before giving a reason to drop something.

Chapter names cover `Chapter 117 END`, `Volume 3` and `Chapter 5 RAW`; a RAW chapter shows RAW as its
group.

Not checked in the app yet.
