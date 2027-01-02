# Tests

The `### Tests (verified)` part of section 1 of the root `AGENTS.md` / `CLAUDE.md`, kept here
whole: what the live tests cover, how to run them, and what the test runner does differently
from the app.

`aidoku-test` plus aidoku's `test` feature (which disables the panic handler) are
dev-dependencies on ~129 sources — the scaffold adds them. Tests go in `src/test.rs`,
declared in `lib.rs` as `#[cfg(test)] mod test;`, and are marked `#[aidoku_test]`;
`en.mangakakalot`, `ja.senmanga`, `ja.soraraw`, `ja.spoilerplus` and `en.chikari` (inline in
`lib.rs`) have real ones upstream; the sources in section 17 had them here, kept in `main`'s
history. They hit live endpoints and assert
on actual results — pinned keys, whether a url resolves, whether a listing comes back sane,
whether each setting and filter actually narrows what the site returns.

**Write them for every new source.** Most of what went wrong in #735 would have shown up in
one. Cover browse paging, every sort and filter, each content rating on its own, a cleared
multi-select setting (must show nothing), a filter overriding its setting, details, a
chapters-only update, pages, deep links and a key the site doesn't know. Check results against
the site's own data rather than only for being non-empty. Name no other sources, clients or
groups in test data. **Tests stay on `main`:** `scripts/pr-branch.sh` leaves `src/test.rs` and
its `#[cfg(test)] mod test;` line out of the submission and fails if either reaches it. Upstream
doesn't require tests (`en.toonkotsu` went up without them); the dev-dependencies stay, as on
most upstream sources.

Running them:

