# Work log

Append-only. Newest entries at the bottom.

---

## [2026-10-31] setup | docs/ wiki scaffolded

- Categories: concepts - architecture - subsystems - decisions - reference - operations - history
- Baseline commit: `07f5fdc`
- Created: `docs/{CLAUDE,index,log}.md`, `raw/`, 4 `.claude/commands/docs-*`,
  and `.claude/scripts/docs-lint.py`

- Started in grow mode: one page, [[mangak-template]], written from `templates/mangak` and
  `sources/en.mangak` after the #850 review round. `AGENTS.md` and `.agents/` were added to
  the code exclude list, since they mirror `CLAUDE.md` and `.claude/skills/`.

## [2026-10-31] add | operations/source-checks

- New page [[source-checks]] for `scripts/check-sources.py`, which the commit hook
  named as uncovered. Verified against `e9c39f5`.

## [2026-11-01] add | subsystems/flamecomics

- New page [[flamecomics]] after rewriting the source on the site's embedded data.
- [[source-checks]] re-verified at `a99bd93` (the new rules are described there).

## [2026-11-02] update | flamecomics, mangak-template

- `en.flamecomics` and `en.mangak` left `main` (last copies at `171e770`). Both pages now point
  at that commit and upstream; the review rules stay in the root `CLAUDE.md`.

## [2026-11-02] update | source-checks

- [[source-checks]] updated for owner-only unsigned commit metadata, automatic hook setup,
  repository checks before packaging and Stop-hook execution failures. Verified at `90f9d77`.

## [2026-11-06] add | subsystems/novelarchive

- New page [[novelarchive]] after reworking the source for the moved site and its library
  script: adult exclusions sent like the site, dynamic genres, the site's three home rows.

## [2026-11-09] update | shared agent docs workflows

- Added matching docs instruction files and four docs skills for both clients.
- Shared the docs linter under `scripts/`, retained Claude command wrappers, and extended sync drift checks.
- Added Codex hook configuration using the existing handlers, including patch input support.
- Updated [[source-checks]] with setup boundaries and regression coverage.

## [2026-11-09] review | Keyoapp template and consumers

- Compared all eleven template/consumer commits with main's rules and merged upstream implementations.
- Fixed series identity, pasted links, malformed catalogue handling, unavailable chapters and novel Markdown.
- Moved home parsing, reused SDK links and shortened comments; added template regression selection to CI and pre-push.
- Recorded the #872/#869/#865/#824/#666 review cross-checks and current live-site boundaries in [[keyoapp-template]].
- Updated [[source-checks]] and synchronized both clients' review instructions and references.

## [2026-11-09] fix | MangaThemesia child-theme consumers

- Added Madara's Novel filter, five-row Latest Comics paging and opt-in chapter deep links for all four consumers.
- Rejected blank card/banner titles and reused SDK banner links, with offline fixtures and live key-only reader checks.
- Updated [[mangathemesia-consumers]] and both clients' rules for the paging default and shared handlers, verified at `d49266c`.

## [2026-11-09] fix | Kaizen Scan content rating

- Set Kaizen Scan's source rating to 2 at the owner's request and updated its publication badge.
- Main publishes version 5; the upstream submission retains version 1 with the change folded into its source commit.

## [2026-11-09] fix | Keyoapp newly added row scope

- Reused the normal card conversion for internal and adjacent newly added grids, with a regression that rejects unrelated grids.
- Recorded Today for Trending and Month for Most Reviewed as separate owner-selected defaults in [[keyoapp-template]] and both instruction copies.
- Folded all submission template changes into its first commit while preserving the ten source commits and version 1 metadata.
- Code verified at `c1e1cbf`; Mist remains on its existing domain and parser.

## [2026-11-10] fix | Keyoapp HTTP diagnostics

- Added checked template requests and bounded failure diagnostics on main, verified at `2dd1cdc`.
- Added a separate loopback HTTP regression to Source tests and a calibrated parser guard.
- Verified all ten packages; eight live suites passed and Kaizen/Luna returned Cloudflare HTTP 403.
- Recorded the remaining device checks in [[keyoapp-template]]; inspected the open upstream submission without changing it.

## [2026-11-10] fix | HTTP checks for all live-tested sources

- Added MangaThemesia status checks for standard and child-theme request paths, preserving a missing deep link as no match.
- Shared the HTTP fixture runner between both live-tested templates and added a calibrated guard against unchecked response parsing.
- Bumped the eight affected consumers once; PR branches remain unchanged.
- Updated [[mangathemesia-consumers]] and [[keyoapp-template]], verified at `17c5faf`.

## 2026-11-10: Rage Scans review

