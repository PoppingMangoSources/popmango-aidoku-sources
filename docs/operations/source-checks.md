---
title: Source checks (check-sources.py)
type: operation
created: 2026-10-31
updated: 2026-12-30
sources:
  - code: scripts/check-sources.py
  - code: scripts/check-upstream-scope.py
  - code: scripts/upstream-usage.py
  - code: scripts/tests/test_upstream_usage.py
  - code: scripts/check-rule-tests.py
  - code: scripts/tests/test_check_rule_tests.py
  - code: scripts/test-http.py
  - code: scripts/review-contracts.py
  - code: scripts/review-contracts/madara.rs
  - code: scripts/review-contracts/vinetheme.rs
  - code: scripts/review-contracts/keyoapp.rs
  - code: scripts/review-contracts/mangathemesia.rs
  - code: scripts/review-contracts/fixtures.py
  - code: scripts/tests/test_review_rules.py
  - code: scripts/tests/test_review_contracts.py
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/test.rs
  - code: templates/mangathemesia/src/test.rs
  - code: scripts/tests/test_check_sources.py
  - code: scripts/calibrate-rules.sh
  - code: .github/workflows/check.yaml
  - code: .githooks/pre-push
  - code: scripts/pr-branch.sh
  - code: scripts/review-source.sh
  - code: scripts/agent-hooks.py
  - code: .codex/hooks.json
  - code: scripts/docs-lint.py
  - code: scripts/sync-agent-docs.py
  - code: scripts/tests/test_agent_docs.py
  - code: scripts/tests/test_agent_hooks.py
  - code: .claude/settings.json
  - code: scripts/check-commits.py
  - code: scripts/ci-gates.py
  - code: scripts/tests/test_commit_enforcement.py
  - code: .github/workflows/build.yaml
  - code: .github/workflows/test.yaml
  - code: scripts/tests/test_template_tests.py
  - code: scripts/commit.sh
  - code: scripts/check-archives.py
  - code: scripts/test-sources.py
  - code: scripts/tests/test_archives.py
  - code: scripts/tests/test_live_test_report.py
  - code: scripts/tests/test_archive_gates.py
  - code: scripts/tests/test_workflow_guards.py
  - code: scripts/check-webview.py
  - code: scripts/tests/test_hidden_webview.py
  - code: .github/workflows/webview.yaml
  - code: scripts/verify-source.sh
  - code: scripts/tests/test_verify_source.py
  - code: scripts/check-patterns.py
  - code: scripts/aidoku-capabilities.py
  - code: scripts/starter.py
  - code: scripts/starters
  - code: scripts/new-source.sh
  - code: scripts/tests/test_references.py
  - code: .github/workflows/host-reference.yaml
verified_at: b450d0e
---

`scripts/check-sources.py` checks the source rules from the root `CLAUDE.md` / `AGENTS.md`
that need no network and no toolchain. It is the third gate after `cargo fmt`/`clippy` and
`aidoku package`/`verify`; the rules themselves live in the root file, not here.

## Automatic review contracts

`python3 scripts/review-contracts.py --repo <candidate> --crate sources/<id>` selects the
candidate's template through Cargo path dependencies. `--template keyoapp`,
`--template mangathemesia` and `--base <ref>` support explicit/template reviews. Without
selection arguments, it tests every supported template present in the candidate checkout.
It builds a temporary harness using the candidate's pinned SDK and public APIs, serves
synthetic pages on loopback and preserves nonzero compiler/runner/assertion exits.
`scripts/tests/test_review_contracts.py` verifies selection, error propagation and that
candidate source files remain untouched. The installed push hook, review command and
Source tests workflow invoke it. Contract edits also run against fresh merged upstream in
CI, so Keyoapp coverage remains active after its fork sources were archived.

