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
verified_at: 0e3a3dc
---

Three English sites on one engine with different skins. The name comes from all three being called
after fruit, and no source crate has it. It is ours and not upstream yet.

All three share `/browse`, `/title/{series}`, `/read/...`, `img[data-page]` pages and card markup
close enough for one set of selectors. What differs is in `Params`: the home path, the rows, whether
there is a featured slide, and `series_in_reader`.

> ⚠️ MangaBerri's reader link is `read/{series}/{chapter}`; the other two are `read/{chapter}`. A
> pasted chapter link on those names no series, so the deep link opens the reader page to find it.

> ⚠️ Each site has its own default order for an unsorted list, so the first entry of `SORTS` is always
> sent. It must match the first option in that source's `filters.json`.

A home row is found by the heading the site prints (`Row::heading`) and shown under `Row::title`.
MangaMikan's big scroller needs no extra request: its slides already carry cover, status, genres,
summary and chapter count. MangaBerri has one spotlight series; its old "Most Read" big scroller of
24 titles made a request for each and is gone.

Chapter names cover `Chapter 117 END`, `Volume 3` and `Chapter 5 RAW`; a RAW chapter shows RAW as its
group.

Not checked in the app yet.