Removed unavailable author search, scoped Rage author and artist parsing to metadata rows,
and added an optional viewer override for its mislabeled webtoons. Recorded why impossible
author queries did not justify the old filter and added loopback viewer regression coverage.

## 2026-11-10: Shared novel emphasis

Preserved bold and italic across novel paragraphs and line breaks using the merged reader
references, without an opt-in feature. Raised the app minimum for every template consumer,
updated dependent source versions, and changed Madara's icon background to its header color.

## 2026-11-10: MangaThemesia follow-up audit

Fixed adjacent nested emphasis markers and empty home keys, aligned Editor Picks title and
description handling, and shortened comments. Added deterministic coverage without changing
the shared default home or introducing dependencies.

## 2026-11-11

Resumed [[iken-template]] maintenance for the five upstream consumers. Updated pagination, keys, lock handling, home parsing and novel emphasis; retained fork-only regression coverage.

Added New Releases and Novels API rows to [[iken-template]], with compact cards, concurrent requests and deterministic partial-failure/order coverage. The submission keeps novel sections and formatted reading in a separate commit.

Synchronized checked-request helpers into the KeyoApp and Rage submission trees. Extended the HTTP regressions to include 522 and clarified route-specific site availability in [[source-checks]].

Set [[iken-template]] latest-release lists to five rows per page and popular ranked lists to three, with English/Spanish layout regressions preserving all cards.

Moved Mist Scans to its working `.org` V2 site and replaced V1 filters/tests in [[keyoapp-template]].

Restored real chapter numbers and release dates to the Iken latest row with one metadata batch, preserving pinned HTML order and existing page sizes. Checked Hive against the linked reference client and current API; the lowercase title comes from the site. See [[iken-template]].

Audited every production file on `fix-iken` against current guidance, attached snapshots and merged patterns. Removed the API fallback accessor and duplicate URL/slug allocations; expanded chapter overlap rejection and emphasis regressions. Recent reviewer evidence and remaining device checks are recorded in [[iken-template]].

Completed the follow-up [[iken-template]] audit against every review-table row and the historical and recent reviewer threads. Shared request headers/timeouts, consumed JSON responses, removed redundant sortedness scans and unused public model access, and covered dispatched HTTP/encoded chapter deep links with loopback regressions. The attached checker and branch script predate current exclusion, instruction-copy and submission rules.

The final Eternal default-catalogue probe contained explicitly adult content without an opt-in filter, so its catalogue rating is now 2. Per-title NSFW conversion already honored the response flag. All consumer suites passed; the existing unrelated NovelArchive documentation references remain a full-docs-lint limitation.

Restored Eternal's catalogue rating to 1 at the owner's request and separated its site-specific migration from shared Iken commits. Per-title NSFW handling stays unchanged. Published a new Eternal package version for the rating correction.

Promoted the Keyoapp and MangaThemesia review lessons into portable public-API contracts, static consumer guards and installed push/CI gates. Calibrated new guards against 169 merged sources, passed all 11 upstream contracts and confirmed five deliberately restored regressions fail. The automation matrix and remaining visual/live checks are in [[source-checks]].

Moved merged Raven Scans to `merged-sources` with its complete crate, tests and icon, verified against the shared template snapshot. Removed its main install card and updated the source count to 22; kept its review guidance and pinned history references in [[mangathemesia-consumers]].

Compared every Scythe source line and introduced template line with current merged consumers and base64 decoders. Removed the extra decoded-buffer alias and the fork consumer's unused dependency, preserved inherited template code, and added cached/invalid-reader regressions. The convention mapping and rebase trap are recorded in [[mangathemesia-consumers]].


## 2026-11-12: current Iken consumers and Eternal migration

Restored the current-site Eternal parser, canonical paths, original logo and catalogue rating 2. Added Hijala and Sana as small Iken consumers with verified controls and official icons. Latest sections retain real chapter numbers/dates, including pinned entries absent from optional metadata and multiple updates for one series. Added regressions and documented the former-consumer submission exception; see [[iken-template]].


## 2026-11-12: Nyx reference follow-up

Compared current Keiyoushi Nyx/Iken and Kitty Nyx/vcomics. Existing API and sort mapping match; kept novel support. Corrected a filter-clearing test that compared changing latest-update snapshots, added sort-specific request diagnostics, and passed all five Nyx tests. The first failure was a request error, while its retry was an order mismatch. Calibrated publication checks so fork-only regressions do not require package bumps; runtime changes still do. See [[iken-template]].


## 2026-11-12: Hijala and Sana source audit

Compared source wiring, resources and shared additions with merged Iken, MangaK, MangaThemesia and Flame patterns and current project rules. Kept the minimal production consumers, removed duplicate advanced-filter tests, required positive detail-tag evidence and added an HTTP contract for all query controls and both page sizes. See [[iken-template]].