| Lesson | Automatic enforcement |
|---|---|
| Short descriptions need no expand control | Runtime: short, expanded, empty and missing synopsis. Static: reject the known expanded-only assignment. |
| Credits need separate names and independent roles | Runtime: comma/ampersand split, trim, omit blanks, preserve order, deduplicate per role, V2 byline/block fallback. Static: reject the old comma-space-only helper. |
| Required title/key cannot be blank | Runtime: V1 title and V2 title/slug errors; home cards reject blank identity. Existing static conversion checks remain. |
| Newly Added must use its own grid | Runtime: own/adjacent grid accepted, unrelated grid rejected, V1 three-ancestor boundary retained. |
| Trending Today differs from Most Reviewed Month | Runtime: distinct default periods and monthly fallback request. |
| Rage metadata must exclude comment prose | Source-specific static guard: both selectors stay in metadata rows, author search stays disabled. |
| Mislabeled Rage webtoons need a local override | Static guard for its opt-in; runtime verifies optional override and unchanged template defaults. |
| Reviewed filters only include values | Static guard rejects enabled exclusions for Keyoapp and the reviewed MangaThemesia consumers. Unrelated sites retain their own capabilities. |
| Novel paragraphs/emphasis and key-only reading | Runtime: real page-list APIs with no cached manga data, balanced adjacent/nested emphasis and line breaks; V2 text/image order. |
| Compact internal banners and real Latest chapters | Runtime: internal banner key, dimensions, compact data, locked-chapter omission and five-row pagination. |
| Deep-link keys must be canonical | Runtime: tracking parameters/fragments removed and catalogue-only breadcrumbs skipped. |
| Shared imports affect every package minimum | Changed templates select every consumer for existing package/SDK verification and fork version-bump checks. |
| Madara artwork needs a suitable opaque background | Known rejected white asset fails by hash; reviewed asset passes; replacement artwork gets a visual-review note. Existing SDK package verification checks opacity. |
| Hentai catalogue rating differs from individual title rating | Existing static Hentai-genre minimum and hidden-adult-default checks remain. No blanket rating increase for adult-related words. |

> ⚠️ These contracts establish behavior on captured layout shapes, not current site support
> or app rendering. New separators, exclusions, ratings, branding and changed markup need
> fresh evidence and updated tests. Loopback tests do not establish WebView/cookie parity.
> Minimum app versions are checked on built packages; do not infer linked imports solely
> from Rust text when feature gating could remove them.

## Web view readers

`scripts/check-webview.py` holds `HiddenWebView`, a WebKitGTK view outside any window, so its pages
are hidden, zero pixels wide and draw no frames, like the app's. `scripts/tests/test_hidden_webview.py`
first proves that a page waiting for a frame never starts in it, then injects the script of every file
that calls `add_user_script(` and requires the frame to run. It covers `templates/madara/src/web.rs`
and Webnex's reader. The push hook and `check.yaml` skip it without WebKitGTK;
`.github/workflows/webview.yaml` installs it and sets `REQUIRE_WEBKIT`, which turns a missing
library into a failure. The static half is the `requestAnimationFrame` note in
`scripts/check-sources.py`.

## Archive and live-test evidence

`scripts/check-archives.py --base <before-removal>` finds deleted source manifests and
requires an exact tracked snapshot of each source, its tests, icon and recursive Cargo path
dependencies on `origin/merged-sources` or `origin/dead-sources`. It compares blob hashes and
file modes, including template tests. Both `ci-gates.py` and the installed push hook run it.
The archive must be published before main removes the source. Full-history Actions checkouts
include the archive branch; a missing archive ref fails preservation checks for a removal.
`scripts/tests/test_archives.py` exercises complete and incomplete snapshots and stale templates.

> ⚠️ Archive refs are historical snapshots, not publication branches. Their CI still runs
> commit, documentation, workflow, script and changed-source checks, but source checks use
> `--upstream` without a publication base: no install-card or release-bump requirement.
> Main and submission refs keep their normal checks. `test_archive_gates.py` executes both
> paths and verifies that the publication checks are retained outside the two archive refs.

> ⚠️ CI's live tests stay red when any suite fails. `scripts/test-sources.py` runs after
> the offline contracts, skips only the already-run `review_` cases, retains every raw suite
> log and writes a per-crate Actions summary. The workflow uploads those logs even on failure.
> HTTP evidence labels are observations, not automatic skips or proof that every assertion
> failure is environmental. Unknown/parser failures remain failures without an HTTP label.

On 2026-11-11 the Keyoapp CI run passed its template regressions but Grim returned 522;
Kaizen, Luna and Mist returned 403 HTML titled "Just a moment...". Fresh direct requests
reproduced those statuses. Firecrawl also received Grim's origin-timeout page, while the
other three returned real catalogues through Firecrawl. This distinguishes an origin timeout
observed from these clients from a runner/IP-dependent challenge. It does not establish global
availability or device behaviour. The root guide and [[keyoapp-template]] retain that boundary.

