---
title: Obsidian template against every kkantan row
type: operation
created: 2026-12-04
updated: 2026-12-04
sources:
  - code: templates/obsidian/src/imp.rs
  - code: templates/obsidian/src/home.rs
  - code: templates/obsidian/src/models.rs
  - code: templates/obsidian/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.kenscans/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/bbc09e058d9683095783d0cdc5dc4290af390d78/sources/en.renascans/src/lib.rs
  - code: .claude/skills/aidoku-source/references/standards.md
verified_at: a702a5b
---

# Obsidian template against every kkantan row

Each row of [standards.md](../../.claude/skills/aidoku-source/references/standards.md) that came
from kkantan's reviews (183, listed by `kkantan` or a PR number in the row or its section), checked
one at a time against `templates/obsidian`, `en.kenscans` and `en.renascans`. PASS means the code
already does what the row asks; FIXED means it did not until this check changed it;
OPEN means the evidence is missing; N/A means the row's situation does
not arise. Numbers follow `standards.md` order.

## What the check found

- **FIXED, row 97** ("The page list failed only when it was empty"): `chapter_urls` filtered out
  blank page links, so the reader skipped a page silently. It now fails the chapter. The same
  miss is now a `check-sources.py` note.
- **FIXED, row 112** (`push_encoded` for static values): the type and status ids went through
  the encoding `set`; they are filter ids from `filters.json`, so they now use `push_encoded`.
- **FIXED, row 100** (comments): the owner found comments that only restated the code; 19
  went. A 135-line Markdown converter taken from novel reading went too: the sites list a
  Novel type but serve no novels, and descriptions are plain `<p>` paragraphs.
- **FIXED, rows 116 and 117** (credit separators): `names()` split on `,` and `&`, chosen without
  a page of real credits. The owner's captures show `,` (`Chamua, Somko, Teava`,
  `Juicy Rinsy , Subing`) and `/` (`CHT / Yir`) and never `&`, so it now splits on `,` and `/`.
- **Found beside row 84** (dates): an unset `released_at` comes as year one and was shown as
  such; chapters now fall back to `created_at` (see [[obsidian]]).