## 2026-11-12

Added chapter visibility and novel-label preferences, banner artwork and rich featured metadata. Omitted commercial controls and the separate paid-update row. Eternal uses novels without a locked-chapter setting.

## 2026-11-12 Iken quality recheck

Restricted optional chapter enrichment to release rows, preserved featured metadata, aligned HTML novel labels and Eternal tag ratings, and removed redundant aliases, clones and settings reads. Added deterministic regressions against ranking and featured/release overlap.

## 2026-11-12 Source icon quality

Replaced Hijala and Sana’s low-resolution icons using original site logos, downsampled directly to opaque 128×128 PNGs with margin. Recorded the source assets and dimensions for future updates.

## 2026-11-13 Template dependency review

Recorded the Scythe review requirement to synchronize all 25 MangaThemesia consumers when adding base64. Added a transitive path-dependency lock guard, calibrated lock-only upstream version checks, and regressions.

Consumer package verification also found Rage Scans still declaring app 0.7.1 despite the shared child_nodes import requiring 0.8.3. The submission updates its minimum app version and source version; a regression now checks this requirement for every consumer.

## 2026-11-13 MangaBall

Added [[mangaball]] with the new `multi.mangaball` source. The site refuses the sandbox, so the page separates what the owner's captures show from what is still unverified.

## 2026-11-13 MangaBall search decoding

Reproduced scalar language metadata and nameless records in ascending searches. Normalize the observed language shapes, reject invalid card identities through fallible conversion, and test every sort direction through the source. See [[mangaball]].

## 2026-11-13 MangaBall submission audit

Reviewed every production file/resource against the canonical sources, archived merged consumers, current site API/bundles and relevant new reviews. Fixed setting overrides, cleared languages, shared home/chapter exclusions, adult-tagged safe-mode leaks, credits, numbered chapter titles and all-home failure errors. Added source regressions and a calibrated empty-language guard; see [[mangaball]].


- 2026-11-13: Preserve MangaBall's API Markdown through details and chapter updates, matching merged MangaDex. Added the reported-title regression and a focused escaping guard; recorded the featured scroller's plain-text limitation.

- 2026-11-13: Compared Yomu MangaBall and five merged sources, then added optional chapter deduplication using observed likes/views/date data. Preserve winning-group parts, languages, volumes and original keys; no extra requests.

- 2026-11-13: Corrected the force-push workflow: fold new-source PR fixes into the original commit by default, even after opening. Preserve explicitly requested multi-commit layouts; append a review-fix commit only when requested. MangaBall was squashed without changing its source tree.


- 2026-11-13: Addressed Iken review: separate Eternal migration on fix-eternal, restore standard test scaffolds, preserve isGenre and fix Rust item spacing. Added the requested :has metadata selector and parser/guard regressions; retain only necessary legacy Eternal compatibility in the Iken branch.


## 2026-11-13 VineTheme maintenance

Updated the shared reader and home parser for Drake/Elf's reports, added formatted novels,
restored Valir as a thin consumer, and prepared Diva/Kayn consumers. Added portable public-API
contracts and guidance in [[vinetheme-template]]. Kept the Iken review lessons and source-scope,
standard scaffold, genre and spacing guards; `fix-vine` is an explicit submission exception.
Verification and remaining device/network boundaries are recorded on the subsystem page.

## 2026-11-16 MangaBall merged

Compared the first published MangaBall source with the one merged upstream and recorded the differences as section 3 rows and skill checklist items. Copied the reviewer's listing names back to `main`, with a checker note for long listing names. See [[mangaball]].

## 2026-11-17 VyManga rewritten

Rewrote `en.vymanga` from live probes: name-based chapter keys in place of the expiring links, the site's own Popular Manga slides, its real sorts and filters, an Excluded Genres setting and the two mirrors. See [[vymanga]].

## 2026-11-17 VineTheme, MangaBall and Iken consumers merged

Compared our crates with the ones merged in #908, #905, #900 and #902 and found them equal apart from tests, versions and EternalMangas' tag title-casing. Recorded kkantan's comments and the two commits they pushed, added a note for an Option unwrapped and wrapped again, and moved VineTheme with its five consumers and MangaBall to `merged-sources`. See [[vinetheme-template]], [[iken-template]] and [[mangaball]].

## 2026-11-17 yaoi.me

Added multi.yaoime: the settings cookie the site applies on the server, browse parameters,
grouped tag filters, chapter variants with the clean list, and the signed, sealed reader, all in
[[yaoime]]. Narrowed the commercial-control check to skip tag lists, which name tags like
"Salesman", and made new-source.sh pass each language to the CLI separately.

## 2026-11-20 docs sync after the instruction split