## Running it

| Invocation | Checks |
|---|---|
| `scripts/check-sources.py` | every source, the whole backlog |
| `scripts/check-sources.py en.foo` | just those ids |
| `scripts/check-sources.py --base origin/main` | sources changed since the ref, plus the version-bump rule |
| `--repo <dir> --upstream <ids>` | source rules only, against another checkout: no README row, no agent-doc sync |

Arguments are parsed in `scripts/check-sources.py:1166`. Output is one `NOTE` or `FAIL` line
per finding, then a count; the exit code is non-zero only for failures
(`scripts/check-sources.py:1198`).

Where it runs:

- CI's Checks workflow with `--base` on every push (`.github/workflows/check.yaml:44`)
- the pre-push hook, both ways: `--upstream` per submission source, `--base` for `main`
  (`.githooks/pre-push:36`, `.githooks/pre-push:80`)
- the submission builder on its prepared worktree (`scripts/pr-branch.sh:153`)
- `scripts/calibrate-rules.sh` over every merged upstream source

## What a run covers

`check_source` (`scripts/check-sources.py:1096`) walks one source: Cargo manifest and release
profile, tests that assert nothing, unused test dependencies, the source, filter and settings
JSON, the icon, the Rust rules, constant naming, then the README row and the version bump. Outside `--upstream` it also runs `sync-agent-docs.py --check`
(`scripts/check-sources.py:1171`), so a drifted `AGENTS.md` fails here too.

With `--base`, `reviewed_templates` adds templates to the per-file Rust rules: every one changed since
leaving the base, uncommitted and untracked files included, and any a named source uses that upstream
lacks. A template only upstream changed since then is not this branch's (MangaHub's review round failed
on MangaReader that way).
`scripts/verify-source.sh` lints a template on its own when upstream lacks it or its `src` differs.

> ⚠️ Both exist because of Dante. The template rules used to read committed changes only, so a review
> run before the commit said nothing about its `BTreeMap`, and clippy hides a path dependency's
> warnings while linting the source that uses it. Upstream's untouched templates stay out of a run,
> so their backlog isn't reported.

> ⚠️ A directory without a Cargo manifest is skipped silently (`scripts/check-sources.py:1098`),
> so a misspelled id on the command line reports "checked 1 source(s): 0 failure(s)".

## Reference checks

Three scripts keep the skill's reference pages true, each on a schedule in `host-reference.yaml` and
tested in `scripts/tests/test_references.py`: `check-patterns.py` (quoted code against its source),
`aidoku-capabilities.py` (the capability tables against aidoku-rs) and `starter.py --check` (the
starting code builds, lints and passes this checker). They need the network or a toolchain, so
`ci-gates.py` doesn't run them.

> ⚠️ A quote is compared by runs of whole lines, so upstream code moved within a file still passes and
> any edited line fails. `aidoku-capabilities.py` fails when it reads nothing for a kind, since that
> means aidoku-rs moved the code, not that the kind is gone.

> ⚠️ The starters are held to every rule a source is: their first draft failed on patch versions in
> `Cargo.toml`, a missing `minAppVersion` and functions that took a response they only read. A rule
> added to `check-sources.py` can break them, which shows in the weekly run rather than the push hook.

## Fail or note

`fail()` and `note()` (`scripts/check-sources.py:31`) are the two outcomes. A failure is a
rule every recent merge follows. A note is a judgement call merged sources disagree on:
printed, never failing.

> ⚠️ A note is not optional. The skill's verify phase asks for every `NOTE` to be acted on
> or explained in the summary. A green exit with notes printed is not a clean run.

> ⚠️ Decide fail or note by calibration, not by how sure the review sounded. Run
> `scripts/calibrate-rules.sh "<message text>"` before a new rule ships: if a recent merge
> kkantan approved fails it, the rule is too broad, so narrow it, drop it, or make it a note.
> The procedure is in the root `CLAUDE.md` section 9, "How a rule gets into this file".

> ⚠️ Every rule needs failing and legitimate passing cases in `scripts/tests/`: one case it
> catches and one legitimate case it lets through. The pass case is what stops the rule
> from widening later. The tests share module-level `failures` and `notes` lists; a test
> asserting on notes must clear them first, as `test_unstated_exclusion_is_noted` does.