- **FIXED on review, row 84** (`chrono::DateTime::parse_from_rfc3339`, "the built-in
  `parse_date` should be favored"): kept at first because the API mixes
  `2026-10-13T02:00:15.62998Z` and `2026-09-01T00:00:00Z`; kkantan asked again on #948, so
  `timestamp` now tries a fraction pattern, then one without, with `en_US_POSIX` and UTC, and
  chrono is gone (see [[obsidian]]).

## Rows

1. Madara's dark artwork on white: PASS, both icons are opaque 128px squares on the site's dark ground.
2. `language` on every chapter: PASS, no chapter sets it.
3. Latest feed ignoring a type setting: N/A, no type setting; the type filter is a filter.
4. Dynamic genres without `supportsTagSearch`: PASS, both set it and `imp.rs` has the `genre` select arm.
5. "Has Chapters" in the header: PASS, the chapter range and date fields set `hideFromHeader`.
6. `query.filter(|q| !q.is_empty())`: PASS, none.
7. Big scroller with only titles and covers: PASS, slides carry genres, status and type (Rena adds the synopsis); picks carry the synopsis.
8. Everything in `lib.rs`: PASS, split into `imp`, `home`, `models`, `helpers`, `rsc`, `markdown`, `settings`.
9. `fn into_manga(self)`: PASS, `From<Series>`, `From<SeriesDetails>`, `From<Pick>`; `into_chapter` and `into_latest` take arguments `From` cannot.
10. `AidokuError::message`, `.map_err` on `Request`: PASS, none.
11. `.string()` then `serde_json::from_str`: PASS, `get_json_owned`; `rsc.rs` reads script text, which has no response to decode.
12. Hand-written ISO parser: PASS, no hand parsing (see row 84).
13. HMAC in `JsContext`: N/A.
14. `Home` returning `Unimplemented`: PASS, it builds the home.
15. Neither-flag guard: PASS, none.
16. `query.as_deref().map(|q| !q.is_empty())`: PASS, none.
17. `!included.is_empty()` in a multi-select arm: PASS, the arm is unguarded; the per-list check stops an empty `exclude_genres=` when only includes are chosen.
18. `starts_with` then slicing: PASS, `strip_prefix`.
19. Status strings matched as-is: PASS, `status()` lowercases and trims.
20. Name to id map in Rust: PASS, ids live in `filters.json`; genres are sent by name, as the site does.
21. `canExclude` where the API can't exclude: PASS, `exclude_genres` comes from the site's own filter code.
22. A description that can be `""`: PASS, every description is filtered for emptiness.
23. Two code paths for query and no query: PASS, one `browse_query`.
24. Listings that are search options: PASS, no `source.json` listings; Latest Releases' see-all is the default sort.
25. `__NEXT_DATA__` beside an API: PASS, only Editor's Choice reads flight data and the API has no picks endpoint; the other rows come from the one home page request.
26. A known theme written from scratch: PASS, no upstream template matches; this is the template.
27. Rebrand under a new id: PASS, Ken keeps `en.kenscans` with `breakingChangeVersion` 2.
28. `Vec<Regex>` per call: N/A, no regex.
29. Pages dropped when a per-page key fails: FIXED with row 97.
30. A per-item cache on the source: PASS with a reason, the links expire every 30 minutes and the one-chapter cache saves a request per page.
31. `"HQ-now"`, `struct Theblank`: PASS, `KenScans`, `Renascans`.
32. No `minAppVersion`: PASS, 0.8.3.
33. Comments resolved without a change: N/A, nothing posted.
34. `rename_all = "camelCase"` on snake JSON: PASS, fields match the API's snake case.
35. `sort`/`order` the endpoint ignores: PASS, `sort` changes the order on the site; no `order` and `canAscend` false.
36. Sort built last, titled "Sort": PASS, first and untitled.
37. `hideNsfw` default with rating 1: N/A, no such setting.
38. Discover sections out of site order: PASS, the owner's order, held by `review_` home tests.
39. `.unwrap_or("")` chains: PASS, none.
40. A page limit ending with `break`: N/A.
41. Genre exclusion the site lacks: PASS, see row 21.
42. MKissa include-only: N/A.
43. Rated 17+ from Adult/Smut genres: PASS, rated per series by `content_rating()`; the source rating stays 0 because the captured `/api/v1/genres` lists offer Ecchi and Mature (Suggestive) but no Adult, Smut or Hentai.
44. Rated 0 with a Hentai genre: PASS, same evidence as row 43.
45. Comics and novels behind a setting: PASS, Novel is a type filter option; the sites serve no novels yet, so there is no novel reading.
46. `page_url_hd` dropped: N/A.
47. `requiresFalse` on a setting: N/A.
48. Slug lookup by searching the list: PASS, one details request.
49. `ImageScroller` width: N/A.
50. Banner with `LinkValue::Url`: PASS, every card links a `Manga`.
51. Newest chapters didn't load: PASS, chapters come from the details response in full.
52. "(empty chapter)" text: PASS, `bail!`.
53. Missing titles as `""`: PASS, a card without a title is dropped.
54. Rechecking the host in a deep link: PASS, only `strip_prefix(base_url)`.
55. Suffixed chapter ids truncated: PASS, numeric ids kept whole.
56. Helpers in `lib.rs`: PASS, `lib.rs` is wiring and parameter types.
57. A lost role: PASS, author and artist kept separately.
58. A listing repeating search: PASS, `get_manga_list` calls `get_search_manga_list`.
59. `unwrap_or("[]")`: PASS, none.
60. An empty `MangaPageResult` on error: PASS, errors propagate.
61. `.text()` then `.trim()`: PASS, `text()` is never trimmed again.
62. Patch versions: PASS, `0.4` and `1.0`.
63. A doc comment on page-list: PASS, one why comment on the renewal context.
64. `let mut manga = manga`: PASS, `mut manga` in the signature.
65. A hand percent encoder: PASS, `QueryParameters`.
66. A select used for sorting: PASS, a sort filter.
67. Genre select without `isGenre`: PASS, the genre multi-select sets `is_genre`.
68. `ids` repeating `options`: PASS, the ids are the lowercase values the site sends.
69. A metadata selector matching chapter badges: PASS, badge selectors run inside each slide only.
70. Adult switch off on a source rated 2: N/A.
71. Rewrite bundled with a template update: PASS, the template PR carries only its own consumers.
72. Dev dependencies removed: PASS, kept.
73. Genre rewrite dropped `isGenre`: PASS.
74. Items run together: PASS, blank lines between items.
75. `:has`/`:contains`: N/A.
76. A version raised in the wrong PR: PASS, each bump rides with its own change.
77. Hijala, Sana and Hive wiring: N/A.
78. `key(..).unwrap_or_default()`: PASS, a card without a slug is dropped.
79. Show Locked defaulting on: PASS, off.
80. A row title from nowhere: PASS, headings are the sites' own.
81. `.text()` then a trim filter: PASS, see row 61.
82. `isGenre` after `options`: N/A, filters built in Rust.
83. `mod` above `const`, no blank lines: PASS.
84. chrono instead of `parse_date`: FIXED on #948, two `parse_date` patterns (summary above).
85. Space indentation: PASS, rustfmt with hard tabs.
86. Banner sizes: N/A.
87. Stitched pages in the paged reader: PASS, only `manga` opens right to left; everything else is Webtoon.
88. Rewrite riding along: PASS, see row 71.
89. Cropped banner slides: PASS, slides are covers in a `BigScroller`.
90. Lowercase home tags: PASS, `tag_name()` capitalises lowercase names.
91. Listing names: N/A.
92. Reviewer commit missing on main: N/A.
93. Cleared selection falling back: N/A, no multi-select setting.
94. A title dropped for containing the number: PASS, `chapter_title()` drops only a title that is the number.
95. Home swallowing every error: PASS, rows that load still show and the real error is returned when none do.
96. `From<Title>` with a required name: PASS, no null title in any capture; a card without one is dropped.
97. Page list failing only when empty: FIXED, a blank link now fails the chapter.
98. Authors and tags passed through: PASS, deduplicated in site order.
99. Excluded scanlator in `lib.rs`: N/A.
100. Seven comments: FIXED, the owner found comments that restated the code; 19 went, and the rest say why.
101. `pub` on unused fields: PASS, only fields read in other modules are `pub`.
102. `.iter()` over an owned `Vec`: PASS, owned values are consumed.
103. Several groups per chapter: N/A.
104. Filters read on a path that ignores them: PASS, search and filters go to the same endpoint the site's own browse page uses.
105. `query.trim()`: PASS, the query is sent as typed; only the pasted-link check trims.
106. `attr(..).unwrap_or_default()`: PASS, none.
107. Rounded icon corners: PASS, square.
108. A site status mapped to nothing: PASS, every status the API returns has an arm.
109. Relative dates: N/A.
110. `trim()` in a helper fed `text()`: PASS, `status()` also reads API strings.
111. `reverse()` before `into_iter()`: PASS, `.into_iter().rev()`.
112. `push` for static values: FIXED, type and status ids use `push_encoded`.
113. Unwrap then rewrap `query`: PASS, `if query.is_some() { qs.push("q", query) }`.
114. `breakingChangeVersion` dropped: PASS, kept.
115. Chapter count as two texts: PASS, a range.
116. Authors joined by `/`: FIXED, it is a separator on these sites (`CHT / Yir`); the first check called it PASS without real credits.
117. Comma split credits: FIXED, see the summary.
118. `urls` beside `url`: PASS, none.
119. A local offset: N/A.
120. `escape_markdown` on descriptions: PASS, descriptions are HTML paragraphs read as plain text; the Markdown converter copied from novel reading is gone.
121. An unreliable site: N/A.
122. `?w=` on a CDN path: N/A.
123. `sort()` before `dedup()`: PASS, `sort_unstable_by_key`.
124. Completed from a catalogue badge: PASS, slide badges come from the same record as details.
125. Owned parameters only read: PASS, `filters` and `latest` are consumed; `tags` borrows.
126. `url` on a home chapter: PASS, none.
127. `for` loop push with `continue`: PASS, the two remaining loops keep the site's order while deduplicating.
128. `parse_date` on a `Z` timestamp: PASS, `parse_date_with_options` with `en_US_POSIX` and UTC, `XXX` for the zone.
129. A long settings footer: PASS, none.
130. Bumps on a no-op update: PASS.
131. `BigScroller` with only cover, title and genres: PASS, both sites show the featured hero themselves and the owner asked for it; picks carry synopses.
132. `Listing` name `unwrap_or_default`: PASS.
133. Same-group uploads: N/A.
134. A single-function `helpers.rs`: PASS, it holds the shared helpers.
135. Duplicated flight scanning: PASS, only `rsc.rs` reads flight data.
136. Consumer sorting in the template: PASS, consumers pass only parameters.
137. URL parameters narrowing a cookie: N/A.
138. Hero slides without images: PASS, `cover()` falls back to `<noscript>`.
139. Mistagged manhwa as manga: OPEN in the app, the API's type decides the reader.
140. A home row showing only a number: PASS, the chapter carries the number and links by id.
141. An empty select value overwriting: PASS, `if !value.is_empty()` on the select arm.
142. Streamed content outside `<main>`: PASS, picks are read from every flight chunk.
143. Genre taps needing a request: PASS, the tag search sends the genre name.
144. Period not starting at the first option: N/A.
145. Full `From<Series>` for listings: PASS, listing cards carry key, title, cover, status and rating only.
146. `Some(name.into()).filter(..)`: PASS, none.
147. Transforming a timestamp first: PASS, parsed as given.
148. Adult toggle clearing NSFW: N/A.
149. A linear `contains` per tag: PASS with a reason, `tags()` sorts and dedups; the genre filter and credits check linearly to keep the site's order.
150. Comment on unset `language`: PASS, none.
151. NSFW or Safe only: PASS, three levels from tags; Safe is the sites' default.
152. A hidden non-empty `qs` precondition: PASS, `limit` and `offset` are always first.
153. `_ => {}` in HTML to Markdown: PASS, unknown elements recurse.
154. Host and scheme allow-lists in deep links: PASS, none.
155. Per-column `copy_image`: N/A.
156. Chapters fetched per result: PASS, `min_chapters` and `max_chapters` go to the API.
157. A version bumped by more than one: PASS, `bump.sh` raises by one.
158. Tests inline in `lib.rs`: PASS, `src/test.rs`.
159. Legacy keys unchecked: PASS, Ken's legacy keys break, so `breakingChangeVersion` 2.
160. `into_minimal_manga` in an update: PASS, the update copies full details.
161. A hand `parse_timestamp`: PASS, removed in this template's review.
162. Clone before overwrite: PASS, `core::mem::take` for latest chapters.
163. `split_once` on a title character: N/A.
164. HTML scraping beside an API: PASS, see row 25.
165. A redirected site url: PASS, both urls are the live origins.
166. Sibling template versions: PASS, both consumers bump with every template change.
167. A source written standalone to avoid a hook: PASS, both are consumers.
168. Home built per source or generic: PASS, generic rows with per-site selectors.
169. A `#lock` key suffix: PASS, keys are ids; `locked` is a field.
170. A trailing-slash child key: PASS, keys are bare slugs.
171. A version raised without a fix: PASS.
172. An unrelated edit in the PR: PASS.
173. A redirect wall without an error: PASS, a non-2xx response errors with its status.
174. Locked chapters not marked: PASS, `is_locked` sets `locked` and hides them unless Show Locked is on.
175. Author search not working: PASS, no author search is declared.
176. `strip_prefix_or_self` on a key: PASS, `strip_prefix(..)?`.
177. Rewriting `manga.key` in an update: PASS, the key is never changed.
178. A match arm the previous one catches: PASS, none.
179. Cloning a borrowed label: PASS, none.
180. A locked check at the top of `get_page_list`: PASS, none; the API's empty page list errors.
181. The home row skipping locked chapters with Show Locked on: PASS, `into_latest(show_locked)`.
182. Cloning where a borrow works: PASS, `url_path` returns `&str`.
183. `language` on a home chapter: PASS, none.