Synced seven stale pages. [[source-checks]] gains the site address step and where the hooks now
read section 3 and the home rules; [[yaoime]] gains its Discover section; [[readme-and-site]]
drops the jsDelivr icons and ValirScans; [[mangathemesia-consumers]] runs the loopback suite for
its template alone. [[vymanga]], [[toonz]] and [[swarm]] still held.

## 2026-11-20 WebNex home rows and catalogue filters

Added [[webnex]]: the home shelves in the site's order with the Manhwa, Manga and Manhua rows,
the browse parameters that alias (`tag`/`genre`), the first-value-wins chapters parameter, the
client-side year presets, why genres stay static and why the reader still needs a web view.


## 2026-11-20 WebNex presets, section controls and review

Updated [[webnex]] for the owner's Discover order, five-row Latest Updates, selectable
chapter/year presets without Any, and section visibility. The reader uses plain requests
and the script cookie following the latest main update; the earlier web-view note is
obsolete. Preserved synopsis markup and gate-retry HTTP errors, added arbitrary tag
search and source/checker regressions, and compared the code against current merged
implementations and live browser/filter evidence.

## 2026-11-25 Kagane, xcomic and Swarm review and mirror updates

Updated [[kagane]] for the `kagane.moe` default mirror (`kstatic.to` rejects `Origin: https://kagane.org`
for chapter pages even though `kagane.org` answers manifest calls), saved-mirror fallback,
`BaseUrlProvider`, chapter deep links, and `/api/v2/books/page/original/` URLs. Updated [[xcomic]]
after upstream merged the mirror cleanup dropping `xcomic.net` and `yona.to`. Re-verified [[swarm]]
and [[mangak-template]] at `9f0af67`, and recorded the November 25 upstream review comments and the
Kagane reader-CDN mirror check in the shared `standards.md` references.

## 2026-11-26 Flame Comics linked novels, Kagane upstream diff, and Swarm speed

Restored existing upstream comments and untouched code on `feat/kagane-update-mirrors` (`5ab4aa9`).
Prepared `fix-flame-titles` for `en.flamecomics` to keep `/series/` keys, URLs, and covers when a
comic links a novel adaptation and add `labelNovels` (`Label Novels`), recorded in [[flamecomics]].
Updated `multi.swarm` (`15b35c7`, v9) to stream fast Home rows first via `HomePartialResult::Component`
with bounded 8s timeouts and cached `/api/latest` parameter order, resolve relative `/api/sp`
`baseUrl` paths, and drop `ImageRequestProvider` so covers and chapter pages load natively in
parallel without `Interpreter` actor contention; synced [[swarm]].

- 2026-11-26: Updated `multi.swarm` (`58f53dc`, v10) to fetch `/api/comic/slug/{slug}/details`
  as JSON (decoding `ComicDetails` without chapters when `!needs_chapters`), run Home in a single
  parallel batch with a 2s timeout on `/api/latest` so cold cache misses do not hold `Interpreter`
  for 8s, and precompute `chapter_list` sort keys once per item; synced [[swarm]].

- 2026-11-27: Updated `multi.swarm` (`9fcd3ad`, v11) to send `"clean":true` on `POST /api/sp`
  (replacing expired `/noah/` strip hashes that 404 on `cash.swarm.ws`), warm 10 pages ahead via
  parallel 0.4s `Range: bytes=0-0` requests (`cf-cache-status: HIT`), and allow 60s reader image
  timeouts; synced [[swarm]].

- 2026-11-27: Reverted `multi.swarm` (`983b992`, v12) to its pre-`15b35c7` source implementation
  at the owner's request after the v9–v11 Home timeout and reader warm-ahead changes regressed
  in-app behavior; synced [[swarm]].

- 2026-11-27: Reworked `multi.onisaga` (`2ff2c09`, v4) onto OniSaga's JSON RPC endpoints
  (`catalog/home`, `catalog/browse`, `catalog/detail`, `catalog/taxonomy`, `chapters/index`,
  `chapters/select`, `reader/bootstrap`), dropping HTML/Flight scraping (`src/rsc.rs`), enforcing
  `medium: ["comic"]` and strict Zod limits, adding per-listing cursors, age-cookie withdrawal,
  tag/author/artist search and signed `#oni=` page renewal; synced [[onisaga]].

- 2026-11-27: Updated `multi.onisaga` (`c071d71`, v5) to default `contentRatings` to `["safe", "suggestive"]`,
  fail `Bootstrap::into_pages` on blank page URLs, narrow internal visibility and destructure owned
  models, and widened the `check-sources.py` empty-string allocation note to cover multi-line
  `.map(|...| ...into()).filter(|...| !...is_empty())`; synced [[onisaga]] and [[source-checks]].