> ⚠️ A test that exists can still be unable to fail. On 2026-11-20, switching each `fail()` and
> `note()` off in turn left 38 of 85 rules passing every test, the source.json, icon, README
> row and Rust line rules among them; `SurvivingMutantTests` now covers the general ones.
> `scripts/check-rule-tests.py` repeats that run and fails on any new survivor, and
> `scripts/ci-gates.py` and the pre-push hook run it when the checker or its tests change. It must delete
> `__pycache__` before each run: two same-size mutants written in one second share a cached
> `.pyc` and read as survivors, which put the first count at 36 with the wrong rules.

## Filter rules

`check_filters_json` (`scripts/check-sources.py:170`) fails a sort default the framework
already uses, `usesTagStyle` beside `isGenre`, and a check filter shown in the header. It
notes a `check` filter that puts a 6+ word sentence in `title` without setting `name`
(`scripts/check-sources.py:215`), a multi-select that is not a genre filter and leaves
`canExclude` unstated (`scripts/check-sources.py:222`), and a sort filter that is not first
(`scripts/check-sources.py:227`).

`check_commercial_control` (`scripts/check-sources.py:160`) fails a filter or setting that
names prices, sales or purchases, except chapter visibility controls.

> ⚠️ Genre and tag-style lists are skipped there: they name the site's own tags, and yaoi.me's
> "Salesman" tag failed the check before the `usesTagStyle` exemption.

`check_settings_json` (`scripts/check-sources.py:250`) fails a `hide…`/`show…` adult switch whose
default shows adult titles on a source rated 1, and fails a `contentRatings`-style multi-select on
a source rated 1 that enables explicit adult levels by default or defaults to `"safe"` only while
`"suggestive"` is in `values` (`scripts/check-sources.py:281`). `check_cards` notes an image scroller left
without a width, and an Option that is unwrapped and wrapped again
(`if let Some(q) = q { qs.push("search", Some(&q)) }`, the `OPTIONAL_REWRAP` pattern).
`check_source_json` notes a listing name that ends in "Chapter Updates" or "Added Titles".

> ⚠️ The optional-rewrap rule is a note because eight merged sources still do it, MangaDex
> among them (calibrated on 2026-11-17). kkantan asked for the fix on #908 and pushed it
> themselves on #905, so don't promote it to a failure without a fresh calibration. Its
> pattern needs the `if let` and the wrapping call on consecutive lines; a value that is
> transformed on the way (`Some(&q.to_lowercase())`) is not a rewrap and must stay clean
> (`test_optional_rewrap_is_noted`).

> ⚠️ The listing-name note asks for the site's own titles, not for short names. kkantan's
> only comment on #902 was "we should match the titles from the site", and VyManga's
> listings ("Latest Update", "New Release") are the site's. Read the note as "check what
> the site calls it" (`test_long_listing_name_is_noted`).

> ⚠️ `check_cards` notes a stable sort (`sort`, `sort_by`, `sort_by_key`) unless the line above
> it says why with the word "stable", from kkantan's suggestion on #911 ("stable sorting usually
> isn't necessary and is more expensive"). Ties that must keep the page's order are the reason
> to keep one, as in the toonz template's featured and newest rows. 27 merged sources sort
> stably (calibrated on 2026-11-20), so it stays a note (`test_stable_sort_is_noted`).