- Install the runner once: `cargo install --git https://github.com/Aidoku/aidoku-rs
  aidoku-test-runner`. It links the system fontconfig and freetype, so install their headers
  first (`libfontconfig-dev libfreetype-dev` on Ubuntu). `.cargo/config.toml` inside each crate
  sets the `wasm32-unknown-unknown` target and `aidoku-test-runner`, so run `cargo test` with the
  working directory set to `sources/<id>` (running `cargo test --manifest-path ...` from the repo
  root misses the crate's `.cargo/config.toml`); `scripts/verify-source.sh <dir> --test` runs the
  gates and then the tests. `cargo clippy --tests --target wasm32-unknown-unknown -- -D
  warnings` lints the test module, which the plain clippy gate skips.
- `verify-source.sh` also lints the test module when a source has one (`cargo clippy --tests`),
  with the same dead-code lints as the source (section 8).
- `.github/workflows/test.yaml` (**Source tests**) runs them for every source and template a push to
  `main` changes, and on demand from the Actions tab for named ids, or every crate with
  tests when none are named. It is a report, not a gate: the tests call the live site, so a
  red run can be the site or the network. Read the failing assertion before blaming either.
- The runner simulates most of the app, not all of it: WebView calls return `-1`, and the
  layout of a home page or how a component renders can only be seen in the app.
- To try a web view script outside the app, run `scripts/check-webview.py` before giving the owner
  a build. It opens the page in a WebKitGTK view that is never added to a window: like the app's, it
  is hidden, has an `innerWidth` of 0 and draws no frames.

  ```sh
  apt-get install -y gir1.2-webkit2-4.1 python3-gi xvfb
  xvfb-run -a /usr/bin/python3 scripts/check-webview.py sources/en.webnex/src/reader.rs CAPTURE_SCRIPT \
      https://webnex.cc/read/<chapter> --result "window.__aidokuPages ?? 'pending'"
  ```

  Run it with `--without-script` or the failing version first and see it fail. Chromium passed
  `en.webnex` v33 while the app and this both loaded nothing. As root, set
  `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`. It is WebKit but not WKWebView, so the owner still
  tries the build in the app.
- `scripts/tests/test_hidden_webview.py` needs no site: it fails a source or template that adds a user
  script without making frames run in that view. It skips without WebKitGTK;
  `.github/workflows/webview.yaml` (**Hidden web view**) installs it and always runs the test.
- The runner sends `Aidoku/1 CFNetwork/...` where the app sends its web view's browser user agent
  (`aidoku-host.md`, Network), so a site can answer 403 here and 200 in the app (verified on
  `en.mythtoons`). Don't set a user agent in the source for that. A site can refuse the runner's
  connection whatever user agent it sends (`en.atsumaru`: 200 from `curl`, 403 here, same string). Change `DEFAULT_USER_AGENT` in a
  scratch copy of aidoku-rs `crates/test-runner/src/imports/net.rs`, build it, and point
  `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER` at the result.
- Tests that hold a large response crawl in a plain `cargo test`: with debug assertions on, the
  allocator (`talc`, `scan_for_errors`) rechecks its whole heap on every allocation. Set
  `CARGO_PROFILE_TEST_DEBUG_ASSERTIONS=false`, as `verify-source.sh --test` and `test.yaml` do
  (`en.cyrisia`, a 20 MB library: 18 tests in 25 seconds, unfinished after 7 minutes without it;
  integer overflow still panics). The app's release build never has the check.
- The runner's `parse_date` converts the format to chrono's and drops quoted literals and
  fractional seconds, so an ISO format such as `"yyyy-MM-dd'T'HH:mm:ss.SSS'Z'"` (the app parses
  it, `en.novelbuddy` ships it) returns `None` there (verified on `en.novelarchive`). Check such
  dates in the app, not with an assertion. It also needs a time in the format: a date-only one
  such as `"MMM d, yyyy"` returns `None` there for every input, while `"MMM d, yyyy HH:mm"`
  parses (verified on `en.grimscans`), so assert only relative dates ("6 hours ago").
- A listing opened from a home row is checked against the site's own View all page, not the
  row: WebNex's "View all" pages start with different titles than the rows they belong to, on
  the site itself. Streamed home shelves sometimes arrive short, so compare only the cards both
  lists have, and keep `review_` tests off code paths that make requests.
- The runner stores an `Element` made with `Element::try_from(node)` as a plain node, so its
  `tag_name()`, `html()` and other element calls return `None` there (`store.rs`,
  `as_html_element`), and a `child_nodes` walk sees only text. Take text from `child_nodes` and
  elements from `children()`, pairing each element node with the next child, as `en.novelbuddy`,
  `en.chikari` and `en.novelarchive` do; those elements work in the runner and the app alike. A
  document's own `child_nodes` is empty too, so walk from a selected element.
- The runner keeps a default that is set to `DefaultValue::Null` (its `set` fails to read the
  empty value and returns before storing), so a test that resets settings that way inherits
  the last test's values. Write each default out, `Bool(false)` or an empty `StringArray`
  (verified on `multi.mangaball`).
- The runner parses selectors with `scraper`, which rejects jsoup's `:contains(…)`, so a whole
  selector list containing one returns nothing there (the mangathemesia template's status, type,
  author and genre selectors; verified on `en.kingofshojo`). The app's SwiftSoup supports it, so
  check those fields in the app and test such filters by how they change the results.
- `Element::next()` found no `dd` after a `dt` in the runner once whitespace sat between them,
  while a fixture without the whitespace passed (verified on `en.vymanga`'s live series page).
  Pair label and value lists by position (`select("dt").zip(select("dd"))`), which reads the
  same in the runner and the app, and keep the site's whitespace in fixtures. Where `next()` is the
  clearer code, as kkantan asked for on #1043, leave the whitespace out of that one fixture and say why:
  the app's `next()` is `nextElementSibling` and skips it.
- `ElementHelpers::text_with_newlines()` re-parses the element as a fragment and reads its
  `body`, which the runner's fragment lacks, so it returns `None` there for every input (verified
  on the madara template, whose descriptions use it). The app's fragment has a `body`, so check
  those descriptions in the app rather than asserting them. To parse an HTML string in a way
  both can test, wrap it in `<div id=text>` and select that, as the obsidian template's
  `html_text` does.
- A generated or regenerated test file is unformatted until `cargo fmt` runs in the crate that
  owns it. Format that crate last, after any script that rewrites it: the pre-push hook refused
  an obsidian push whose template `test.rs` had been regenerated from a consumer's directory.
- Sites behind Cloudflare can refuse the sandbox outright (403 "Attention Required" for curl
  and headless Chromium alike, `en.novelarchive`). Their live tests then fail on the network, not
  the code; read the site through Firecrawl and say the live suite could not run. Firecrawl strips
  the tags from HTML inside a JSON response's strings, so read such markup from the page that
  renders it (`en.novelarchive`'s mirror chapters looked like plain text that way).

For behaviour only the app shows, `aidoku logcat` starts a log server; enter its url in the
app's Advanced settings under Log Server and every `println!` from a device on the same
network streams to the terminal.

Treat live HTTP diagnostics as evidence, not a reason to skip a failure. Source tests keeps
offline `review_` contracts separate from live suites, preserves logs and reports observed
Cloudflare challenges/origin timeouts while retaining nonzero exits. Compare direct requests
with fresh page evidence before changing a parser or declaring a site globally offline.
Do not claim a live test passed when network access or WebView support prevented execution.

Before blaming the source for a live failure, check the site's own output for the same thing.
A browse round trip that finds a series on both page 1 and page 2 failed on Zin Manga and
ZazaManga because the sites' own `/page/1` and `/page/2` list the same series (2026-12-04);
a site that redirects every page elsewhere (Gourmet's Ko-fi) fails every live step. Report the
evidence (the site's two pages, the redirect target) with the failure; never loosen the
assertion or drop the test to make it pass.