- 2026-11-27: Updated `multi.onisaga` (`966ddd3`, v6) to fetch `Genres` and `Excluded Genres`
  dynamically via `catalog/taxonomy` (`DynamicFilters` and `DynamicSettings`), populate Spotlight
  `BigScroller` pills (`[origin, demographic, form]` with `"Comic"` fallback so `HomeBigScrollerView`
  renders rating and type badges), add opt-in `deduplicateChapters`, capitalize Discover and listing
  headings, rename the availability check filter (`Availability` / `Readable Chapters`), and trim
  unused RPC input models; synced [[onisaga]].

- 2026-11-27: Refactored `multi.onisaga` (`7be7a0f`, v7) module boundaries to match merged JSON API
  sources: extracted `DynamicFilters`, `DynamicSettings`, taxonomy caching and tapped-tag resolution
  into `src/filters.rs`, moved `chapter_list` RPC pagination into `src/api.rs`, and moved
  `dedup_keep_order` into `src/helpers.rs` so `src/lib.rs` and `src/models.rs` keep only trait impls
  and data models; synced [[onisaga]].

- 2026-11-27: Removed dead novel-checking fields (`medium`, `content_kind`, `kind`, `is_comic`) from
  `multi.onisaga` (`7169615`, v8) after live-site verification confirmed OniSaga serves only comics;
  synced [[onisaga]].

- 2026-11-28: Reworked the madara template (home rows in page order, `m_orderby` listings, status
  checks, list readers, locked and text chapters) and added eleven consumers plus `en.kenscans` on
  iken; added [[madara-template]].

- 2026-11-29: Audited the Madara template and thirteen new consumers against merged template
  patterns; shared detail/tag parsing, kept complete reader pages and stable chapter keys, and
  added portable regressions. Synced [[madara-template]] and [[source-checks]] with build, live
  and device evidence boundaries.

- 2026-11-29: Rechecked every Madara line against the complete standards and checker files;
  normalized card/deep-link keys with a clone override, mapped Drop, rejected blank genre
  values and COCOMIC title attributes, and removed Tortuga's duplicate handler. Synced
  [[madara-template]] and [[source-checks]] with the follow-up evidence.

- 2026-11-30: Completed the Madara merged-source comparison and recorded its file-level matrix
  in [[madara-template]]. Kept COCOMIC genre validation and Gourmet home recovery local, then
  restored the original shared crypto branches and dependencies at the owner's request while
  retaining bounded input parsing and the fourteen-commit submission structure.