> ⚠️ It also notes a `?` written straight after a lowercase url variable inside `format!`
> (`QUERY_APPEND`), from kkantan's comment on #910 that MKissa's image helper "assumes the url
> doesn't already have query parameters". A constant base (`{BASE_URL}/search?`) or an
> anonymous `{}` placeholder is not matched, and a variable that is only a path segment can be
> (`{slug}?`); read each note and either join with `&` or say why the url never has a query in
> a `//` comment above that mentions the query, which clears the note (Swarm's fixed paths do).

> ⚠️ `parse_date` with a format ending in `'Z'` is noted (`UTC_DATE`, kkantan on #916): it parses
> a UTC timestamp in the device's time zone, and `parse_date_with_options(..., "en_US_POSIX",
> "UTC")` is correct. Merged Asura Scans, NovelBuddy and our own NovelArchive and Kagane still do
> it, so it is a note. Passing `chrono`/`strftime` `%` specifiers (`%+`, `%Y`, `%m`) to
> `parse_date`, `parse_local_date` or `parse_date_with_options` fails (`STRFTIME_DATE`,
> `scripts/check-sources.py:484`, zero merged counterexamples): iOS `NSDateFormatter` uses Unicode
> UTS #35 and returns `None` at runtime even when `aidoku-test-runner` succeeds (see [[mangapill]]).
> `check_filters_json` also notes `"ids"` arrays that repeat `"options"` verbatim
> (`scripts/check-sources.py:223`, calibrated with one merged counterexample on #899), and
> `LEGACY_SOURCE_VERSIONS` in `scripts/check-upstream-scope.py:29` (shared with
> `scripts/pr-branch.sh:99`) lists every `Aidoku-Community/legacy-sources` ID with its version: ports start at
> `legacy + 1` (`en.mangakatana` v3 → v4; see [[mangakatana]]) so installed devices receive the
> update, on the fork too (`check_legacy_version`), after Omega Scans was published at v1 over v3. A rating select (`contentRating`-style key) that defaults to Erotica,
> Explicit or another adult level on a source rated 1 fails; the switch rule alone missed Toonz.

> ⚠️ With `--base`, every template the push changes also gets the per-file Rust rules
> (`check_rust`), as its sources do; the toonz template's stable sorts were missed before. Untouched
> upstream templates are not checked, so their backlog stays out of a run.
> 10 merged sources match (calibrated on 2026-11-20), so it is a note
> (`test_query_appended_to_a_url_variable_is_noted`).

> ⚠️ The sort-first rule is a note, not a failure: 47 merged sources put the sort later,
> including en.hentai2read, which kkantan approved this month. Don't promote it without a
> fresh calibration.

> ⚠️ The `canExclude` note asks for an explicit `false` although false is the app's default.
> kkantan asked for it on two PRs, and upstream's backlog still notes. Don't "fix" the note
> by deleting a stated `false`; that brings the note back on our sources.

> ⚠️ Five `check_api_use` notes came from the obsidian template's misses
> (`scripts/check-sources.py:554`): an `Option` pushed without an `is_some()` guard in the three
> lines above (a `None` sends a bare key), an inherent `into_manga(self)`, a
> `NaiveDateTime::parse_from_str`, a trimmed search query (a trim followed by `strip_prefix`
> passes, for pasted links) and a `.filter(|url| !url.is_empty())` that may drop page links.
> Merged sources hit each one (6, 4, 2, 14 and 6 on 2026-12-04), so they stay notes. The
> empty-query failure now matches `query.map(str::trim)`, which its old pattern skipped.
> `check_api_use` also notes `BTreeMap` without an ordering comment (`scripts/check-sources.py:583`,
> from kkantan's `aidoku::HashMap` suggestion on [[atsumaru]]) and appending `' (Novel)'` without an
> `ends_with` guard for that label (`scripts/check-sources.py:594`, from [[madara-template]]; [[dante]]
> guarded `[Novel]` and appended `(Novel)`), while `check_patch_versions` notes three-part patch
> versions on crates.io dependencies (`scripts/check-sources.py:909`), in reviewed templates too.
> `check_naming` notes a free function used once in `lib.rs` or `models.rs`, except one serde names
> in a string; 14 merged sources keep one in `models.rs`, so that half stays a suggestion.

> ⚠️ A template consumer's `lib.rs` that hands the template `""` gets a note
> (`scripts/check-sources.py`): the obsidian consumers once used it for "no heading" and "no
> selector", which the owner corrected to a template-owned `Row` enum. Nine merged consumers
> pass an empty string on 2026-12-04, so it stays a note; it reads only a `Cargo.toml` that
> paths into `templates/`.

> ⚠️ `check_naming` notes a column-0 free function in `lib.rs` that the crate calls once
> (`scripts/check-sources.py:704`, kkantan on [[mangakatana]]: "I would personally put this inline
> in `get_page_list`, or in `helpers.rs`"). It skips functions the single-call wrapper note already
> named, and has no length limit because the flagged `chapter_request_url` was 13 lines. Seventeen
> merged sources match (calibrated on 2026-12-09), so it stays a note
> (`test_free_lib_function_used_once_is_noted`).

## Descriptions and review notes

`check_descriptions` (`scripts/check-sources.py:668`) fails `escape_markdown` in a details
description, or in a function whose name says it builds one, unless a comment within the three lines
above says the text is plain. With `--upstream` it is a note: four merged sources of ours still
escape (calibrated on 2026-12-23).

> ⚠️ kkantan's comment on [[mkissa]] ("don't we want to display markdown in descriptions?") was a
> prose row for weeks while `en.baetoon`, `en.lgbtoon` and `multi.swarm` went to `main` escaping
> theirs, and another row still read as if details were always escaped. Another assistant then
> changed a test to expect the backslashes. A review comment that can be detected belongs here in the
> commit that records it, not only in `standards.md`.

`REVIEW_NOTES` (`scripts/check-sources.py:351`) is a table of patterns and messages for review
comments one regex can find: a hand-built empty page, `let mut x = x;`, a guard on pages after the
first, `Safe` for a false adult flag, a linear `tags.contains` before each push, `.reverse()` before
`into_iter`, owned filters or dates on a helper, host allowlists, and `.attr(..)` defaulted to an
empty string. `check_filter_handling` (`scripts/check-sources.py:683`) notes a sort that shows the
ascending arrow when the code never reads it, and `check_settings_json` a footer with more sentences
than its group has settings.

> ⚠️ These are notes because recent merges still do most of them (`attr` defaults 34 times, owned
> parameters 18, footers 21 over 217 merged sources). Add a row to the table with a failing and a
> passing case in `test_review_notes`; recalibrate before promoting one.

## Version bump

> ⚠️ The bump rule runs only with `--base` (`scripts/check-sources.py:849`), comparing
> the source's version with its version at that ref. A plain run never reports a missing bump.
> A source new since the ref has no file to compare and passes.

## Review command and agent hooks

`scripts/review-source.sh <id>` runs the gates with live tests, this checker, the site address
check (`scripts/check-site-url.py`, failing when `source.json`'s url redirects to another host;
`scripts/review-source.sh:23`), `upstream-usage.py`, the upstream scope of the source's branch,
and prints the section 3 rules as a checklist, then stamps the result with a hash of the
source's files (`scripts/agent-hooks.py:286`). Both
`.claude/settings.json` and `.codex/hooks.json` call `agent-hooks.py`: `pre-edit` points the first
edit of each source or template per session at the workflow, and `stop` blocks the end of a turn
while a changed source fails this checker or has no passing stamp for its current files
(`scripts/agent-hooks.py:261`). The pre-push hook runs each changed source or template's `review_` tests, including a template's test-module clippy gate. `pre-bash` refuses a `git commit` outside `scripts/commit.sh`, prints section 3 before a push
or `pr-branch.sh`, and `digest` prints section 0 after a compaction.

> ⚠️ A commit inside a helper script is invisible to a check on the command line alone: a
> scratchpad script's `git commit` once skipped the documented form. `pre-bash` reads every
> `.sh` a command runs outside `scripts/` and `.githooks/` (`scripts/agent-hooks.py:139`), so
> keep tooling that commits on purpose (`pr-branch.sh`) inside those folders.

> ⚠️ Every hook swallows its own exceptions so a bug cannot stop work, which made the commit
> guard fail open: it built its refusal from section 0 first, and an unreadable `AGENTS.md`
> raised before the deny was printed. The refusal is now built without the rules text, which is
> only appended when it reads (`scripts/agent-hooks.py:163`), and a broken stop check honours
> `stop_hook_active` like a failing one. `test_commit_is_refused_even_when_the_rules_are_unreadable`
> and `test_broken_stop_check_blocks_once_per_turn` fail on the old code.

> ⚠️ Section 3 and the section 6 home rules now live in the skill's `references/standards.md` and
> `references/conventions.md`, not in `AGENTS.md`. The hooks look a heading up in `AGENTS.md`
> first and then in those references (`scripts/agent-hooks.py:123`), and the push checklist reads
> `standards.md` (`scripts/agent-hooks.py:293`); renaming one of those headings silently breaks
> the hook that prints it, so `scripts/tests/test_agent_hooks.py` must keep reading them.

> ⚠️ A rebuilt submission branch sits on a newer `upstream/main`, so a push's `before..after`
> holds other contributors' upstream commits, and the identity check failed on them. The pre-push
> check leaves out `refs/remotes/upstream/*` (`scripts/check-commits.py:44`); our own commits in the
> range are still checked.

> ⚠️ Hook output over about 10 KB is saved to a file and only a 2 KB preview reaches the
> agent, so the full section 3 rows (13 KB) arrived cut off on the first push. The push hook
> prints one line per rule (`checklist --compact`, about 6 KB) and only when the push changes a
> source or template; keep anything a hook adds below that size.

> ⚠️ The stamp covers every file in the source except `target/` and `package.aix`, so `cargo fmt`
> or a bump after the review invalidates it. Run the review last.

> ⚠️ A Stop hook that blocks again on its own retry would loop, so with `stop_hook_active` set it
> only prints the problems. A live-site failure gets reported to the person instead of fixed.

> ⚠️ `.claude/settings.json` is shared and committed. A plugin that writes its own settings must
> use `.claude/settings.local.json`, which `.gitignore` covers; one that rewrites `settings.json`
> can drop these hooks. The repository regression suite now checks the required hook entries
> and attribution settings, so settings changes also need a passing gate run.

## Shared documentation workflows

The `docs-sync`, `docs-lint`, `docs-query` and `docs-status` workflows live in
`.claude/skills/` and are physically mirrored into `.agents/skills/`.
`scripts/sync-agent-docs.py:10` lists them and regenerates the Claude command wrappers;
Codex discovers their named `SKILL.md` files directly. The sync also copies root and
`docs/` instruction pairs (`scripts/sync-agent-docs.py:9`), and `--check` detects drift
without writing. Edit the primary `AGENTS.md` / `CLAUDE.md` pair through `AGENTS.md`,
and the docs pair through `docs/AGENTS.md` / `docs/CLAUDE.md`'s first file.

The shared linter is `python3 scripts/docs-lint.py --root .`. It excludes both docs
instruction files from wiki page validation (`scripts/docs-lint.py:28`), while still
checking ordinary pages for frontmatter, source paths and links. The wiki itself,
`scripts/tests/` and `.githooks/` remain shared. The old `.claude/scripts/docs-lint.py`
entry point forwards to the shared implementation for existing callers.

> ⚠️ Codex's patch hook receives the patch in `tool_input.command`, not a `file_path`.
> `scripts/agent-hooks.py:78` extracts added, updated, moved and deleted paths, resolves
> them against the event's working directory, and reminds for each affected crate.
> `scripts/tests/test_agent_docs.py` executes the configured hook commands with Codex
> payloads; `scripts/tests/test_agent_hooks.py` covers multi-crate and nested-directory patches.

> ⚠️ Local Codex command hooks require a trusted project and a runtime that loads them.
> Cloud orchestration does not run local command hooks. In those environments, install
> the Git hooks explicitly and run the documented review gates yourself. Merely copying
> Claude settings into `.agents/` does not configure Codex hooks.

## Repository and commit gates

`python3 scripts/ci-gates.py --base origin/main` runs commit metadata checks, agent-doc sync,
Python regression tests, offline workflow checks and changed-source rules. The checking and
packaging workflows use its event mode to validate the actual GitHub update range. The pre-push
hook also runs repository checks for tooling-only changes, while retaining source compilation,
verification, review tests and upstream submission scope checks. Packaging checks changed
Rust crates before building. Live-site and device checks remain separate.

`scripts/install-hooks.sh` installs executable commit-message and pre-push hooks, configures
the owner's identity and disables signing. Both clients' configured SessionStart hooks run it automatically;
the shared settings disable commit and PR attribution and session URLs. Pending messages and
raw author, committer, signature and message metadata are checked, including merge parents
and already-pushed commits in the update range. See the root guide for the canonical policy.

Unexpected Stop-hook execution errors block completion. Regression tests cover the actual
installed commit hook, an invalid merged commit that is already on the remote, broken hook
input and the settings and workflow wiring. These checks supplement the existing source rules
and review stamps; they do not replace live tests or manual review.

> ⚠️ Git exports `GIT_DIR` to hooks, and in a `pr-branch.sh` worktree it points at the repository
> being pushed. The script tests build throwaway repositories with plain `git` calls, so run from
> the hook as they were they wrote into it: `core.bare=true`, a temporary `core.hooksPath`, a
> "Guard tests" identity and a test branch (2026-11-06). The hook now runs them from the tooling
> checkout with `git rev-parse --local-env-vars` unset (`.githooks/pre-push:12`), and
> `test_settings_and_publication_gate_cannot_drift` checks that line. After such an accident,
> `git config core.bare false` and `scripts/install-hooks.sh` restore the checkout.

> ⚠️ A lockfile-only change still makes a source "changed", so the pre-push hook and CI run its
> full rules and the fork's extra lints. Moving the 18 old aidoku-rs locks at once surfaced 30
> unrelated failures (2026-11-06), so `check_lock` instead fails each stale lock when its source is
> next edited (`scripts/check-sources.py:946`).


> ⚠️ The Source tests workflow selects changed templates and their consumers, and manual
> runs accept `templates/<name>` alongside source IDs. Selecting only dependent sources
> leaves a template's own parser regressions unexecuted. `scripts/tests/test_template_tests.py`
> runs the workflow's actual selection step against a temporary repository to cover both modes.

> ⚠️ After publication, review-source compares against the same origin/main snapshot. An
> unchanged source and its path dependencies need no second bump. Changed source or template
> files still require one; the version checker tests both cases.

> ⚠️ Template submissions use the tooling checkout's hook but must pass `--repo` for the
> submission worktree and `--upstream` to the source checker. Otherwise the hook checks the
> fork's unrelated history and reports unrelated consumers as failures. `fix-ken` maps to `obsidian`
> in `template_for_branch`. Upstream dead-source removal branches (`remove-dead-sources`,
> `chore/remove-*`) are validated against `upstream/main` via `inspect_removal` in
> `scripts/check-upstream-scope.py` (allowing only complete deletions under `sources/<id>/` with
> no merge commits) and skip fork archive checks, while registered multi-source URL update
> branches (`update-urls`, `inspect_multi_update`) require every changed crate to exist in
> `upstream/main` and bump `version` by `+1`.

> ⚠️ An HTTP 522 from a source request does not establish a global site outage. Compare
> direct requests, a fresh browser session and the device report. Keep the origin-timeout
> response distinct from a Cloudflare 403 challenge; changing parsers does not establish
> that either server-side failure is fixed. HTTP regressions cover 522 alongside other errors.


VineTheme public contracts now run for template/consumer changes, including clean `fix-vine`
worktrees. They cover the reported empty reader and duplicate first home card, byte-length
novel text, complete chapter paging, locked defaults, live-shaped filter requests, compact
cards, site row order and timestamps. See [[vinetheme-template]] for the evidence boundary.
The current upstream Vine implementation is the known failing baseline for these bug fixes;
merged calibration still runs Keyoapp and MangaThemesia, and candidate CI runs all selected
contracts. Its spacing and dynamic tag capability rules also have Python guard regressions.
The Iken review protections remain in place, including standard test scaffolds and isGenre.
The empty-string allocation note (`scripts/check-sources.py`) checks comment-stripped source
bodies across line breaks so both `Some(x.into()).filter(...)` and `.map(|x| x.into()).filter(...)`
are reported before `is_empty()`. `check_rust` also notes `DynamicFilters` or `DynamicSettings`
implemented in `lib.rs` alongside `home.rs` instead of `filters.rs`
(`scripts/check-sources.py:773`; four merged sources still keep them in `lib.rs`, calibrated on
2026-12-01), and notes `Chapter.url` or `Chapter.language` set on a home row in `home.rs`
(`scripts/check-sources.py:783`, from kkantan's review of [[onisaga]]; merged [[mkissa]] sets
`Chapter.url` there). `scripts/upstream-usage.py` maps chapter-fetching helpers (`scope_chapters`,
`fetch_chapters`, `get_chapters`, `load_chapters`) to `chapter_list` and matches guarded
`FilterValue::Select { id, value } if !value.is_empty() && id == "genre"` arms as tag search.


Madara now uses the same portable contract runner for clean submissions and fork consumers.
Its five contracts cover dynamic genre IDs with page 2, blank genre names/IDs, complete image
and novel readers from keys, malformed pages and HTTP status errors, and details-only/chapter-only/combined updates.
The fork template also covers lock visibility, relative/blank lazy attributes, chapter names,
invalid identity, synopsis emphasis and safe encrypted-data parsing. Existing merged Madara
is a known failing baseline for these fixes; candidate contracts must pass. Upstream advisory
notes are not automatically failures or a reason to rewrite unrelated consumers.