- 2026-12-01: Archived `multi.onisaga` (#934, `826cc1da`), `en.rinkocomics` (#935, `ca7eb8c2`) and
  `en.templescan` (#936, `c728808c`) onto `merged-sources` (`47292106`, from `8d573cae`), removed
  their crates and unused icons from `main` (`1cd00a8d`, 24 routes), added calibrated rating
  multi-select, `check` filter title/name, `filters.rs` placement and home `Chapter.url`/`language`
  rules to `check-sources.py` plus `chapter_list` and guarded tag-search matching to
  `upstream-usage.py`, recorded the OniSaga, Rinko Comics and Temple Scan review and in-app lessons
  across `AGENTS.md` and `.claude/skills/`, and synced [[archives]], [[onisaga]], [[rinkocomics]],
  [[templescan]], [[source-checks]], [[readme-and-site]] and [[madara-template]].

- 2026-12-02: Registered upstream dead-source removal branches (`remove-dead-sources`,
  `chore/remove-*`) in `scripts/check-upstream-scope.py` and `.githooks/pre-push` (`f4c040ea`) so
  submissions cut from `upstream/main` allow only complete `sources/<id>/` deletions; synced
  [[source-checks]].

- 2026-12-02: Extended `remove-dead-sources` to ten dead upstream removals (`en.firescans`,
  `en.mangatx`, `en.manhuagold`, `en.mangasect`, `id.komiksin`, `vi.truyen3q`, `vi.foxtruyen`,
  `vi.cmanga`, `en.grimscans`, `th.prettyfrank`), added `update-urls` (`id.natsu` and
  `id.manhwalist` domain updates) and `fix-ken` scope validation (`58a26c26`), implemented `IkenV2`
  in `templates/iken/src/v2.rs`, migrated `en.kenscans` (v2) and added `en.renascans` (v1, 25
  routes on `main`, `9aec65af`); synced [[iken-template]], [[source-checks]], [[readme-and-site]],
  [[keyoapp-template]] and [[vinetheme-template]].

- 2026-12-04: Replaced the Iken v2 port with the `obsidian` template for `en.kenscans` and
  `en.renascans` (site-ordered home rows, flight picks, renewed signed page links); added
  [[obsidian]], cut the V2 section from [[iken-template]] and remapped `fix-ken` in
  [[source-checks]].

- 2026-12-04: Checked the obsidian template against each kkantan row in standards
  ([[obsidian-kkantan-rows]]); a blank page link now fails the chapter and static filter ids
  use `push_encoded`. Added the obsidian lessons to standards and five notes to
  [[source-checks]]; [[obsidian]] gained the bare-`q` and chrono traps.

- 2026-12-04: From the owner's in-app log and captures, [[obsidian]] now owns its home rows'
  markup, sends browser fetch headers to the API (Renascans answered 403), splits credits on
  `,` and `/`, keeps `<br>` breaks, ignores year-one release dates and shows a slide's status
  in its tags. [[obsidian-kkantan-rows]] marks rows 116 and 117 fixed.

- 2026-12-04: Rated Renascans 1 in [[obsidian]]; the skill now asks recon to count credit
  separators, description tags, date sentinels and request headers from captures, and
  `check-sources.py` notes an empty string handed to a template as "none" ([[source-checks]]).

- 2026-12-05: [[keyoapp-template]] records the Livewire generation, each site's requested home
  sections, the tab POST protocol and the 419 trap that makes the template forward the session
  cookie itself.

- 2026-12-07: Audited and reworked `en.mangapill` (v4 on `main`, v3 on `feat/en.mangapill`) and
  `en.mangakatana` (v5 on `main`, v4 with `breakingChangeVersion: 4` on `feat/en.mangakatana`) at
  `5e7de78a` against merged upstream sources, `Aidoku-Community/legacy-sources` and review
  standards: fixed MangaPill `:contains` home selectors, `parse_date("%+")` UTS #35 timestamp
  parsing, combined search + filter queries, `Type`-driven viewer mapping and `Group N` chapter
  labels; replaced MangaKatana's rounded wordmark icon with the 128×128 opaque `MK` artwork,
  switched `status` to single-select, normalized 52 static `isGenre` tags, wired
  `supportsAuthorSearch`, scoped `#single_book` details and added empty-200 throttle recovery;
  added `STRFTIME_DATE`, duplicate filter `ids` and `LEGACY_SOURCE_VERSIONS` checks with tests,
  synced `media/badge-sources.svg` to 33 routes, and added [[mangapill]] and [[mangakatana]]
  alongside [[source-checks]] and [[readme-and-site]].

- 2026-12-07: Renamed `en.mangapill` listings (`1b5fccc3`, v5 on `main`, `fa59e67c` on
  `feat/en.mangapill`) to `Recent Chapters` and `New Mangas` to match the site navigation labels;
  synced [[mangapill]] and [[readme-and-site]].

- 2026-12-07: Recorded the latest review comments on `aidoku::HashMap` over `BTreeMap`, idempotent
  ` (Novel)` title suffixes and `Cargo.toml` patch-free dependency versions in `standards.md` and
  added calibrated `check-sources.py` notes with tests (`f24dab38`); synced [[source-checks]].

- 2026-12-19: Archived `en.desirescans`, `en.madaradex`, `en.mangapill`, `es.marmota`,
  `en.noveldex` and `en.toonkotsu` to `merged-sources` from `1dae650` after #955, #978, #981 and the
  Toonkotsu rework merged; reset `templates/vinetheme` to upstream's copy, added a failing
  `check-sources.py` rule for Label Novels without a content refresh, recorded the zero-frame web
  view trap in `aidoku-host.md`, and synced [[archives]], [[madara-template]],
  [[vinetheme-template]], [[toonkotsu]] and [[mangapill]].

- 2026-12-20: Fixed `en.vymanga` for the site's v2 design from upstream's crate (v17): new card,
  series, slide and chapter selectors, a three-section home with rating and views pills, Title
  Match and "Include series without chapters" filters, 242 genres and scanlators; recorded the
  runner's `Element::next()` gap in `testing.md`, rewrote [[vymanga]] and synced [[archives]].

- 2026-12-21: Archived `en.vymanga`, `en.freewebnovel`, `en.novelfull` and `en.novelping` to
  `merged-sources` after #996 and #989 merged, returned `templates/readnovelfull` to upstream's copy,
  pinned [[vymanga]] citations to `3d45597` and updated [[archives]].

- 2026-12-21: Found blank `en.atsumaru` Discover covers: the CDN dropped WebP copies of the
  medium and small poster sizes. Fixed `cover_url` on `fix/en.atsumaru` (v3) and added the trap to
  [[atsumaru]].

- 2026-12-23: Stopped escaping Markdown in `en.baetoon` and `en.lgbtoon` descriptions (v3) and limited
  LGBToon's upload fallback to the same chapter; read every `standards.md` row against both sources,
  moved a dozen from prose to `check-sources.py` and reworded the row that told details to escape.
  Synced [[source-checks]] with its current line numbers and checked [[readme-and-site]],
  [[obsidian-kkantan-rows]], [[rinkocomics]], [[keyoapp-template]] and [[obsidian]]. `multi.swarm`
  still escapes, and its page endpoint answered 400 "Invalid payload" for ten of ten chapters.

- 2026-12-25: Arena's new theme, its 18+ rating and the template's genre ratings in
  [[mangathemesia-consumers]]; review rows for Arena, BaeToon and LGBToon in `standards.md`.

- 2026-12-26: Webnex's scrambled reader cookie and encoded page list in [[webnex]]; the source is
  back on `main` (v32) until the fix is merged upstream.

- 2026-12-26: Webnex's web view fallback and its app 0.8.4 minimum in [[webnex]] (v33).

- 2026-12-26: Webnex's fallback never loaded in the app because a web view that is off screen draws no
  frames; recorded the trap in [[webnex]], `standards.md` and `testing.md`, with a checker note.

- 2026-12-26: Added `scripts/check-webview.py`, its offline test and the **Hidden web view** workflow, which
  run reader scripts in a WebKit view that is never shown; recorded them in [[source-checks]],
  `testing.md`, `aidoku-host.md`, `submission.md` and `standards.md`, and the owner's confirmation in
  [[webnex]].

- 2026-12-26: Archived `en.asterscans` to `merged-sources` after #1000 merged; updated [[archives]] and
  [[mangathemesia-consumers]].

- 2026-12-26: Atsumaru's site began refusing the exact identity the source sent, and its index renamed a
  type; recorded both in [[atsumaru]].

- 2026-12-28: Added [[mangahub]] for the new source, described Temple Scan's relaunched site in
  [[templescan]] and MangaFree's move to Eggplants in [[madara-template]].

- 2026-12-28: Added [[paradisescans]], [[philiascans]] and [[springtoons]] for the three new sources.

- 2026-12-28: Recorded in [[philiascans]] that the site encrypts some banner pages and that plain
  requests get no chapter key.

## [2026-12-30] add | subsystems/dante

- New page [[dante]] for the template behind Myth Toons and Ophelia Scans.
- The testing and host references now say which user agent the app and the test runner send.

## [2026-12-30] archive | Arena Scans, BaeToon, LGBToon and Webnex

- Merged upstream as #999, #1010, #1011 and #1020; last copies on `merged-sources` from main
  `1acf5a7`. MangaThemesia stays on `main` with no consumer there. [[archives]], [[webnex]] and
  [[mangathemesia-consumers]] updated.

## [2026-12-30] update | operations/source-checks

- A source's review now covers its template, uncommitted files included. New reference pages for the
  code we have worked out before and for what Aidoku offers, each with a script that notices a change.
## [2026-12-30] update | subsystems/atsumaru

- v5 on `fix/en.atsumaru` sends no user agent, after the site blocked every `AtsuAndroid` one. The
  testing reference and the review rules now say why the runner's 403 was the wrong evidence. [[atsumaru]]
## [2026-12-31] update | subsystems/mangathemesia-consumers

- Lagoon Scans redesigned its series and library pages, which emptied chapters and search. What the
  new pages hold, and why the source filters the site's own list. [[mangathemesia-consumers]]
## [2026-12-31] update | subsystems/yaoime

- Every sort the site has, which way Popularity runs, the filters that take one value, and how to read
  the site now that it challenges the sandbox. [[yaoime]]

## [2026-12-31] update | subsystems/mangathemesia-consumers

- When a site's own layout belongs in its source rather than the template, and Lagoon's lowercase
  genres. [[mangathemesia-consumers]]

## [2026-12-31] update | aidoku-submit

- PR titles and bodies now have templates read from the owner's own 81 PRs, kept apart from the
  review reply format.

## [2026-12-31] update | operations/source-checks

- The novel-label note wants a guard for the label it adds, patch versions are read in reviewed
  templates, and single-use helpers are noted in `models.rs`. [[source-checks]] [[dante]]

## [2027-01-01] create | subsystems/mangago

- Mangago's two page layouts, where each home row comes from, and the sort the site ignores.
  [[mangago]]

## [2027-01-01] update | subsystems/mangahub

- Genre names are matched by their slug, and a checker note covers values cloned out of a
  `RefCell`, both from review. [[mangahub]] [[source-checks]]

## [2027-01-01] update | subsystems/mangago

- Corrected the claim that every chapter link ends in `/pg-1/`, and recorded the official credit and
  the three reader fixes that must stay. [[mangago]]

## [2027-01-01] archive | Orion Scans and Paradise Scans

- Merged upstream as #998 and #1031; last copies on `merged-sources` from main `f9c056d`. Iken stays
  on `main` for Aroe Scans. [[archives]], [[paradisescans]] and [[iken-template]] updated.
- Reread every comment on our 72 merged PRs. Four had no rule: #970, #989, #1029 and #1031 now do.

## [2027-01-01] archive | MangaHub and Spring Toons

- Merged upstream as #1028 and #1032; last copies on `merged-sources` from main `34b65d9`.
  [[archives]], [[mangahub]] and [[springtoons]] updated.

## [2027-01-01] create | MangaTown and MangaHere

- New pages for the reworked `en.mangatown` and the new `en.mangahere`. [[mangatown]], [[mangahere]]

## [2027-01-02] create | MangaHome, mangafruit, ReiManga and MVLEMPYR

- New pages for the three reworked sources and the new template. [[mangahome]], [[mangafruit]],
  [[reimanga]], [[mvlempyr]]

## [2027-01-02] update | Review of Mangago, MangaTown and MangaHere

- Six new rows in the review standards, and a note for Lagoon's next update.
  [[mangago]], [[mangatown]], [[mangahere]], [[mangahome]], [[mangathemesia-consumers]]
- MangaBerri's Most Read row is back, and the wrong reason for dropping it is corrected. [[mangafruit]]
- MVLEMPYR's search rules from the site's search page. [[mvlempyr]]

## [2027-01-02] create | LNori

- New page for the new light novel source. [[lnori]], [[readme-and-site]]

## [2027-01-02] create | Cyrisia

- New page for the new comic and novel source. [[cyrisia]], [[readme-and-site]]

## [2027-01-02] update | Cyrisia v2

- Volumes split into chapters after an in-app crash, volume order, empty library answers and bold text. [[cyrisia]]
- The same crash is likely with LNori's whole volumes. [[lnori]]
- How the app draws text chapters and skips duplicates is in the host reference.

## [2027-01-02] update | Cyrisia v3 and LNori v2

- An Illustrations chapter per volume behind a switch, with pictures downloaded one at a time. [[cyrisia]]
- Volumes split into the chapters of their own contents, styled text and lost spaces kept. [[lnori]]

## [2027-01-02] add | subsystems/wetriedtls

- New page [[wetriedtls]] for the new source: search, paid chapters, shuffled comic pages and covers.
  Verified at `c13a56f`.

## [2027-01-02] update | subsystems/lnori, subsystems/cyrisia

- [[lnori]]: pictures join the chapter beside them, and both sources can list whole volumes.
  Verified at `2de9084`.

## [2027-01-02] archive | Myth Toons, Ophelia Scans, Philia Scans and MangaTown

- Merged upstream as #1035, #1033 and #1044; last copies on `merged-sources` from main `aff923a`.
  [[archives]], [[dante]], [[philiascans]] and [[mangatown]] updated.

## [2027-01-02] update | subsystems/cyrisia

- [[cyrisia]]: illustrations follow the chapter they belong to. [[dante]] and [[readme-and-site]] checked
  after the archive. Verified at `ff514ff`.

## [2027-01-02] create | subsystems/bunkobon

- [[bunkobon]] added. [[cyrisia]]: publishers' sign-up and welcome pages get no chapter. [[wetriedtls]] and
  [[readme-and-site]] checked. Verified at `bdc98b5`.

## [2027-01-02] create | subsystems/royalroad

- [[royalroad]] added. [[readme-and-site]] checked. Verified at `8bae433`.

## [2027-01-02] update | subsystems/bunkobon

- [[bunkobon]]: pictures have addresses, since the app freezes on ones given directly. Verified at `d7a07af`.

## [2027-01-02] update | novel sources

- [[lnori]], [[cyrisia]], [[bunkobon]], [[wetriedtls]], [[royalroad]]: functions renamed to match merged sources, behavior unchanged. Verified at `67c6a1d`.

## [2027-01-02] add | subsystems/heancms

- New page [[heancms]] for the template behind We Tried TLs, Lua Comic and Omega Scans. [[wetriedtls]] now
  covers only its own chapter lists, comic tiles and covers.

## [2027-01-02] update | subsystems/heancms, operations/source-checks

- Omega Scans starts at v4, above its legacy v3. `LEGACY_SOURCE_VERSIONS` now holds all 34 legacy
  sources and the fork's checker applies it too.

## [2027-01-02] add | ten novel sources

- New pages [[lightnovel]], [[madara-novels]], [[divinedaolibrary]], [[exiledrebels]] and [[readnovel]]. [[heancms]]:
  home rows are written with constructors. [[mangago]]: why the week's top row was missing in the app.
