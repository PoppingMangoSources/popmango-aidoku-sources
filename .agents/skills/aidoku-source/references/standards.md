# Review standards

Section 3 of the root `AGENTS.md` / `CLAUDE.md`, kept here whole: every rule a review comment,
an owner's correction or our own miss put in place, with the evidence quoted. **F** fails
`scripts/check-sources.py`, **N** prints a note, **R** is read in review. The root file keeps the
hard rules (section 0); read this file against the diff, row by row, before every push of a
source. `scripts/agent-hooks.py checklist` prints its rows as a checklist.

Our own reviews first, then what kkantan asked of other contributors. `scripts/check-sources.py`
catches the mechanical ones; `scripts/review-contracts.py` tests template behavior through public APIs.
The rest are for reading the diff.

**Before every push of a source, read this whole section against the diff, row by row.** A
rule here was broken again after it was written down: `en.atsumaru` went to `main` showing
"Manhwa · ★ 8.3" under every home row, and a pasted-link search returned a series' full
details. Passing CI doesn't mean a rule was followed; the owner found these in the app.

Each of these was a real comment. They generalise.

| What was flagged | The rule |
|---|---|
| Madara keys were normalized to a forced trailing slash, which would rewrite saved keys on every consumer already upstream (owner's correction of an automated rewrite) | Keys keep the site's own form, as each link prints it, so cards, chapter lists and deep links agree without rewriting merged consumers' keys. A key format change needs `breakingChangeVersion`. `review_deep_links_take_any_chapter_slug` covers both forms. |
| Madara accepted blank genre IDs and COCOMIC accepted whitespace-only title attributes (our own audit) | `Element::text()` already trims; validate its result without trimming again. Trim raw attributes before validating required names or IDs, and skip malformed entries. Apply the same validation in custom consumer overrides; keep genre options paired with their IDs. Parser contracts cover this semantic rule; a regex alone cannot prove it. |
| Search returned tags + descriptions | Search/listing results carry **key, title, cover** and optionally status and content rating. Everything else is filled in by `get_manga_update`. |
| Short synopses disappeared without an expand control (Keyoapp review) | Read the synopsis content in both short and expandable layouts; expansion markup is optional. Test both layouts and an absent/empty synopsis. |
| Combined credits and duplicate names reached the app (Keyoapp review) | Split the site's verified credit separators, trim names, omit blanks and deduplicate within each role while preserving order. Keep author and artist roles independent. |
| VyManga home slides showed `--` as the author of Killing Stalking and Solo Leveling ("I think the `--` placeholder may need to be filtered out", kkantan, #996) | Drop the site's no-credit placeholder (VyManga's `--`) in the shared credit helper, so details and home both omit it. Keep a check you remove in a cleanup unless the capture shows the placeholder is gone. (inferred) |
| A comment containing "Author" became a title's author (Rage review) | Keep author and artist selectors inside metadata rows. A text match over a container holding comments can mistake prose for metadata. An impossible author returning no results does not establish useful author search; omit that filter when the site has no author metadata. |
| A webtoon labeled "Manga" opened right-to-left (Rage review) | Use a small optional viewer override for a source with mislabeled types. Default it to no override so other template consumers retain their existing mapping. |
| Novel emphasis was stripped to keep an older app minimum (shared-template review) | Preserve inline bold/italic while keeping paragraph and line-break boundaries. Adjacent nested spans must keep every closing marker, not only the last one. If the shared reader imports `child_nodes`, every dependent package needs `minAppVersion` at least 0.8.3, including image-only consumers. Check the current consumer list, bump changed existing submissions and verify every package. |
| Home rows showed "Manhwa · ★ 8.3" (our own miss, `en.atsumaru`) | The same rule covers every card: search, listings, `Scroller`, `MangaList`, `MangaChapterList` and a pasted-link result. Build rows as `Link::from(compact Manga)`, never with a `subtitle`. **Only `BigScroller` shows details.** |
| Big scroller descriptions showed `life\, while` and `\[Domestic` (our own miss, `en.novelarchive`) | Never escape a `BigScroller` description: it is shown verbatim, so give it the site's own text (section 6). Details are escaped only when the sampled text is plain (the MKissa row under #910); this row used to read as if details always were. |
| WebNex showed rank and readership as a synopsis and dropped streamed titles | Leave the hero description empty when the feed has no synopsis. Compare ordered keys for every row against the rendered or reassembled response, including titles split across fragments. |
| WebNex preset choices were above the numeric input and had an unwanted Any option (owner correction) | Keep presets after their typed input. When no neutral choice is shown, an explicit empty-string select default keeps every real preset selectable; app `SelectFilter.resolvedDefaultValue` otherwise takes the first ID. Cover the resource order/default with a `review_` regression. This is a source UI choice, not a universal ban on Any. |
| WebNex gained an unwanted typed Tags advanced-search field (owner correction) | Omit WebNex's typed Tags control and remove its unused parser arm. Keep the existing selectable genre/format/theme filters and detail tag taps. This is the owner's source-specific choice, not a general ban on tag text filters. |
| MangaBall's bold text became literal markers after loading chapters (owner's screenshots) | Escape a description only when the sampled ones are plain text (the MKissa row under #910). Preserve existing API Markdown on details, as merged MangaDex does; partial and final updates must keep the same description. BigScroller renders plain text and cannot display Markdown emphasis. |
| A chapter escaped whole, one paragraph of 600 hard breaks, crashed the app with a stack overflow (our own miss, `en.novelarchive`, crash logs) | The scroll reader's MarkdownUI joins every inline node of a paragraph into one SwiftUI `Text` with `+`, and the crash logs show the main thread's stack running out at about 650 levels. Make each line its own paragraph and join them with blank lines, as `en.atsumaru` and `zh.wenku8` do. cmark makes every backslash escape a node of its own, so `escape_markdown`, which escapes all punctuation, can still overflow a long line (mirror chapters run to thousands of characters on one line); `en.novelarchive` escapes only Markdown syntax for chapter text. `check-sources.py` fails `PageContent::text(x.escape_markdown())`. |
| A "chapter" invented for `MangaChapterList` from a feed with no chapters | Use `MangaChapterList` only when the feed carries a real chapter; otherwise the section is a `Scroller`. |
| Clearing a filter was tested by comparing two live latest-update snapshots (Nyx retry) | Compare cleared and unset filters with the same stable sort. Keep request failures distinct from order changes between requests; diagnostics name the failing sort/direction. |
| Optional home enrichment touched a ranking row (Iken recheck) | Limit chapter enrichment to named release sections; preserve ranking components and test one series appearing in both featured and release rows. Preserve available HTML tags/rating/viewer when the optional API metadata omits them. |
| Latest releases passed a heading-only test but displayed cover-only rows (owner's Iken screenshots) | Test real chapter keys/numbers/timestamps and pinned titles missing from optional API enrichment. Every latest component remains MangaChapterList when the HTML supplies actual chapters; a missing enrichment match cannot downgrade the row. |
| A legacy API omitted new series and returned escaped descriptions (owner's Eternal screenshots) | Verify the reported positive titles against the current site, including chapter inventory and displayed synopsis. A plausible API response and one old title passing do not establish freshness. Keep an obsolete API only for legacy-key compatibility after a site migration. |
| A pasted link answered with the full series | Look the series up the way a search card is built — one compact request — and fall back to text search when it isn't found. |
| Explicit `"default"` on a sort filter | Don't set what the framework already defaults to. |
| Small favicon assets looked blurred after resizing (Hijala/Sana icons) | Prefer the site’s original high-resolution logo over its favicon. Check natural dimensions before downsampling; do not upscale a small favicon. Verify the final opaque 128×128 icon visually with margin around the artwork. |
| Icon filled the whole canvas | Leave margin; aim for something closer to the site's favicon. 128×128, fully opaque. |
| Madara’s dark artwork sat on white (#884) | Choose an opaque background that fits the site’s artwork/header. Madara uses its verified `#0e0f13` header colour; do not impose that colour on other sources. |
| A translated-languages filter | If the app's own languages setting covers it, the filter is redundant. Don't ship both a filter and a setting for the same axis unless the filter **overrides** the setting for that search. kkantan asked for that with content ratings (#815); `en.atsumaru` does it for content types too, since readers filter novels and comics per search. A filter that only repeats a setting, or is silently ANDed with it, is the redundant kind. |
| Genre filter presentation | Genre multi-selects show as tags. In `filters.json`, `isGenre` already implies `usesTagStyle` (AidokuRunner decodes the default from `isGenre`), so don't set it there; a `MultiSelectFilter` built in Rust defaults to `false` and must set `uses_tag_style: true`. Tag lists too: NovelPing's 1,728 tags without `isGenre` showed as a long checkbox list instead of searchable tags, as merged `multi.mangadex` and `en.toonkotsu` show theirs; `check-sources.py` fails a `genre(s)` or `tag(s)` select without it. |
| 14 listings | Listings that are just search sorts don't need to exist. Keep the ones home sections link to. |
| A safe API mode still returned adult-tagged titles (MangaBall audit) | Verify flags against tags and apply the same rating classifier in details, featured cards and safe-feed guards. Keep server filtering and pagination, but do not fetch extra pages to fill locally reduced rows. |
| A select default prevented a search from overriding settings (MangaBall audit) | The app omits default select values. Use a neutral source-setting option when all actual values, including Any/Safe Only, must remain selectable overrides. |
| Excluded groups still appeared in latest home chapters (MangaBall audit) | Apply the same group and language rules before choosing a chapter for home and when building the full chapter list. |
| Sorting returned HTTP 200 but the app could not decode the page (MangaBall correction) | Validate every sort direction through the source decoder. Capture legacy scalar/list variants and incomplete identities; preserve valid card order and pagination, reject untitled cards, and keep details failures meaningful. HTTP success or changed result IDs alone do not prove source behavior. |
| Adding a template dependency left consumer lockfiles stale (Scythe review) | Refresh every direct and transitive consumer’s `Cargo.lock`, then verify each with `cargo metadata --locked` for its target. Dependency metadata synchronization alone does not require a peer consumer version bump in an upstream submission; code/configuration or behavior changes still do. |
| A helper sat in `lib.rs` | Key/url helpers belong in `helpers.rs`. |
| `String::new()` / `Vec::new()` everywhere | `#[derive(Default)]` on the struct, then `..Default::default()`. |
| Temporary vectors before assigning to params | Assign straight into the params struct. |
| Settings lookups outside `settings.rs` | If the source has a `settings.rs`, the `defaults_get` calls live there. |
| `page_size: Some(10)` on home components | **5 max**, for all components — 10 means a lot of scrolling on a phone. |
| Latest Comics used `page_size: None` when it was meant to show five rows (owner's correction) | Use `Some(5)` for a five-row paged list. `None` renders every row vertically; it is not a five-row default (`HomeChapterListView.swift`). |
| Web view urls 404'd | Series and chapter urls need to resolve. Have a fallback if the API's path field can be absent. |
| MKissa v32 and v34 failed every chapter with `JsError(MissingResult)` (owner's logs) | Don't use `WebView::eval_async`: the app wraps it as `await (script)` in an async arrow run by `evaluateJavaScript` (AidokuRunner `WebViewHandler.swift`), and it answered nothing even with an expression (inferred: the wrapper's value is a promise WebKit rejects). Start work with `eval` and poll a string state, as merged Comix and Toonkotsu do. v35 did that alongside a content rule list and a reused page, and still failed in the app, so MKissa went back to v31 (owner's call). The runner stubs web views and Chromium passed all of it, so change one web view behaviour per release and have the owner try it in the app before building on it. `check-sources.py` fails statements passed to `eval_async`. |
| MadaraDex loaded no reader pages in the app although Chromium rendered them | Aidoku's reader web view is an offscreen WKWebView with a zero frame: `innerWidth` is 0, lazy loaders waiting on `IntersectionObserver` never fire and `requestAnimationFrame` never ticks. Give it the template's virtual mobile viewport (`VIEWPORT` in `templates/madara/src/web.rs`), an observer that reports every target as visible, a timer-backed `requestAnimationFrame`, and capture a page's Blob directly instead of drawing it once it is laid out. `scripts/tests/test_madara_reader.py` reproduces the zero frame with a `width="0"` iframe. WebNex v33 missed this row and never loaded a chapter in the app: Next.js reveals streamed parts of a page with `requestAnimationFrame`, so its reader never asked for the pages. A small or zero-size Chromium frame still ticks, so test a web view in WebKit that is never shown (`scripts/check-webview.py`, `testing.md`); `scripts/tests/test_hidden_webview.py` does it for every reader script in CI. `check-sources.py` notes a user script without the timer; merged MKissa needs none. |

Also from the wider repo: **excessive `clone` is the single most common review
comment.** Take `&str` parameters, iterate by reference, and remember `format!`
doesn't need an owned input.

### From #815 (`en.toonkotsu`)

| What was flagged | The rule |
|---|---|
| `language: Some("en")` on every chapter | Don't set a chapter's language on a single-language source. |
| "Does this not support the filtered types setting?" on the latest feed | Every home feed honours the same settings as browse. Find out what the feed endpoint accepts (section 4) before deciding between sending the parameters and filtering locally. |
| Dynamic genres without `supportsTagSearch` | Opt in and handle the `"genre"` select (section 2). |

The fixes went up as a separate `fix(<id>): address review feedback` commit with a
one- or two-sentence body, and each comment got a one- or two-sentence reply.

On approval kkantan suggested, for later, a **content rating filter in search that
overrides the setting** (as `multi.mangadex` has) and a **"Has chapters" toggle**, both
matching the website. Expect the same on any source whose site offers them.

### From #821 (`en.toonkotsu` filters)

| What was flagged | The rule |
|---|---|
| The "Has Chapters" check sat in the filters header | Set `"hideFromHeader": true` on toggles and other secondary options, so the header keeps to the main filters. |
| MadaraDex hid nearly every filter ("why are most filters hidden from the header? type, status, and adult content all at least seem like they could be in the header, since those are typical filters other sources have", #981) | Keep the main selects (type, status, content rating or adult content) in the header; hide text inputs, ranges, match modes and minor selects. `check-sources.py` notes a hidden type, status or adult select; Madara consumers merged in #940 still hide `adult`, so it stays a note. (inferred) |

kkantan pushed that fix to our branch themselves (`chore: hide has chapters filter from header`)
and merged it, so the change reached `main` afterwards as a sync rather than as our commit.
Fetch the PR branch after a review: a reviewer's commit there is the fix to copy back.

### From #827 (`multi.kagane` rework)

| What was flagged | The rule |
|---|---|
| `query.filter(\|q\| !q.is_empty())` | The app passes `None` for an empty search; never test for an empty string. |
| A big scroller with only titles and covers | Fill whatever the listing response already carries — authors, status, rating, tags. Fetch descriptions only if the site gives them without a request per card. |

Merged as `fix(multi.kagane): update for new api and add filters`: one title naming the fix
and the features, lowercase, like other merged multi-change titles.

### From other contributors' PRs

What kkantan asked for on #624, #637, #824, #828, #833 and #835. None of it is site-specific.

| What was flagged | The rule |
|---|---|
| Everything in `lib.rs` | JSON types in `models.rs`, free functions in `helpers.rs`; `lib.rs` keeps the trait impls. |
| "can the librs be skinnier" for the HeanCMS sources, 66 to 136 lines where the middle of the 130 merged template sources is 31 (owner, "u should always do so for templates") | A template source's `lib.rs` holds its params and short overrides. Give the template constructors that keep a home row to one line (`Row::scroller("Top New", Api("/rankings#/new"))`), and put longer overrides in their own module (`home.rs`, `reader.rs`). |
| `fn into_manga(self)` / hand-built `Chapter` in a loop | `impl From<Item> for Manga` (and `Chapter`) in `models.rs`, then `.map(Into::into)`. |
| `AidokuError::message(..)`, `.map_err(\|_\| ..)` on `Request::post` | `error!`/`bail!`. Don't remap a request error: `Request::get`/`post` only fails on a bad url, and `send` already gives a network error. |
| `.string()?` then `serde_json::from_str` | `.json_owned()` or `.send()?.json()`. |
| A hand-written ISO date parser | `parse_date` with a format string. |
| HMAC signing in `JsContext` | Do it in Rust with a `no_std` crate. `JsContext` is discouraged, and its async eval needs an app version most readers don't have. |
| `Home` registered returning `Unimplemented` | Leave the trait out of `register_source!`. |
| `if !needs_details && !needs_chapters` | Never happens; delete it. |
| `query.as_deref().map(\|q\| !q.is_empty())` | `query.is_some()`. |
| `if !included.is_empty()` in a multi-select arm | A multi-select with nothing chosen isn't sent at all. |
| `url.starts_with(base)` then slicing | `strip_prefix`. |
| Matching status strings as-is | Lowercase first; the site's casing varies. |
| A name→id map in Rust for a filter | Put the ids in `filters.json` (`ids`). |
| `canExclude` left on where the API can't exclude | Enable exclusion only when the source handles `excluded` for that filter. It defaults to `false` in JSON and Rust; an explicit `false` is also valid and makes unsupported exclusions clear. |
| A description that can be `""` | `.filter(\|d\| !d.is_empty())` so it's `None`. |
| Two code paths for query and no query | Find the one endpoint that takes both; a site's own search API usually does. |
| Listings that are really search options (Uncensored, Raw) | Make them search filters. |
| Scraping `__NEXT_DATA__` when an API exists | Use the API; check what keiyoushi's source calls. |
| A source on a known theme written from scratch | Make it a template (section 12). |
| A rebranded site added under a new id | Keep the old id and set `breakingChangeVersion` in `config`. |
| `Vec<Regex>` built per call | Compile once in a `static` with `spin::Lazy`; a fixed set is an array (`[Regex; 3]`), not a `Vec`. |
| Pages silently dropped when a per-page key fails | Fail the page list with the error, or return the page unprocessed so the reader sees which one broke. |
| A per-item cache on the source struct | Drop it unless the site makes it necessary; the reference client didn't need it. |
| `"HQ-now"`, `struct Theblank` | The site's own name and spelling, in `source.json` and the struct name. |
| No `minAppVersion` | `"0.7.1"`, unless verify asks for more. |
| Comments marked resolved without a change | Every comment gets a change or a reply; reviewers check. |

### From #819, #825, #840, #842, #845 and #846 (other contributors, October)

Asked again on these, so they are the most repeated: `bail!` over a hand-built
`AidokuError::Message`, listings with only key, title and cover, no empty-query test, no
explicit sort default, `defaults_get` in `settings.rs` even for one switch, helpers out of
`lib.rs`, no neither-flag guard, no `!included.is_empty()` in a multi-select arm, a check filter
hidden from the header, `has_next_page` from the API rather than the length of the page, and no
url read back to fetch data (#840). Resolved threads on #819 and #825 only show to a signed-in
viewer; their rules were read from the fix commits. New ones, marked as in the owner's table
below (**F** fails `check-sources.py`, **N** prints a note, **R** is read in review):

| What was flagged | The rule | |
|---|---|---|
| `#[serde(rename_all = "camelCase")]` on JSON that isn't ("have you verified this?", #846) | Every rename and field name matches a captured response. A wrong rename leaves `#[serde(default)]` fields at their defaults without an error. | R |
| `sort` and `order` sent to an endpoint that ignores them ("this doesn't seem to do anything", #846) | Send only parameters the endpoint honours; probe each with a value that should change the result. | R |
| The sort filter built last, titled "Sort" (#846) | The sort filter goes first, untitled unless the site labels it. 47 merged sources put it later, en.hentai2read among them, so it is a note. | N |
| `hideNsfw` defaulting to `false` with `contentRating` 1 (#845) | A source rated 1 hides adult titles by default; to show them by default, rate it 2. Keep the Rust fallback the same as the JSON default. | F |
| Discover sections in a different order from the site (#845) | Order the home sections as the site's home page does. | R |
| Section titles written "Popular manga updates" (owner's correction on MangaHub) | Write a section title or listing name the source sets itself in title case: "Popular Manga Updates". Small words inside it (a, and, in, of, on, the) stay lowercase, as in "Most Viewed in 90 Days" and "Start a New Series". `check-sources.py` checks English and multi-language sources. A heading read from the page keeps the site's text. | F |
| `.unwrap_or("")` repeated down a chain (zh.suduguu, November: "keep this an optional result. it doesn't make sense for callers to check if the result is an empty string rather than `None`") | Keep a missing value as `None` through the chain and test it with `is_some_and`/`is_none_or`; never default it to `""` for a later check. (inferred) | R |
| A page limit ending a loop with `break` (zh.suduguu, November: "it would be better to return an error here") | When a guard stops work the reader asked for, `bail!` with why, rather than return a shortened result. (inferred) | R |
| Genre exclusion offered on Genz Toons, whose site and keiyoushi only include genres ("are genres even excludable in genz site?", owner's correction) | A filter offers what the site's own control does. Local filtering could exclude, but a control the site lacks is one more thing to review; state `"canExclude": false`. (inferred) | R |
| MKissa's genre and tag exclusion was removed to match the site's include-only panel, then restored (owner's call) | The owner may keep an exclusion the site's panel lacks when the API's own exclusion is probed to work; record that choice and the probe in the source's docs page, and test it against results. | R |
| Eva Scans rated 17+ because its genre list has Adult, Smut and Mature (our own miss, owner's correction) | A source's `contentRating` follows what most of the site carries, not every genre it lists; per-title ratings come from tags. Eva is safe, as keiyoushi has it, while Raven is 2 since adult titles fill every list. A Hentai genre is the exception (the next row): Eva, Thunder and Violet list Adult or Smut and stay 0 (owner's call). | R |
| Scans.GG rated 0 though its genres include Hentai (kkantan: "given that there is a 'Hentai' genre and such, this should be marked as containing nsfw content", 0 to 1) | A source offering a Hentai genre is rated at least 1, however little of the site it covers; Madara Scans is 1 for that reason. | F |
| Comics and novels behind a source setting (#842, also dyphire) | When a setting would switch between two catalogues, make two sources over a template, or make it a search filter. A setting makes readers give one catalogue up. | R |
| `page_url_hd` dropped in a rework (#842) | A rework keeps every field the old code preferred, such as a higher-quality image, unless a response shows it is gone; fall back to the plain one. | R |
| `requiresFalse: "contentType == novel"` on a setting (#842) | A setting can depend on another one's value. Below app 0.9 the dependent toggle isn't disabled, so the code must still check both. (inferred, the author's test) | R |
| A slug looked up by searching the whole series list each time (#840) | Keys hold only what never changes: a slug carrying a date goes stale, and a stale key duplicates the series in the library. Map id to slug in a `HashMap` filled when the list is fetched. kkantan first asked for `id\|slug`, then withdrew it once the slugs turned out to change. | R |
| `ImageScroller` with `width: None` (#819) | Set `width` and `height` when the banners have one size; it smooths preloading. | N |
| A banner linking a series page with `LinkValue::Url` (#819) | Link a series as `LinkValue::Manga` with only the key; keep `Url` for pages that aren't series. | R |
| The two newest chapters of a long series didn't load (#819) | Reviewers read in the app. Before submitting, open the newest chapters of a long series as well as the first. | R |
| A chapter that failed to load returned "(empty chapter)" text (#819, fix commit) | Fail the chapter with `bail!` rather than return placeholder text, and don't skip a fragment that failed. | R |

### From #865, #869 and #872 (November)

| What was flagged | The rule | |
|---|---|---|
| Missing titles became empty strings (#865) | Drop a card without a nonempty title; keep missing values optional rather than manufacturing empty strings. | R |
| Rechecking the host in a deep-link handler (#869) | The app dispatches only matching source URLs. Parse their paths without a redundant host guard. Pasted search URLs are user input and still need an exact base/path boundary; substring hostname checks are insufficient (#865). | R |
| Chapter ids with suffixes were truncated (#872) | Preserve the site's complete chapter key, including hyphens or page suffixes. Chapter-number parsing must not rewrite identity. (inferred) | R |
| Extra helpers and long explanations in `lib.rs` (#872, again on #956) | Put free helpers in `helpers.rs` or inline a single-use operation. Comments explain a non-obvious constraint, not the function body. | R |
| A contributor with both writing and drawing credits lost one role (#865) | Assign author and artist roles independently, so one person can appear in both lists. (inferred) | R |

### From #878, #894 and #899 (other contributors, November)

Read on 2026-11-13 from the PR pages; quotes are kkantan's.

| What was flagged | The rule | |
|---|---|---|
| A listing that repeated the search code ("you could just be calling `get_search_manga_list` instead of duplicating the logic", #878) | A listing that is a search sort calls the search path with that sort. `multi.mangaball` builds both from one `SearchParams`. | R |
| `unwrap_or("[]")` on a parse that failed ("it would be better to propagate the errors", "instead of returning an empty chapter list", #894) | A failed parse is an error, never an empty list or a default. | R |
| `return Ok(MangaPageResult { entries: Vec::new(), has_next_page: false })` (#894) | `MangaPageResult::default()`. `check-sources.py` notes it. | N |
| `.text()` then `.trim()` ("`text()` already trims the result", #894) | Don't trim what `text()` returns. | R |
| `serde_json = "1.0.105"` ("exclude the patch version for dependencies", #878) | Dependencies name major and minor only. | R |
| A doc comment on the page-list function ("this is considered common knowledge", #878) | No comment for what the trait already documents. | R |
| `let mut manga = manga;` (#878) | Mark the parameter `mut`. `check-sources.py` notes it. | N |
| A hand-written percent encoder (#878) | `encode_uri_component`. | R |
| A select filter used for sorting (#878) | Use the `sort` filter type, first in the list. | R |
| A genre select without `isGenre` (#878, #894) | Every genre select or multi-select sets `"isGenre": true`. | R |
| Filter `ids` that repeat `options` (#899) | Leave `ids` out when the site's ids are the option names. | R |
| A metadata selector that also matched chapter badges (#899) | Scope selectors to the metadata area. | R |
| An adult switch off by default on a source rated 2 (#899) | Rated 2 may show adult titles by default; rated 1 hides them (the #845 row). | R |

### From the owner's checks of `multi.mangaball`

| What was flagged | The rule | |
|---|---|---|
| A Relevance sort the site doesn't have, copied from a reference client that omits `sort_by` (owner's screenshot of the site's Sort By list) | Sorts and filters come from the site's own controls, in the site's order and wording. A reference client shows which parameters work, never which options to offer. When the sandbox can't load the search page, ask for a screenshot of its panel before writing `filters.json`. | R |
| Extra fix commits remained after the owner asked to force-push (MangaBall correction) | A new-source submission stays one `feat: add <id>` commit, including after the PR opens, unless the owner explicitly requests separate commits. Fold fixes into the requested history, preserve a backup, verify tree equality and use an explicit-SHA force-with-lease. `--fix` adds a commit, so use it only when a separate commit was requested. | R |
| Shared reader changes landed in the WebtoonClub commit (Toonz owner's correction) | A new template submission puts every shared template change in its first template commit, followed by one source-only commit per consumer. Rebuild the requested history, verify final tree equality and use an explicit-SHA force-with-lease. Existing upstream template updates can still have separate review-fix commits. | F |
| Toonz viewer override copied an unmerged fork branch's inline `mut strip` flag in `details()` instead of matching merged sources' `viewer()` helper (owner's correction) | Before writing any feature or fix — even when adapting behavior from an unmerged fork branch — run `scripts/upstream-usage.py --feature '<regex>'` and read the newest merged upstream sources built the same way (e.g., `en.mkissa/src/helpers.rs::viewer`, `ja.soraraw/src/helpers.rs::viewer`), then match their helper shape rather than scattering flags inline. | R |

### From #900 (Iken and EternalMangas)

Merged on 2026-11-15 (#900) and 2026-11-16 (#905); kkantan pushed one commit to each branch,
the version revert and the optional rewrap above. The Iken template, Hijala and Sana on
`merged-sources` matched the merged crates; EternalMangas differed by the rewrap, now copied
into the archive, and by the tag title-casing that never went upstream; the archive now matches the merged crate and a comment in `helpers.rs` records the dropped helper.

| What was flagged | The rule | |
|---|---|---|
| Eternal's independent rewrite was bundled with the Iken template update | A rewrite that no longer uses a template belongs in its own PR. Keep only necessary API/minimum-version compatibility changes with the shared template, and test the remaining legacy consumer until its migration merges. | R |
| `aidoku`/`aidoku-test` development dependencies were removed because tests were excluded | Retain the standard test scaffold even without test files. Removing fork-only tests does not justify deleting these dependencies. Submission normalization may remove genuinely unused test-only serde_json. Scope checks reject removing an upstream scaffold. | F |
| Genre resource rewrite dropped `isGenre` | Preserve genre capabilities while changing options, IDs or select types. Eternal's genre select must keep `isGenre: true`. | F |
| Structs, impls, registration and methods ran together | Separate Rust items and methods with blank lines; rustfmt does not insert them. Reviewed Iken/Eternal gaps fail the checker; existing merged counterexamples are advisory elsewhere. | F/N |
| Metadata label lookup could use `:has`/`:contains` | A scoped selector can simplify the walk. Eternal uses `.col-lg-3 li:has(strong)` and exact label-prefix matching. `:contains` was an optional suggestion, not a general requirement; test host/runner support before using it. | R |
| EternalMangas' version raised in the Iken PR ("this pr leaves eternalmangas broken, so the version change should be saved for the other pr"; kkantan pushed `chore(es.eternalmangas): revert version change`) | A consumer a template PR leaves broken keeps its upstream version in that PR, and its own PR carries the bump. | R |
| Hijala, Sana and Hive wiring (kkantan wrote the exact layout as suggestions on #900) | Declare `struct X;`, then `impl Impl for X` with `new` and `params`, then `register_source!`, each item separated by a blank line, and copy the signature the trait gives. (inferred) | R |

### From the Vine reader reports and template audit

| What was flagged | The rule | |
|---|---|---|
| A Next.js chapter metadata object was accepted as an empty reader | Match the reader payload by its access fields and chapter content/pages, not the first object named `chapter`. Empty/missing pages fail; never silently drop one malformed image. Test comics and novels from keys only. | R |
| Inactive image material flags rejected readable pages | Check the site's active protection configuration. Tile/strip metadata can remain when protection is disabled and the site renders the normal imageUrl. Preserve that fallback and test it separately from active protection, redacted pages and missing URLs. | R |
| The first latest-update card appeared twice | Cover and title anchors belong to one card. Preserve the first unique series per row, real chapter numbers/dates, and the site's section order. A section query can include its root; test nested wrappers and sibling rows. | R |
| Hero descriptions showed Flight references or missed embedded metadata | Resolve home descriptions through Flight text rows before converting to plain text. Reuse richer records already on the page; never fetch details per hero card. Shared row ordering and page-size handling stay in the template, with source-specific row declarations. | R |
| An empty HTML synopsis rejected a valid series | Optional descriptions may render to empty text. Omit them without rejecting the series; reject empty content at the reader boundary instead. | R |
| Vine sources invented a Show 18+ Content setting (owner correction) | Do not add adult visibility controls the sites do not offer. Vine sources use contentRating 1, except Diva at 2 by the owner’s request, with no adult toggle or local adult filtering; per-title ratings still describe the returned content. | R |
| A failed pasted-series lookup aborted search | A missing/stale pasted URL falls back to the original ordinary search query, as merged MangaBall does. | R |
| Long novel HTML was a Flight reference | Decode the JSON push strings and resolve byte-length text rows. Raw text may contain newlines and may end immediately before the next row. Do not unescape Flight with chained string replacements. | R |
| Vine home and detail tags appeared in lowercase | Format display-only names from API genres, tags and slug fallbacks as readable title case, consistently across home, details and dynamic filters. Keep filter ids/slugs untouched and test mixed-case duplicates and content ratings. | R |
| Displayed genre names were sent as API slugs | Resolve dynamic tag taps through the fetched genre/tag facets once. A successful response with an ignored or wrong parameter is not a filter test. Static sorts have no ascending arrow when the site has one order. `check-sources.py` notes a sort whose arrow the code never reads. | N |
| A Valir novel card opened its comic edition, then keying novels by the API slug broke the reader (owner's screenshots and logs) | A novel's public slug can equal its comic's, and the reader route answers only on the public slug. Keep public-slug keys; when details for a novel key answer a comic, read the API slug from the novel's own page, as the Paperback source reads its details there. Test a shared-title novel from details through a key-only page list. | R |
| Locked chapters still showed on a library series with Show Locked off (owner's screenshot) | The app shows a library series' stored chapters until a refresh replaces them (`MangaView+ViewModel.swift`, `CoreDataManager+Chapter.swift`). Prove the source's filter with a key-only live test before changing it. | R |

The owner requested `fix-vine` as an explicit template branch-name exception. Its template,
Drake/Elf updates, Valir consumer and new Diva/Kayn consumers are submitted from canonical
upstream. Main publishes every affected source with tests and the normal version bump.
Vine's regression contracts intentionally reproduce the open upstream reader/home defects;
pre-existing Keyoapp/MangaThemesia contracts remain the merged calibration baseline.
See `docs/subsystems/vinetheme-template.md` for endpoint, rendering and network evidence. It merged as #908 on 2026-11-16, and the template and its five consumers are on `merged-sources`.

### From #860 (`en.flamecomics`)

| What was flagged | The rule | |
|---|---|---|
| `impl From<Entry> for Manga` with `key(..).unwrap_or_default()` ("we don't want to return manga objects with empty keys") | A conversion that can fail is a `TryFrom` with an error, never a default key. Lists drop or report the entry that fails; the details path returns the error. | R |
| A "Show Locked Chapters" switch defaulting on | Default it off when the source has no login, since chapters the reader can't open are confusing. The Rust fallback and the JSON default stay equal. | R |

### From #873 (`en.novelarchive`)

| What was flagged | The rule | |
|---|---|---|
| A home row and listing titled "New in the Archive" for the library's default sort ("does this title come from somewhere?") | Name a row after what its feed orders by, checked against the data: compare `created_at` and `updated_at` down the first page. "New" reads as brand-new series, so a sort by date added is "Recently Added" (`en.atsumaru` names it that too), and one by new chapters is "Recently Updated". A title the site doesn't use needs that evidence ready for review. (inferred) | R |

### From the owner's checks of the keyoapp template

| What was flagged | The rule | |
|---|---|---|
| Genz Toon's cover slider showed as cropped banners in the app, while the runner and its `review_` test read it as covers (owner's screenshots) | Don't quote brackets inside an attribute selector (`[class*='aspect-[2/1]']`): the app's selector engine read it differently from the runner's. Select the elements, then compare the attribute in Rust. (inferred, one case) | N |
| V2 Trending Now was overridden with Month despite the site's Today default (owner's correction) | Use Today cards directly for Trending. Fetch Month for Most Reviewed, the owner's explicit choice; do not apply that override to Trending. | R |
| Newly Added fell back to a document-wide grid (owner's review) | Read its own cards or its immediately adjacent grid, then reuse the normal card conversion. An empty section must not borrow another row's cards. | R |
| The Keyoapp V1 section ancestor bound was widened from three to five without evidence (owner's correction) | Keep the three-level walk supported by Mist's headings, and test that a heading cannot capture a card only present at a fourth ancestor. (verified on the live Mist homepage, 2026-11-09) | R |
| Blocked requests looked like missing catalogues or invalid JSON (owner’s CI log) | On fork main, live-tested Keyoapp and MangaThemesia requests use checked fetch helpers before parsing. Image request providers still return unsent requests to the host. Report non-2xx status and log URL, content type and at most 240 body characters. `scripts/test-http.py` checks MangaThemesia's failures with a loopback fixture; Keyoapp's and Iken's fixtures live on `merged-sources`. `check-sources.py` rejects direct requests that bypass the helper. | F |

### From #900 and #905 (iken template, `es.eternalmangas`)

| What was flagged | The rule | |
|---|---|---|
| `.text()` followed by `.filter(\|t\| !t.trim().is_empty())` ("`text()` trims already") | `Element::text()` returns normalized, trimmed text; trim only attributes, `own_text`, `data` and other raw strings. | N |
| `"isGenre": true` after a genre filter's `options` and `ids` | Put `isGenre` before the options and ids. | N |
| `mod settings;` straight above `const URL`, and structs with no line between them ("top level items should have newlines separating them") | One blank line between top-level items of different kinds and between structs; rustfmt doesn't add it. | F |
| `chrono::DateTime::parse_from_rfc3339` ("the built-in `parse_date` should be favored") | The built-in parser with a locale: `parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ssXXX", "en_US_POSIX", "UTC")`, as merged `templates/toonz` and `multi.onisaga` do. Plain `parse_date` passes no locale (AidokuRunner `Std.swift:113`), so the device's calendar applies; this row named it until #948's fix showed that. The runner drops quoted literals, so check the date in the app rather than with an assertion (section 1). Upstream's own Iken still uses chrono for API dates. | N |
| An `if let` chain indented with spaces ("what's happening with the indentation here?") | rustfmt silently leaves an expression it can't fit in 100 columns, here a long `matches!` guard, along with everything around it. Split the long line until `cargo fmt` reformats the block, and read the diff for indentation. | R |
| Banners sized 1920 by 1080 ("ridiculously large… no higher than a standard phone width, around 400px"), and Hive's 400 by 150 "slightly too wide" | An image scroller is at most about 400 wide (merged sources use 300 to 400; Iken's are 340), with the height from the banners' measured ratio. Ask an image host that resizes (`?w=`) for twice the width. | F |
| Sana's stitched pages and Nyx, Vortex and Magus series typed "manga" opened in the paged reader | Open a site's "manga" series and long chapters before mapping types to viewers. Every Iken and VineTheme site's comics are long strips (VineTheme's "MANGA" chapters measured 800 to 900 wide and up to 16,000 tall), so they all open as Webtoon and only novels are Unknown. | R |
| The EternalMangas rewrite rode along in the Iken template PR ("completely separate… better put in a separate pr") | A source that left a template goes up in its own PR (section 1, one concern per PR). | R |
| Vortex's banner row showed three slides, one a cropped cover (owner's screenshots) | The slider mixes cover slides with banner art and renders most slides lazily, without an image or a title. Keep a slide only when the page's series data gives it a `banner`, take the image from that and the title from the link's label, and keep requesting twice the row width. Hive's 2048px script banners request 680px the same way. | R |
| Nyx home tags showed in lowercase (owner's screenshot) | Some sites capitalise tag names only with CSS (`span.capitalize`). Title-case a name that arrives all lowercase, leave cased ones alone, and deduplicate case-insensitively. Merged EternalMangas (#905) does not: it sorts and deduplicates tags as the site writes them. Our `tags()` helper was dropped from the archived copy, which keeps a two-line comment saying it never merged. Genz Toon and Timeless Toons listed every genre filter option in lowercase (owner: "u shouldve capitalized every genres first letter"); filter names are title-cased with the site's values kept in `ids`, and Keyoapp's `tags()` does the same for details and big cards. `check-sources.py` notes an all-lowercase genre list rather than failing it, because merged `multi.nhentai` keeps the lowercase tags its site shows. | R |
| Art Lapsa's Latest Chapters showed two titles with Show Locked Chapters off (owner's screenshot: "shouldnt it fill at least 6 titles") | The Livewire home's list is the twelve newest updates, mostly coin chapters (1 of 12 with a free chapter on Art Lapsa, 9 of 12 on Kitsune Dawn). With `showLocked` off, the row reads the site's own Free tab (12 of 12), and the All list only with it on. Rithar has three free series in all, so its row shows three. Keyoapp V2's recently updated rows likewise mark coin rows with `ru-row--paid`/`data-ch-locked`, not the coin image the template looked for, so locked chapters showed as free on every live V2 site until `recent_chapter` read the attribute. | R |

### From #902 (`multi.mangaball`)

Merged on 2026-11-14. kkantan left one comment, on the listing names in `source.json` ("we
should match the titles from the site"), and pushed the change themselves as `chore: update
listing titles`, the only place `main` then differed from what merged. An earlier reading of
this PR, made from the commit alone, recorded "no review comments" and a rule about short
common names; the comment, read from the review API on 2026-11-17, says otherwise.

| What was changed | The rule | |
|---|---|---|
| The `source.json` listings "Latest Chapter Updates" and "Recently Added Titles" became "Latest Updates" and "Recently Added"; the home rows in `home.rs` kept the site's headings | A listing in `source.json` is named as the site titles that list. MangaBall's page titles are "Latest Updates" and "Recently Added"; VyManga's are "Latest Update" and "New Release", so those are its listings. Don't substitute a name that is merely common upstream. | N |
| The reviewer's commit sat on the PR branch and `main` kept the old names | After a merge, diff `upstream/main` against `main` for the source (ignoring the version, `test.rs` and `serde_json`) and copy back whatever the reviewer changed, as the #821 note says. | R |

The merged source is the standard for this kind of site. Its diff against the first version
published here (v6, `4c4a08a`) is 246 lines added and 82 removed. The rows above under "A safe
API mode", "A select default", "Excluded groups", "Sorting returned HTTP 200" and "MangaBall's
bold text" already record five of its changes; these are the rest, each read from that diff.

| What v6 did | What merged, and the rule | |
|---|---|---|
| A cleared language selection fell back to English (`.filter(\|l\| !l.is_empty())`), following XCOMIC and Kagane | Only an unset selection is English. A cleared one browses nothing: search and listings return `MangaPageResult::default()` and home returns an empty layout, before any request. This is the section 7 `None` against `Some(vec![])` rule; the two older sources are not the precedent. | R |
| A chapter name was dropped when it merely contained the number (`name.contains(&number.to_string())`), so "12 Days Later" lost its title on chapter 12 | Strip the site's own label prefixes ("Vol.N ", "Chapter ", "Ch.") and drop the name only when what remains parses to exactly the chapter number. Test numbered prose. | R |
| Home swallowed every section's error and reported "MangaBall didn't answer" | Attempt independent home sections even when an earlier one fails; return the loaded sections, or the last real error when none load. An empty successful section must not erase an earlier failure. Deterministic Gourmet fixtures cover these cases. | R |
| `From<Title> for Manga` with a required `name` | The API returns titles with a null name. Make the name optional, convert with `TryFrom`, drop the failing card from lists and home rows, and return the error on the details and pasted-link paths. | R |
| The page list failed only when it was empty | Fail it as well when any page url is blank, rather than hand the reader a hole. | R |
| Authors and tags were passed through as the API listed them | Trim author names, drop blanks and repeats, leave `authors` as `None` when none remain, and `dedup` the sorted tags. | R |
| The excluded-scanlator test sat in `lib.rs`, so the home chapter row ignored it | Put the group and language tests inside `into_chapter`, which both the chapter list and the home row call. | R |
| Seven comments, such as "The site's three content modes." and "Pairs each site language code with the app language that selects it." | They were cut; four short ones stayed, each naming an API or runner quirk. A comment that says what a well-named function does goes. | R |
| `pub` on `Title.id`, `Title.is18plus`, `ChapterItem.group` and `Group` | A field or type is `pub` only while another module reads it; narrow it again when the reader moves into `models.rs`. | R |
| `.iter().map(\|name\| name.trim().to_lowercase())` over an owned `Vec` from `defaults_get` | `.into_iter()` on a value that is consumed anyway. | R |
| No way to collapse several groups' uploads of one chapter | A Deduplicate Chapters switch, off by default: per volume, number and language keep the group with the most likes, then views, then the newest upload, and keep every part from that group. Unnumbered chapters always stay. | R |

### From #903 and #909 (other contributors, November)

Read on 2026-11-17 from the review comments API (`/repos/Aidoku-Community/sources/pulls/comments`,
newest first), which also shows comments the PR pages hide once resolved.

| What was flagged | The rule | |
|---|---|---|
| Filters read on a path that ignores them ("filters aren't used when searching", #903; "it doesn't look like the status filter is supported on this path", #909) | Probe each filter together with a query. When the site ignores filters while searching, set `hidesFiltersWhileSearching`; when one filter is ignored on one path, say so in a note filter. | R |
| `let query = query.trim();` ("the site doesn't appear to trim queries so I don't think the source needs to", #903) | Send the query as typed. | R |
| `attr(..).unwrap_or_default()` then used ("does it make sense to unwrap to an empty string here? it seems to me like it should be in a let chain", #903) | Skip the item in a let chain when an attribute it needs is missing. `check-sources.py` notes it. | N |
| An icon with rounded corners (#903) | Fully opaque, square, no corner radii of its own. | R |
| A status the site lists mapped to nothing, or two site statuses mapped to Completed (#903, #909) | Map every status the site's filter lists, each to its own `MangaStatus` where one fits. | R |

### From #908 (vinetheme template, Valir, Diva and Kayn)

Merged on 2026-11-16 with eight comments from kkantan (seven inline and the review's authors comment) and no commit of theirs. The template
and the five consumers on `main` matched the merged crates apart from tests and versions
(diffed on 2026-11-17), so nothing was copied back. They are on `merged-sources` (section 17).

| What was flagged | The rule | |
|---|---|---|
| Relative dates without the "mo" suffix ("looking at the valir scans home page as an example") | Collect every suffix the home pages actually print before writing the parser. The VineTheme sites print `m`, `h`, `d` up to 29 and then `mo`, never `w`; an unknown suffix leaves the date unset rather than guessing. | R |
| `value.trim()` in a helper only ever fed `text()` ("this is only called after an html `text` call") | The `text()` rule covers helpers too: don't trim inside a function whose every caller passes `text()` output. | N |
| `chapters.reverse()` before `into_iter()` ("reverse the iterator below before collecting it") | Reverse with `.rev()` on the iterator that is already being collected, not the vector beforehand. `check-sources.py` notes it. | N |
| `push` replacing `push_encoded` for `limit`, `page` and `contentMode` ("encoding the static values here is not necessary") | Keep `push_encoded` for values that never need escaping; `push`/`set` are for user input. `check-sources.py` notes a `push` of a literal or `.to_string()` value (the readnovelfull template went up that way; `tr.okutoon` and `zh.noyacg` still do). | R |
| `if let Some(query) = query { qs.set("q", Some(query)) }` ("unwrapping `query` from the optional, then immediately re-wrapping it", #908; again on #905, where kkantan pushed the fix themselves as `refactor(es.eternalmangas): avoid optional rewrap`) | Pass the `Option` straight through when the callee takes one: `if query.is_some() { qs.push("search", query.as_deref()); }`. Eight merged sources still unwrap and re-wrap, so `check-sources.py` notes it. | N |
| A template update dropped Elf Toon's `"breakingChangeVersion": 3` ("this should not be removed") | Rewriting a consumer's `source.json` keeps every existing `config` key; readers below that version still need the migration prompt. | F |
| Chapter count as two text filters, "Chapters From" and "Chapters To" ("would it be better to use the range type filter, like the atsumaru source does") | A numeric bound pair is one `range` filter. Probe what the API does with 0: VineTheme answers `ch_max=0` with everything, so its range starts at 1. NovelPing's chapter and year bounds went up as four text filters again; `check-sources.py` now fails `min_`/`max_`, `start_`/`end_` and `_from`/`_to` text pairs. | R |
| Valir authors such as The Convenient Empress Resigns joined by `/` | Split credits on every separator the sites use, `/` included, and test a real example from the reviewer. | R |
| MangaTaro's comma split turned "Oda, Eiichiro" into two authors (our own miss, found checking #908's rule) | Read a page of real credits before choosing separators. Where the site writes names surname first with commas ("Kaneshiro, Muneyuki, Nomura, Yuusuke" is two people), a comma separates nothing reliably, so keep the credit whole as the site prints it. | R |

### From #910 (`en.mkissa`)

kkantan requested changes on 2026-11-18, read from the PR page, then approved the fix commit and
merged it on 2026-11-19 (`f0e2e49`) with one more comment, the last row.

| What was flagged | The rule | |
|---|---|---|
| `"urls": ["https://mkissa.to"]` beside the same `url` ("this is not necessary when `url` is provided") | List `urls` only for mirrors. | F |
| A local offset from parsing one date with `parse_date` and `parse_local_date` ("is this the same result as `get_utc_offset` from aidoku-rs? if you're already using chrono I'm a little confused why `parse_date` is being used") | Use `get_utc_offset()`: seconds of UTC minus local time, in AidokuRunner (`-secondsFromGMT`) and the test runner alike. Where chrono is already a dependency, build a timestamp from date parts with chrono rather than formatting a string for `parse_date`. | R |
| `escape_markdown` on details descriptions ("why are we escaping markdown? don't we want to display markdown in descriptions?") | Sample real descriptions before escaping. MKissa's carry Markdown (`**Links:**`, `[Official Twitter](…)`, `___`) and HTML `<b>`/`<i>`; escaping showed every marker. Keep the Markdown, turn bold and italic tags into it and keep line breaks hard; the big scroller still gets plain text. This row was only prose, so BaeToon, LGBToon and Swarm went to `main` escaping again; `check-sources.py` now fails an escaped description unless a comment above it says the sampled text is plain, and notes it on merged code. | F |
| "this source seems rather unreliable, with chapters taking quite a bit of time to load and failing a multiple times" | A web-view reader is judged in the app, where the reviewer reads it. Time and retry several chapters of several series on a device before submitting; the test runner stubs web views. | R |
| `apply_image_quality` appended `?w=` to a CDN path ("this function assumes the url doesn't already have query parameters, which is likely fine for the existing urls, but would be good to either handle for correctness or to make a note of", approval) | A helper that adds a parameter to a url it did not build joins with `&` when the url already has a `?`, or a comment says why it never does. MKissa now picks the separator and a `review_` test passes a url with a query. `check-sources.py` notes a `?` written straight after a url variable in `format!`; 10 merged sources do that, so it is a note. | N |

### From #911 (mangataro template)

kkantan approved and merged it on 2026-11-19 (`eb4f68c`) with one comment, read from the PR page.

| What was flagged | The rule | |
|---|---|---|
| `tags.sort()` before `tags.dedup()` ("stable sorting usually isn't necessary and is more expensive, for future reference", suggesting `tags.sort_unstable()`) | Sort with `sort_unstable` (`_by`, `_by_key`) unless equal elements must keep their order; then keep the stable sort and say why in a comment above it, as the toonz template does for equal ratings. Names that compare equal are identical, so a stable sort of strings buys nothing. `check-sources.py` notes a stable sort without such a comment; 27 merged sources still use one, so it is a note. | N |

### From #913 (`en.vymanga`) and #916 (`multi.yaoime`)

kkantan requested changes on both on 2026-11-20, with inline comments only.

| What was flagged | The rule | |
|---|---|---|
| Listing cards marked Completed from the catalogue badge ("this seems incorrect sometimes, for example with `Hyakujuu Kingdom` ... we should probably trust the website's series detail page") | Set a card's status only from data that agrees with the series page; when a listing badge can disagree, leave the card's status unset and let details fill it. | R |
| `excluded: Vec<String>` on a function that only reads it ("generally you should prefer not using owned values in function parameters ... it's just a best practice recommendation") | Take `&[T]` or `&str` for a parameter the function only reads; chain borrowed iterators rather than taking ownership. | R |
| `url` on a home `MangaChapterList` chapter ("I don't think there's any reason to set this, as it doesn't seem like the app uses it") | Leave `Chapter::url` unset on home chapter rows; the app opens them by key. | R |
| A `for` loop pushing to a mutable `Vec` with `let ... else { continue }` ("cleaner to collect ... and use a `filter_map` so that you can use the `?` operator") | Build a list with `filter_map` and `?` rather than a loop of `continue`s pushing to a `Vec`; dedup in the same pass with a set's `insert`, as `multi.mangadex` and `multi.mangaplus` do. | R |
| `parse_date` on an ISO timestamp ending in `Z` ("this parses in the user's time zone ... more correct to use `parse_date_with_options` with the time zone set to UTC") | A timestamp the site gives in UTC is parsed with `parse_date_with_options(date, "yyyy-MM-dd'T'HH:mm:ss.SSSXXX", "en_US_POSIX", "UTC")`, as `ja.rawdevart` and `ja.soraraw` do: `XXX` reads the `Z` as the zone rather than a literal. | R |
| A settings footer explaining "Official chapters only" at length, and deduplication not saying it drops extras ("a little long winded and confusing") | Keep setting footers to one short sentence per option, naming what the option removes. `check-sources.py` notes it. | N |

### From #923 (mangataro tag sort update)

kkantan approved and merged it on 2026-11-21 (`4878f1a`) with one comment, read from the PR page.

| What was flagged | The rule | |
|---|---|---|
| Version bumps on an update that only swapped `sort` for `sort_unstable` ("there shouldn't be any difference for users apart from a very tiny performance boost that is probably negligible, so incrementing the versions in cases like this isn't strictly necessary") | An upstream update with no user-visible change may keep its version; bump upstream when users would see a difference. Fork `main` still bumps every publishing push (section 0), since a push there is a release. | R |

### From #926 (`en.webnex`)

Merged on 2026-11-23 (`9171c4a`) with no reviewer commits pushed to the branch; archived to
`merged-sources` afterwards.

| What was flagged | The rule | |
|---|---|---|
| Popular This Week as a `BigScroller` with only cover, title and genres ("I'm not sure if I agree with making the popular section a big scroller without information like author and description, since it looks empty and doesn't match the website layout anyways") | Use a `BigScroller` only when the feed already gives each card a description or authors, or the site itself shows a hero. A row the site shows as plain cards stays a `Scroller`, and no extra request is made only to dress up a hero. | R |
| `Listing { id, name: title.clone().unwrap_or_default(), .. }` ("usually we don't want to `unwrap_or_default` strings in the data models, but this won't matter unless the site is updated and the source would need to be updated anyways", approval review) | Never `.unwrap_or_default()` required string fields (`Manga.key`/`title`, `Chapter.key`, `Listing.id`/`name`, `Link.title`) when constructing Aidoku data models; require them with `zip`/`?` or omit/fail the item instead. `check-sources.py` fails `.unwrap_or_default()` on those fields. | F |
| Same-group multiple uploads under `one_per_chapter` ("if the same group uploads multiple of the same chapter, wouldn't this keep all of them even with `one_per_chapter` enabled?") | Deduplicate per group per chapter row before ranking so one group's re-upload can't survive `one_per_chapter` twice, while still keeping distinct same-number parts from the winning group; verify against real series data. | R |

### From WebNex (`en.webnex`), checked line by line against merged sources

The owner asked that anything with a merged equivalent be done the merged way. Each row names
the merged source it follows, alongside the site lessons learnt while building it.

| What was flagged | The rule | |
|---|---|---|
| A home hero whose feed has no genres or synopsis, first replaced wholesale by a second list | When a feed omits featured metadata, make one lookup for the featured keys and fill each feed card from it by key, keeping the feed's own cards and order, as `en.atsumaru` does ("Feeds omit featured metadata"). If the lookup fails, keep the plain cards. Never one request per card, which `vi.cuutruyen` does. | R |
| A deep-link handler splitting on `"://"` so any host passed | Strip `BASE_URL` and return `None` otherwise, as 84 of 85 merged handlers do; the app only hands a source its own links. `check-sources.py` notes the `"://"` split in any deep-link, key or link function (`es.olympusscanlation` and `multi.mangaball` still have it; the readnovelfull template's `link_keys` went up with it). | N |
| A pasted chapter link resolved through the deep-link handler, one extra request for the reader page | Resolve pasted series links locally and make one request, as `multi.mangaball` does; anything else is searched as text. | R |
| Chapter pages fetched with `step_by` and `min` arithmetic | Batch numbered pages with `.chunks(n)` over a list of page numbers, as `multi.xcomic` does. | R |
| Ratings that skip one collapsed Discover to one "Filtered Catalogue" row | When home only takes a rating ceiling, rebuild the rows the catalogue endpoint can reproduce with every chosen rating, one parallel request each, as `multi.mangadex` sends its ratings with every row's request; leave out rows it cannot reproduce. A row whose own type filter replaces the Types setting is skipped for a hidden type. | R |
| A site row shown as "Readers Favourites" while it held a personalised "Your taste" list | Find a row by its heading when the site reuses an id, and title a personal row as personal, beside the shared one, as `multi.mangadotnet` keeps Most Tracked beside For You. | R |
| A comment cut as obvious ("The series url has no query of its own") that answered a `check-sources.py` note | Before cutting a comment, check whether the checker asks for it; the note returns without it. | R |
| Empty React/Next.js streamed `S:` chunks broke placeholder expansion (`Element::html()` returns `None` for empty elements) | When splicing Next.js streaming chunks (`div[id^='S:']` into `template[id^='P:']`), treat `Element::html() == None` as an empty string rather than failing or dropping the shelf. | R |
| Inline JS reader cookie gate initially used a `WebView` + user script (`minAppVersion` 0.8.4) | Before reaching for a `WebView` on an inline script cookie gate, probe a plain request with `Accept: text/html` (or `Sec-Fetch-Mode: navigate` + `Sec-Fetch-Dest: document`): if the HTML returns the cookie script, parse the cookie directly and avoid `WebView` completely (lowering `minAppVersion` and avoiding iOS WebView flakiness). | R |
| Creator links combining native and romanized names with `/` (`오솟 / Osot`) | Sample real creator anchors before splitting on `/` or `,`. When each link's `href` searches the whole string and `/` joins native and romanized forms of one creator, keep credits whole and only deduplicate. | R |
| Long-strip Korean/Chinese series labeled `"Manga"` opened right-to-left | Sample chapter page dimensions on `"Manga"` entries; where a site labels long strips `"Manga"`, let strip tags (`Long Strip`, `Webtoon`) and Korean/Chinese origin override `Viewer::RightToLeft` to `Viewer::Webtoon` inside a dedicated `viewer()` helper. | R |
| Home "View all" rows linked to `/browse?...` pages | Carry the site's browse link as the `Listing` id (as VineTheme does) and parse its query parameters back through the browse filter path, failing on unknown parameters rather than widening the catalogue so the reader's settings still apply. | R |
| A home `Sections` multi-select setting | An unset `Sections` setting enables every section; a cleared selection returns an empty layout before issuing any network request. | R |

### From #927 (`toonz` template, `en.toonz`, `en.toonx`, `en.lewdmanhwa`, `en.webtoonclub`)

Merged on 2026-11-24 (`52d9d81`) with no reviewer commits pushed to the branch. The four
consumers and the fork's `templates/toonz` snapshot (with tests) moved to `merged-sources`,
while `templates/toonz` stays on `main` as upstream's copy.

| What was flagged | The rule | |
|---|---|---|
| `helpers::parse_page_list(body)` in `en.webtoonclub/src/lib.rs` calling a 9-line `helpers.rs` ("personally I think this could be put inline. I don't think there's enough reason to create a whole new module/file for one function, but if you think it's cleaner that's fine.", approval review) | Inline a single short override function in `lib.rs` instead of creating a whole `helpers.rs` module for one function; extract `helpers.rs` once a source has multiple helpers or substantial logic. `check-sources.py` notes a `helpers.rs` defining only one short function (≤ 20 non-blank lines). | N |
| Duplicated Next.js Flight / RSC array scanning and `/uploads/` page building across template and consumer (`templates/toonz` + `en.webtoonclub`) | Put `self.__next_f.push` decoding and generic `serde_json::Deserializer` array extraction in a dedicated `rsc.rs` (matching `templates/vinetheme` and `sources/en.webnex`), and re-export shared helpers (`reader_images`, `upload_page`) from the template so consumers with custom overrides do not duplicate scanning or pull in `serde_json` directly. | R |
| Consumer-specific `sortOrder` reader sorting originally edited the shared template for all consumers | Keep optional per-site reader differences behind a consumer `Impl` hook (`parse_page_list`) rather than altering other consumers' default path, and keep shared template changes in the first commit of a new-template PR (`check-upstream-scope.py`). | F |
| Site URL `rating` and `types` parameters could only narrow the `reader_prefs` cookie, never widen it | Write the effective preference cookie per request (search filters replacing settings, included genres removed from `blockedGenres`) instead of sending URL params that cannot widen the cookie. | R |
| Hero carousels rendered images for only the first two slides, and LewdManhwa slide texts started with empty `" /  / "` alternate titles and cut credit labels | Recover missing carousel covers by matching slugs against the page's embedded Flight data or cards already on the page (zero extra requests), and strip empty title-separator prefixes and cut credit suffixes before showing a `BigScroller` synopsis. | R |
| Mistagged Korean/Chinese manhwas labeled `"Manga"` (some also listing `Origin: Japan`) opened right-to-left | Map viewer in a dedicated `viewer()` helper (matching `en.mkissa` / `ja.soraraw`) checking strip tags, Korean/Chinese origin, and Hangul alt/original titles before falling back to the type label. | R |
| Home list view printed only a chapter number (`CH. 45`) while some chapters used suffixed slugs (`chapter-45-wad21`) that 404 on the bare number | On 404 in `get_page_list`, fall back to one chapter-list lookup matching by chapter number and retry with the real slug. | R |
| Unchecked `FilterValue::Select` match arm allowed an empty `""` ("Any") option to overwrite a setting-backed filter | Guard `FilterValue::Select { id, value } if !value.is_empty()` (as `multi.mangaball` does) so an empty neutral option ID can never clear a default rating or send an empty query param. | R |
| Next.js streamed listing and details content into hidden `S:` chunks outside `<main>` | Select listing and details elements against the whole document rather than scoping to `main` when a Next.js site streams content outside `<main>`. | R |
| Dynamic genres from `/api/genres` needed detail tag taps to resolve to slugs without an extra request | Verify `slugify` against every live genre on the site (e.g. `"D.Va"` → `dva`) before relying on local slugification for tapped tags, and filter out blank names/slugs when building dynamic options. | R |

### From #878, #899, #915, #917, #918 and #921 (other contributors, November 20–24)

Read on 2026-11-24 from the review comments API across open (#878, #899) and recently merged
(#915, #917, #918, #921) upstream PRs; quotes are kkantan's. Existing rules (trimming `text()`,
`MangaPageResult::default()`, `breakingChangeVersion` preservation, `url` omitted on home
`MangaWithChapter`, Option unwrap/rewrap, avoiding unnecessary `.clone()`, bumping version on
user-visible fixes) were flagged again on these PRs.

| What was flagged | The rule | |
|---|---|---|
| `let mut period = None;` when the select filter's first option is `daily` ("I think this may need to be initialized with `daily`, or the default first option in the filter changed, since I think leaving it unset defaults to `all_time`", #878) | Initialize every select filter's Rust fallback to match its first (default) option in `filters.json`, or change the first option so omitted defaults agree with the site. | R |
| `SeriesList` using full `From<Series>` ("using the `From<Series>` implementation here provides too much data for listings. you should implement a separate function, something like `into_basic_manga` on `Series`, that creates a `Manga` object with only the `key`, `title`, and `cover` set", #878) | When a shared `Series` model converts to full details, give listings a separate `into_basic_manga` (or `TryFrom` compact card) method with only key, title, and cover (plus optional status/rating). | R |
| `Some(name.into()).filter(\|name: &String\| !name.is_empty())` ("you shouldn't allocate an empty string if it's empty and will just be transformed into a `None`", #899) | Check `!name.is_empty()` before allocating (`(!name.is_empty()).then(\|\| name.into())`); never allocate a `String` only to filter it into `None`. `check-sources.py` notes `Some(x.into()).filter(...is_empty())`. | N |
| Transforming an ISO timestamp before `parse_date` ("why not just parse with a full format `yyyy-MM-dd'T'HH:mm:ss.SSSXXXXX` instead of transforming it?", #899) | Parse ISO-8601 timestamps directly with the full format string (`yyyy-MM-dd'T'HH:mm:ss.SSSXXXXX` or `XXX`) rather than slicing or rewriting the string first. | N |
| Adult toggle clearing `ContentRating::NSFW` and not filtering browse ("when the adult setting is enabled, it looks like series are no longer marked as nsfw. it would be nice if we could filter adult series from search and listings too if the setting is disabled", #899) | Keep `ContentRating::NSFW` on adult series regardless of whether the adult setting is enabled, and apply the disabled setting to search and listings as well as home. | R |
| `if !tags.contains(&tag) { tags.push(tag); }` per tag ("I think rather than a linear check every time you add a tag, it would be better to push all tag strings, then `sort_unstable` and `dedup`", #915) | Collect all tags, then `sort_unstable()` and `dedup()` instead of running a linear `.contains()` check on every insertion. `check-sources.py` notes it. | N |
| Comment explaining why `language` is unset on a single-language source ("I think this comment can be removed since it should be standard knowledge for source developers", #915) | Do not add comments explaining standard Aidoku host conventions (such as omitting `language` on single-language chapters). | R |
| `if is_nsfw { ContentRating::NSFW } else { ContentRating::Safe }` ("I think this should fall back to `ContentRating::Unknown`, since the item could be suggestive and not necessarily \"safe\"", #917) | When a feed only exposes a boolean `is_nsfw` flag with no tags or tier to distinguish Safe from Suggestive, map `false` to `ContentRating::Unknown`, not `ContentRating::Safe`. `check-sources.py` notes it. | N |
| `format!("{API_URL}/titles/search?{qs}&page={}", page.max(1))` ("are you certain `qs` will always be non-empty? this seems like a hidden precondition that could break easily from misuse", #918) | Push every query parameter (including `page`) into the same `QueryParameters` rather than concatenating `&param=...` after `{qs}`. `check-sources.py` notes `?{qs}&...` concatenation. | N |
| `_ => {}` in HTML-to-Markdown conversion ("is it not possible for there to be other elements with text? I would assume we would still want to recurse into them, to avoid dropping any potential text", #918) and dropping `escape_markdown()` on text nodes ("to be technically correct, shouldn't this escape any markdown?", #918) | Recurse into unrecognized HTML elements (`_ => convert_children(...)`) so text inside unexpected tags is never dropped, and escape plain HTML text nodes with `escape_markdown()`. | R |
| `ALLOWED_HOSTS` / `ALLOWED_SCHEMES` in `handle_deep_link` and an unverified `www.` subdomain ("only `https` links will be sent... so checking is unnecessary", "`www.novelbuddy.me` urls won't be sent to the source unless it's added to the `urls` field in `source.json`", "does the `www` subdomain work for you? I don't think it's valid", #917, #918) | Do not add host or scheme allowlists in `handle_deep_link` (the app only dispatches matching `source.json` URLs), and never add `www.` to `source.json` `urls` without verifying it actually resolves. `check-sources.py` notes it. | N |
| Per-column `copy_image` directly from a downloaded image in `PageImageProcessor` (#915) | Drawing a downloaded image once into a canvas bitmap before heavy per-column/tile `copy_image` loops avoids repeated iOS `cgImage` crops that can stall page loading on device. | R |

### From #912 and #928 (other contributors, November 25)

Read on 2026-11-25 from the review comments API; quotes are kkantan's.

| What was flagged | The rule | |
|---|---|---|
| Fetching chapters for every search/listing result to support min/max chapter filters ("requesting chapters for every result is not a good idea. if that is the only way to support the chapter filters, it's not worth it", #928) | Never issue per-result detail or chapter requests to implement a search filter locally; omit a filter when the site's search/listing endpoint cannot evaluate it without N+1 requests. | R |
| Version bumped by more than one ("the source version should only be incremented by one", #928) | Increment `source.json` `version` by exactly 1 per upstream update PR. | F |
| Tests written inline in `src/lib.rs` ("I would prefer if this was moved into a `tests.rs` file instead", #928) | Keep tests out of `src/lib.rs` (in a separate `test.rs` / `tests.rs` module). | F |
| Porting a legacy source (`fr.bluesolo`) without checking legacy keys ("does this use the same keys as the legacy source? if not, you should set `breakingChangeVersion` to `2`", #912) | When migrating a source from `Aidoku-Community/legacy-sources`, compare its series and chapter key format against the legacy implementation and set `breakingChangeVersion` when keys differ. | R |
| `get_manga_update` using `into_minimal_manga` instead of `Into::into` ("this function should still use `Into::into`, since it's used by `get_manga_update` to set details. otherwise you're missing stuff like the description. `to_mangas`, however, should use `into_minimal_manga` directly since it's used for listing results", #912) | Keep full `Into::into` (or `into_details`) on the `get_manga_update` path and use `into_minimal_manga` / `into_basic_manga` exclusively for search, listing, and non-hero home cards. | R |

### From #878, #894, #909 and #912 (other contributors, November 18-19)

Read on 2026-11-20 from the review comments API; every review body was empty, so the inline
comments are the whole of it. Rows already in this section (status lowercasing, compact listing
conversions, `into_iter` over `clone`, `text()` trimming, `isGenre`, passing an `Option` through)
were asked for again on these PRs.

| What was flagged | The rule | |
|---|---|---|
| A hand-written `parse_timestamp` ("you could just use the aidoku-rs-provided `parse_date` or `parse_date_with_options` functions instead of reimplementing the behavior", #909) | Parse every date with `parse_date` or `parse_date_with_options` (locale, timezone); reshape the input string first if needed, never reimplement the parse. | R |
| `let key = manga.key.clone();` before overwriting it ("I think you could use `core::mem::take` instead of cloning", #909) | Move a field out with `core::mem::take` (or `Option::take`) when the original is about to be replaced; clone only what must stay. | R |
| `title.split_once('화')` to find a chapter number ("titles can contain the `화` character regularly, right? I think you probably want to split from the last occurrence", #894) | When the part you want sits at the end and the separator can appear in the text before it, split with `rsplit_once`. Scans.GG's "Name • Group" now does. | R |
| HTML scraping beside a JSON API ("why not use the api that appears to exist instead of scraping the html? I believe it is faster and doesn't require cloudflare verification, which I think is unreliable for page loading", #878) | Look for the site's own API before writing selectors, in its network requests and in `/api/` paths; use it for listings, details and pages when it exists. | R |
| `"url": "https://okutoon.com"` ("it looks like this redirects to https://okutoon.net now", #878) | `source.json`'s `url` is the site's current address: follow its redirects before submitting, and move the source to the new domain (with `breakingChangeVersion` only if keys change). | R |

### From #843 (`en.atsumaru`)

- **Filter exclusions:** every multi-select with `canExclude: true` must process both
  `included` and `excluded`. Genre and demographic exclusions are supported; Content Type,
  Status and Content Rating explicitly disable them. Test each enabled exclusion against the
  site, and check the filter declarations as well as the match arms.
- **Self-sufficient keys:** only manga and chapter keys can be relied on in later callbacks.
  Reader routing must not require URLs, titles, viewer hints or cached details. Encode a
  required discriminator in a key, use the same encoding in chapter lists and deep links,
  and test reading with fresh `Manga` and `Chapter` values containing only keys. Atsumaru
  prefixes novel series keys with `novel/`; chapter keys remain the site ids.
- **Rating defaults (inferred from this review; also used by merged MangaDex):** with
  source content rating `1`, Atsumaru defaults to Safe and Suggestive, leaving Erotica and
  Pornographic opt-in. Keep the Rust fallback and settings JSON defaults identical; do not
  overwrite the reader's explicit selection.
- **Submission dependencies:** removing fork-only tests also removes their unused
  `serde_json` dev dependency and root lockfile entry, along with every lockfile package only
  it needed (`en.vymanga` has no `json` feature, so `memchr` and `zmij` were left behind and
  cargo rewrote the lock during the push gates). Keep it on main while tests use it.
  `check-sources.py` notes unused declarations; preparation normalizes the same files when
  checking preserved snapshots and final source equality.
- **Tag order:** sort featured tags alphabetically, using the same order in details, so
  opening a featured card does not animate a needless tag reorder. Test shuffled input and
  preserve the detail-only tag weighting rules.
- `review_` tests cover the filter capability contract and chapter/deep-link key agreement
  without live requests. The Source tests workflow runs them in a separate step before the
  full live suite so a site outage does not obscure these regressions.

### From #850 (`en.mangak`)

- **Exclusions follow the code that sends them (kkantan, on #850 and again on #853):** every
  multi-select whose excluded values the code doesn't send states `"canExclude": false`, even
  though false is the default. The mangak template sends `excluded` for genres only; XCOMIC sends
  genres and formats (as `excGenres`) only. Probe the API's exclusion parameters before enabling
  one. `check-sources.py` notes a non-genre multi-select that leaves `canExclude` unstated.
- **Template first (inferred, kkantan):** a feature a template consumer adds goes in the
  template when it also applies to the template's other consumers. Per-site differences become
  `Params` fields, as merged templates do (`iken`'s `hide_home_lists`, `mangareader`'s
  `home_path`). A consumer whose behaviour changes (its sorts, its home) is bumped in the same
  PR; a model change that doesn't affect it needs no bump. A home page that can't be built
  generically goes in each source, with the template's left empty.
- Check the other consumer's site before moving anything: ToonTop and MangaK run the same API
  and search page, so every filter and the sorts were shared, while `demographic` and `format`
  match nothing on ToonTop and stayed MangaK's alone. Both homes share their rows except the
  hero (ToonTop's ranking's Top This Week, MangaK's Most Views) and the latest row's name, so
  only those are `Params`. MangaK's search lists fewer genres than its details, so its hero's
  tags can grow on open; the owner chose that over the trending feed's slug lookup. Read the owner's screenshots of both sites before settling a
  layout; the server-rendered data alone suggested a hero ToonTop doesn't show.

### From our own reviews of `en.atsumaru` (owner's corrections)

Each of these went to `main` and was put right in a later commit. **F** fails `check-sources.py`
or `check-workflows.py`; **N** prints a note (merged sources disagree, so it is a judgement
call: change it or say why not); **—** needs the site or the app, so it is read in review.

| What was flagged | The rule | |
|---|---|---|
| `SEARCH_URL`, `BASE_URL` plus a path and only ever followed by `?` | No merged source names one endpoint: format it inline, `format!("{BASE_URL}/search?{qs}")` (11 sources). `API_URL` for an API base is fine (20 sources). | F |
| `manga_page_url`, `chapters_url`, `read_url` over an `api_url` helper, each used once | API endpoints are formatted where they are requested, `format!("{API_URL}/chapter/{key}")` (`en.comix`, `multi.mangadex`, `en.toonkotsu`). Helpers are for site urls used in several places (`manga_url` 4 sources, `cover_url` 3, `chapter_url` 2). The used-once note counts calls, not imports. | N |
| Five Typesense parameters as constants, each sent once | Write a value used once where it is sent, `query.push("num_typos", Some("4,3,2,1,0"))`. | F |
| `FEED_LIMIT`, `SEARCH_LIMIT` for page sizes | `PAGE_SIZE` (9 sources), or `<THING>_PAGE_SIZE` for a second one; `RATINGS` is `CONTENT_RATINGS` (`multi.xcomic`). | N |
| `fn is_novel(&self) { is_novel(self.medium…) }` | A method that only passes its own fields to a free function is a wrapper; call the function. `ja.soraraw` keeps such accessors, so it is a note. | N |
| `aidoku::imports::std::current_date()` in an expression | Import it. kkantan's own commits write full paths too, so it is a note. | N |
| Deduplication discarded same-number parts from one scanlator | Select a winning group, keep all its entries for that number and every unnumbered chapter, and break equal rankings by chapter id. Test reversed inputs. | — |
| The novels row mapped search hits to cards a second way | Reuse the existing conversion (`into_page`) rather than restating it. | — |
| A comment on the fallback sort described the feeds | When code moves, re-read each comment beside it; a comment true of different code is stale. | — |
| Full `mediums`/`types` lists sent to the feeds | Probe what a missing parameter means, then send nothing for a full selection, except ratings where missing means safe-only (section 6). | — |
| Ranking periods defaulted to a week and applied to the home page | A setting's default is the site's own default for that control (Explore's All), and it applies where the site applies it. Read the site's code for the default. | — |
| `actions/cache@v4` (and `checkout@v4`, `upload-artifact@v4`, a pages action) on Node 20 | `check-workflows.py` reads each action's runtime at its pinned ref; move to a release on a supported Node. **Action runtimes** checks weekly. | F |
| `aidoku-test-runner` install failed on GitHub's runner | It links fontconfig and freetype; install `libfontconfig-dev libfreetype-dev` first. `check-workflows.py` fails a workflow that doesn't. | F |
| WebNex's `src/reader.js` user script ("no merged source has a javascript file") | No merged source ships a script file: `en.toonkotsu`, `en.comix` and `en.mkissa` pass short inline JavaScript to `eval`. First try plain requests: a gate that writes its cookie from a script often does so for any page request (`Accept: text/html`), which WebNex's reader does, and needs no web view at all. | F |
| `html.select_first("#cwPages").and_then(\|el\| el.text())` passed `aidoku-test-runner` but failed in-app with `"No pages found for this chapter"` (`en.rinkocomics`) | SwiftSoup (`AidokuRunner/Imports/Html.swift`) stores `<script>` bodies as a `DataNode`, so `Element::text()` returns `None` in the app while `scraper` returns `Some(...)` in tests (`data()` is the reverse). Read `<script>` payloads with `el.data().or_else(\|\| el.html()).or_else(\|\| el.text())`; `check-sources.py` fails `.select("script...")` chains that call `.text()` without `.data()` or `.html()`. | F |
| Rinko comments such as "Labels read \"Chapter 12\", \"Ch. 22\"…", "The details' fact grid…" and "A tapped tag sends the genre's name" ("these are all fucking obvious and common in upstream sources and jus restate obvious code", owner's correction) | Cut a comment that names the inputs a line handles, describes what a selector picks or restates a standard source pattern. Keep one only for a site or host quirk the code cannot show (an error page parsed as empty, a required form field, a Flight encoding). | — |
| A `#[cfg(test)] pub fn scramble` in Temple Scan's `tokens.rs` ("does any other merged aidoku community source have a cfg test like this", owner's question; none of the 51 merged `#[cfg(test)]` gates anything but `mod test;`/`mod tests;`) | Keep test-only code in the test module, with fixtures written out (Temple's reader tokens are literals). A gated helper ships in a submission that leaves the tests out. `check-sources.py` fails `#[cfg(test)]` on anything but a test module outside `test.rs`. | F |
| Temple Scan's Flight scripts read as `data().or_else(html).or_else(text)`, per the row below, lost the Featured row in the runner | The `html()` fallback is for scripts read whole (`__NEXT_DATA__`, an encoded page list); for scripts parsed as Flight JSON keep `data().or_else(text)`, which the runner and the app both read correctly. | — |
| Temple Scan Featured `BigScroller` showed a literal `$29` description (`en.templescan`) | Next.js Flight replaces long strings with `$<hex_id>` references to `<id>:T<hex_byte_len>,<bytes>` text rows (and escapes literal `$` as `$$`). Store both `T` byte-length rows and string data rows in `rsc.rs` and resolve `$<hex>` references before stripping HTML. | — |
| `kagane.org` answered API/manifest calls (`1 of 15`) while every reader page spun without loading (`multi.kagane`, owner's screenshot) | A mirror answering JSON and page-manifest endpoints does not prove its image CDN accepts that mirror's `Origin`. Verify actual chapter image loading in-app on the default mirror (`kagane.moe` ahead of `kagane.org`), and include the CDN's `/api/v2/books/page/original/` quality segment. | — |
| Stripping comments and refactoring untouched lines in `multi.kagane` on a mirror-update branch ("u shouldnt have dleeted comments / code from kagane source that are already upstream unless its dead code or not working anymore that we’re fixing because that was approved and merged") | On an update or fix PR to an already-merged upstream source, preserve existing upstream comments and working code; change only what is broken, dead, or part of the fix. | — |

### From the Madara template rework (owner's screenshots and live checks)

| What was flagged | The rule | |
|---|---|---|
| Listings and home rows sorted with `id: "order"` while every Madara site reads `m_orderby`, so Top Rated and Trending came back in relevance order | A sort a listing or row sends uses the same id as the filter in `filters.json`; test the URL it builds (`review_sorts_use_the_site_parameter`). | R |
| S2read's home shows "Scan by S2read" and "HOT NEW MANGA" one series at a time, and "POPULAR MANGA" with each series' newest chapters and dates (owner's screenshots), while the template drew card rows, a plain list and three search rows the site never shows | Build the home from the page in its own order and headings, and add no row the site lacks. This row first said a one-at-a-time slider is a hero `BigScroller` and a dated chart a `MangaChapterList`; the owner corrected both (next section): a `BigScroller` is for entries with a description and tags. | R |
| `srcset` picked by string comparison chose Gourmet's 9×12 thumbnail | Choose a `srcset` candidate by its width descriptor. | R |
| `select_first(cover)?` dropped every MangaOwl card without a thumbnail, emptying its rating sort | A card's cover is optional; only key and title are required. | R |
| A 429 page parsed as empty and reported "no sections" | Check the status of every fetch; an error page is not an empty catalogue. | R |
| `madara_load_more` with fixed meta keys returned nothing for S2read's trending | Page with the site's own GET search form unless its load-more endpoint is verified for every sort. | R |
| A per-site template need (ZazaManga's query-less paging, its `ul.pagination`) | Add a `Params` field with a default that leaves other consumers unchanged (`browse_path`, `next_page_selector`), and test it in the template. | R |

### From the Madara consumers' second round (owner's corrections, 2026-11-28)

| What was flagged | The rule | |
|---|---|---|
| Popular sliders shown as a `BigScroller` with nothing to fill it ("theres no details to fill in it"), on every consumer | A row whose cards carry only cover and title is a `Scroller`; `BigScroller` only when the feed (or one compact request) gives a description and tags (section 6, "Home components"). | R |
| Charts the site ranks (S2read's POPULAR MANGA, ManhuaNext's Editor choices, Bun's TOP DAILY, ZazaManga's TOP DAY) drawn as plain lists or chapter lists | A ranked chart is `MangaList { ranking: true, page_size: Some(3) }`, as merged `en.webnex` does; the template's `ranked_charts` opts a consumer in. | R |
| Zin Manga's heading kept "- MANHUA - MANHWA UPDATES" and mixed cases ("Top day") | Keep a heading the way the site presents it: drop the trailing format list and match the site's capitals. | I |
| Zin Manga's latest covers and ZazaManga's details cover were blank | A relative `data-src` is not a cover; prefer `data-backup` over `src` when the tag repeats `src` with a placeholder. Check the cover on each card type and on details against the live markup. | R |
| An Adult content setting asked for on every Madara source | Probe the site first: search a known adult title with `adult=0` and look only inside the result rows. Where it hides the title, add the setting (default hidden) and let the search filter override it through a leading "Default" choice; where it doesn't, or nothing is flagged adult but the catalogue has adult titles, rate the source 2, as merged Raven Scans (#882) was. | R |
| Gourmet's Label Novels toggle ("the site already labels them") | Label novels from the site's own badge without a setting. | — |
| `shouldn't this setting refresh content?` (kkantan on NovelDex, #978: "I may not have caught this in the other sources in this template") | A setting that changes titles, covers or which cards appear sets `"refreshes": ["content"]`; Label Novels rewrites every novel title. Upstream's `en.mangataro` and `en.roliascan` still lack it (calibrated 2026-12-19): backlog, not an exception. | F |
| MangaPill returned an empty page for `page > 1` of its listings | A listing that reports `has_next_page: false` already stops paging; a second guard on the page number is dead code. | R |
| Gourmet has no completed row on its home | An owner-requested row the page lacks may come from the site's own search (one request, with a listing), placed where the owner asked. | — |
| `the version numbers for mangareader sources should also be incremented` (kkantan, #727) | A template change bumps every consumer so users get the update; reuse the template's existing helper (the lazy-image one there) rather than a new abstraction. | R |
| A source written standalone to avoid a template hook (kkantan, #684) | Add an optional `Impl` hook with a default that leaves other consumers unchanged, and implement it only in the source that needs it. | R |
| "if the home page can be constructed generically for both sources that would be good, but otherwise each source could implement the home page individually and leave the template implementation empty" (kkantan, #850) | The Madara home is generic in the template; a consumer whose page differs (ZazaManga, Zin Manga's headings, Gourmet's Completed row) overrides `get_home` itself. | R |

### From the Madara consumers' third round (owner's in-app checks, 2026-11-29)

| What was flagged | The rule | |
|---|---|---|
| Bun Manga's webtoons opened in the paged reader ("almost everything on the site is mistagged as manga") | Give a template a `viewer_override: Option<Viewer>` (merged MangaThemesia's name) and set it where a site's types are wrong. | R |
| S2read titles with a Webtoon genre opened paged | Read the webtoon reader from the genres too ("Webtoon(s)", "Long strip", "Manhwa", "Manhua"), as merged MangaGo and VyManga do, before the Type. | R |
| Gourmet's description held "Synopsis"/"PV" headings and lost its italics and bold | Take a description from its paragraphs and convert inline emphasis to Markdown with escaping, as merged FlameComics does; test it with headings and an embed beside the paragraphs. | R |
| Zin Manga and ZazaManga pages stayed blank in the app while other clients loaded them | Follow the page's `referrerpolicy`: images marked `origin` get only the site as referer, as the working clients send. | I |
| Cocomic kept its own copies of the template's image picker, srcset parser and image request | A consumer uses the template's helpers instead of copies; delete a copy once the template covers its case. | R |
| Zin Manga and ZazaManga repeated six identical Params | Sites on one derived theme share them through a `child_theme` module, as merged MangaThemesia's child theme sites do. | R |

### From the Madara template audit (2026-11-29)

| What was flagged | The rule | |
|---|---|---|
| Lazy covers were reordered to prefer `data-backup` and resolve relative lazy paths against the site (owner's correction of an automated rewrite) | Keep row 272's order: an absolute `data-src`/`data-lazy-src` first, then `data-backup`, then `srcset` and `src`. A relative lazy path points at a CDN, so resolving it against the site gives a broken cover. `review_lazy_covers_skip_relative_paths_and_placeholders` covers it. | R |
| The owner requested restoration of upstream crypto branches/dependencies; malformed salts also panicked | Preserve Madara's optional-IV, generic/repeated derivation branches and direct dependencies as requested. Decode hex through checked ASCII bytes and bounds-check encrypted payload slices. Keep password-derived and explicit-IV regressions. | R |
| A `#lock` suffix on locked chapters' keys ("keys shouldn't contain mutable context, like whether the chapter is locked or not, since this could change in the future and create a new chapter object instead of replacing the existing one", #940) | A key is the chapter's path alone; lock state lives in `locked`. The reader requests the chapter and lets its page decide (row 288); `check-sources.py` now fails a `chapter.locked` bail behind a second condition too. | R |
| A child key built as `{manga_key}/{slug}` from a manga key with a trailing slash (#940) | Trim the parent key's trailing slash before joining, so a pasted slashed link can't produce `//` keys. | R |
| "the aquamanga source version shouldn't be updated if the source is not fixed" (#940) | A template PR keeps a broken consumer's upstream version. Its `source.json` changes only to raise `minAppVersion` to what the rebuilt template needs (`aidoku verify` fails otherwise), and `check-sources.py` and `check-upstream-scope.py` accept exactly that. Fix the source in its own PR. | I |
| "the firescans edit needs to be removed to resolve the merge error" (#940) | Before each push to an open template PR, fetch upstream and drop every consumer edit for a source upstream has since removed. | I |
| A site that redirects every page to its Ko-fi for days ("it would be nice if the gourmet scans source detected the ko-fi redirect and displayed an error message", #940) | When a site answers with another host's page, fail with a message naming it (`Response::get_url`) instead of parsing nothing. Madara consumers override `send_request`, which every template page request goes through. | I |
| "bunmanga has locked chapters that are not shown as locked in the source, so they simply fail to load" (#940) | When the list marks nothing, look for what the site's own script asks: the template reads the MH Chapter Lock plugin's `mhcl_frontend_status` once per chapter list, only on pages that load the plugin, and marks those chapters locked; the source then needs Show Locked Chapters. | I |
| "cocomic's author/artist search doesn't appear to work" (#940) | Probe each text filter against the site. Cocomic redirects any `author=` search home, so it has no Author filter; one credit chip holding "Puddy, 퍼디" becomes two names, because the artist search takes one. | I |
| `strip_prefix_or_self(&params.base_url)` on a key ("we wouldn't want the full url to end up as a key, so this should fail if the base url is incorrect", #928) | Strip the base url with `strip_prefix(..)?` so a link on another host drops the card instead of keying it by its whole url. The Madara home's cards and latest rows now do; upstream's own parsers keep theirs (row 261). `check-sources.py` notes the `_or_self` form. | R |
| An automated rewrite added tag taps to every Madara consumer, an extra genre-list request per tap (owner's call to drop it) | Madara consumers leave `supportsTagSearch` off; the owner chose no tag search for them. Don't add it back without asking. | R |
| "mangareadorg and tortugaceviri, and maybe flowermanga, have listings in the home components but don't implement listing providers so they open to an 'unimplemented' error" (#940) | A home row that links a `Listing` needs `ListingProvider` registered beside `Home`. `check-sources.py` fails a Madara consumer with `Home` and no `ListingProvider`. | R |
| "it would be nice if authors were split, since it's currently combining them into a single string" (#940) | Madara's `credits` splits a term on commas; probe author search with one name first (S2read's `author=` matched each single name). `review_credits_and_tags_drop_blanks_and_repeats` covers it. | I |
| "zinmanga only seems to fetch the first page of chapters" (#940) | Page a chapter API to its last page with the largest page size it honours, as merged `tr.okutoon` does; test a series longer than one page. | R |
| "mangalivre has a 404 error when loading the second page of series" (#940) | Madara's load-more detection looks for `nav.navigation-ajax`; a class in CSS is not the element. Probe page 2 and set `LoadMoreStrategy::Always` where only the AJAX call pages. | I |
| "I would prefer if static genre filters were favored over dynamic ones, so that tapping to search genres worked automatically on every source and the filters would load immediately" (#940) | Ship a Madara consumer's genres in `filters.json` (`update_genres.py`) with `isGenre`; keep `DynamicFilters` only where the list can't be captured, and say why. `check-sources.py` notes a Madara consumer that registers it. | I |

### From #934, #935 and #936 (`multi.onisaga`, `en.rinkocomics`, `en.templescan`)

| What was flagged | The rule | |
|---|---|---|
| `manga.key = detail.slug` in an update that skipped details: "is the manga key subject to changes here? ... I don't think other sources modify the key value" | Keep the key the app passed in `get_manga_update`; `copy_from` with details from that key is the merged pattern. `check-sources.py` notes a reassignment. | I |
| `'\''` matched after `_ if ch.is_ascii()`: "apostrophes are ascii, so I would expect this to be caught by the previous arm" | A match arm after a guard that already covers its pattern is dead; order arms so each can match, or drop it. OniSaga's taxonomy turns apostrophes into hyphens (`Valentine's Day` → `valentine-s-day`), so the arm went and `’` splits like `'`. | R |
| `.then(\|\| label.clone())` while `label` was still borrowed by the chapter number | Compute the values that borrow first, then move the owned value with `then_some`. | R |
| `if chapter.locked { bail!(..) }` at the top of `get_page_list`: "I think this check is unnecessary" (both PRs) | The reader requests the chapter and lets the site's page decide; report a lock only from what the page shows. `check-sources.py` fails the early bail. | R |
| The home row skipped locked chapters even with Show Locked Chapters on: "it would be fine to select locked chapters here" | With `showLocked` on, home rows take each series' newest chapter, locked or not. Rinko's paid home rows link to `#`, but their `data-title` gives the WordPress slug (41 of 41 live rows matched the series page's permalink once apostrophes were dropped), so the key comes from it without a request. | I |
| `labels.first().cloned().unwrap_or_else(\|\| slug.clone())`: "you should be able to borrow this as a `&str`" | Borrow a value that is only read (`map_or(slug.as_str(), String::as_str)`). | R |
| `language` on a home row's chapter: "I don't think the app uses this field, so setting it isn't necessary" | Leave `language` and `url` off `MangaWithChapter` chapters in `home.rs`; chapter lists of a multi-language source keep `language`. `check-sources.py` notes both in `home.rs`. | N |

### From our own reviews of `multi.onisaga` and `en.templescan` (in-app checks, 2026-11-28)

| What was flagged | The rule | |
|---|---|---|
| Spotlight `BigScroller` hid both the `Suggestive`/`18+` badge and series metadata when `catalog/home` omitted genres (`tags: None`) | `HomeBigScrollerView` gates the entire bottom pill row — including the content-rating badge — behind `if let tags = entry.tags`, and has no status or chapter-count slots of its own. When a hero endpoint omits genres, build `tags` in the site's slide order from card fields already present (`[origin, status, chapter count across chosen languages, demographic, form]` with a `"Comic"` fallback) rather than fanning out per-slide detail calls. | — |
| Adult covers arrived blurred (`x-art: blur`) from `media.onisaga.com` or blank as bare `/api/covers/...` paths once age-confirmed, and adult reader pages failed on the media subdomain | A `__Host-` cookie is host-only and never reaches a `media.*` subdomain, so rewrite gated covers and pages to `BASE_URL` where `URLSession.shared` sends the cookie; also prefix leading `/` with `BASE_URL` when an API returns signed-in adult media as root-relative paths while keeping safe URLs absolute. | — |
| Full original covers (~472 KB JPEG) loaded slowly compared with card-width covers (~65 KB WebP at `w=480`) | Request the largest card width the site's own grid uses (`w=480`), joining with `&` or `?` depending on whether the cover URL already carries a query. | — |
| `contentRatings` defaulted to `"safe"` only on a `contentRating: 1` source, and a search `Content rating` filter could not unlock `Mature`/`Explicit` titles gated behind OniSaga's 18+ prompt | On a `contentRating: 1` source, include `"suggestive"` alongside `"safe"` by default while keeping explicit 18+ levels opt-in (`check-sources.py` **F**). Where a site gates adult titles behind an 18+ confirmation cookie (`POST /api/age-confirmation`), mirror its cumulative prompt in `settings.json` (`All ages`, `Include suggestive`, `18+ · I'm 18 or older`), drive confirmation from that setting alone (failing on non-2xx confirmation responses), omit an ineffective search rating filter, and retry direct detail/reader calls once on HTTP 403/404 so saved library entries and deep links still open. | F |
| Uploaded chapters titled `"Chapter 46 46"` kept `"46"` as a custom chapter title | After stripping volume and chapter prefixes, treat a remainder whose whitespace-separated words all parse to the chapter number as a duplicate number, while keeping numbered prose (`"100 Years Later"`). | — |
| `"title": "Only show works with readable chapters"` on a `check` filter with no `"name"` | `CheckFilter` decodes both `"title"` (section heading) and `"name"` (row label, `CheckFilterView.swift`); put the site's short heading in `"title"` (`"Availability"`) and the toggle label in `"name"` (`"Readable Chapters"`). `check-sources.py` notes a 6+ word `"title"` without `"name"`. | N |
| `DynamicFilters`, `DynamicSettings`, taxonomy caching and tag-tap routing sat in `lib.rs` alongside `home.rs`, and hyphenated/diacritic pills (`One-shot`, `Art book`, `Other Asian`, `Shōnen`) missed taxonomy slugs | Put dynamic filter/setting builders, per-instance `RefCell<Option<...>>` taxonomy caching and tag-tap routing in `src/filters.rs` (`check-sources.py` **N**); map spaced/hyphenated enum labels before slugifying and fold Latin diacritics in `slugify`. | N |
| Novel-exclusion fields (`medium`, `content_kind`, `kind`) were kept from bundle Zod enums although OniSaga serves zero novels | Verify the live site's tabs and catalogue before adding guards for unused bundle schema variants (`"novel"`, `"text"`), and delete dead guards. | — |
| Temple Scan's `/challenge` 307 redirect kept firing despite a `Verify` web-login setting, and `Sec-Fetch-*` headers caused 403s on `media.templetoons.com` | Probe browser navigation headers (`Accept`, `Sec-Fetch-Dest: document`, `Sec-Fetch-Mode: navigate`, `Sec-Fetch-Site: none`) on plain requests before adding a WebView `Verify` login (whose `WKWebsiteDataStore` shares no cookies with `URLSession.shared`), detect challenge pages by script URL (`/app/challenge/page-`) rather than `<title>`, keep `Sec-Fetch-*` off image CDN requests when `Referer` alone works, and decode HTML description entities (`&#x27;`) via `Html::parse_fragment` rather than hand loops. | — |

### From the obsidian template (our own check against merged sources and every row above, 2026-12-04)

The template went to `main` with every gate green and these still in it. The row-by-row check
is in `docs/operations/obsidian-kkantan-rows.md`.

| What was flagged | The rule | |
|---|---|---|
| `qs.push("q", query)` with an `Option` sent `limit=24&offset=0&q&sort=newest` on browse with no search | `push(name, None)` writes a bare key. Push an `Option` only inside `if x.is_some()`, without unwrapping and rewrapping it (#908). `check-sources.py` notes an unguarded push. | N |
| `query.map(str::trim).filter(\|q\| !q.is_empty())` passed the empty-query rule | Its pattern had no `:` in the character class, so `str::trim` hid the call. The rule now covers any chain from `query` to the emptiness filter. | F |
| `query.trim()` before searching | Send the query as typed (#903); trim only a pasted link before matching it against the base url, as `multi.mangaball` does. `check-sources.py` notes the trim. | N |
| `fn into_manga(self) -> Manga` on the API types | `impl From<..> for Manga` and `map(Into::into)` (#624); keep a method only where it needs arguments `From` cannot take. `check-sources.py` notes the inherent method. | N |
| A `NaiveDateTime` fallback for a date shape no capture showed | Parse only shapes the site returns. kkantan prefers `parse_date` (#900, #909); keep chrono's `parse_from_rfc3339` only where one format cannot read every shape, as here (`…15.62998Z` and `…00Z`). `check-sources.py` notes a hand parse. | N |
| `decode_uri` on deep-link slugs, which 2 of 187 merged sources call | Before the first draft, act on every rare name `upstream-usage.py` prints: replace it with the usual equivalent or write down what the site needs it for. | R |
| The home's latest url built by hand beside `browse_query` | Build every request for one endpoint with the same query builder, so a home row and its see-all listing cannot drift apart. | R |
| A `check-sources.py` exception for Iken v2 left after the module was removed | Delete a special case in the checker, the docs and the tests in the commit that removes what it covered. | R |
| Blank page links dropped with `.filter(\|url\| !url.is_empty())` | Fail the chapter when any page link is blank (the page-list row from #902). `check-sources.py` notes a blank-url filter. | N |
| Type and status filter ids sent with `set`, which encodes | Values from `filters.json` ids are already safe; use `push_encoded` (#908). Genre names and typed text keep the encoding call. | R |
| Credits split on `,` and `&` without a page of real credits; the owner's captures then showed `CHT / Yir` and `Juicy Rinsy , Subing` and no `&` | Choose separators from captured credits of several multi-credit series (the MangaTaro row above), and test the real examples. A row marked PASS ("`/` is not a separator here") needs the same evidence. | R |
| A 135-line HTML to Markdown converter from novel reading, kept for descriptions on sites that list a Novel type but serve no novels (owner's check) | Port only what the site serves now. Keep a filter option the site offers, but add novel reading once a novel exists to test it. | R |
| `<br>` lines in a description joined into one paragraph | Count the tags real descriptions use before choosing a parser. For `<p>` and `<br>`, do as merged `en.mkissa` does: `</p>` ends a paragraph and `<br>` is a Markdown hard break (two spaces and a newline) on details. | R |
| Consumer `lib.rs` blocks of five CSS selectors per home row (owner: "i dont think anyone adds stuff like this") | When consumers share an engine, the template owns the markup: name each row after what draws it and let the consumer list rows and headings, as upstream Toonz consumers do. Selectors in `Params` stay for per-site overrides of one value (madara, elftoon). No `""` sentinels for "none": a variant without a heading has none by construction. | R |
| Renascans' `/api/v1` answered 403 in the app while its home page loaded (owner's log) | Compare request context with controlled browser calls. V6 already sent `Accept: */*`, `Sec-Fetch-*` and a root referrer but still failed on-device. Browser calls with the root referrer returned 403, while a full series referrer returned 200 even with cookies omitted. Use the site browse page as the API referrer, as the reference client does, and verify the outgoing header through a loopback contract. Device behavior remains a separate check. | R |
| A `released_at` of `0001-01-01T00:00:00Z` dated a chapter year one | An unset date can come as a zero value rather than null; count the values in captures and fall back when a date is not after the epoch. | R |
| A big scroller slide's status badge put first in its tags (kkantan on #948: "why set this as a tag instead of the manga status?") | Read the badge into `manga.status` only. The old row asked for a status tag because `HomeBigScrollerView` has no status slot; the reviewer prefers the status field, which the details page shows. | R |
| Comments such as "The home page's Latest Releases." and "A chapter path's number, as in /manga/<slug>/chapter-12.5" over code that says the same (owner's correction, after a review that had already cut comments) | Read each comment as the reviewer would: delete it unless the code cannot say why (a site quirk, an order that matters, a runner difference). Test comments follow the same rule. | R |
| Page links signed with `exp=` that expire after 30 minutes | Put the chapter id in each page's `PageContext`; in `get_image_request`, renew an expired link from one chapter request cached for that chapter, never one request per page. | — |
| Renascans v7 loaded 11 page entries but the reader spun because `content/...` API paths were passed through as image URLs | Compare raw API page strings with rendered `img.src`. Resolve relative paths under the site's `/uploads/` directory, preserve signed queries exactly, and apply the same conversion before page renewal and to cached page-list inputs. The browser confirmed the mapping on all 11 entries; the portable regression downloads image bytes from relative, root-relative and absolute fixtures. | R |

### From #940, #948 and #950 (December 5)

| What was flagged | The rule | |
|---|---|---|
| `query.as_deref().is_none_or(str::is_empty)` in Madara's browse check ("I don't think the query will be empty.", #940) | Test `query.is_none()`: the app passes `None` for no query. `check-sources.py` fails `is_none_or(str::is_empty)` and `is_some_and(\|q\| !q.is_empty())` on a query too. | F |
| A Cocomic consumer overriding details, chapters, pages, deep links and listings ("at this point it seems like the template isn't even necessary since everything is being overridden ... are there other properties we could add to params", #940) | Before overriding an `Impl` method, try the template's `Params` selectors and its default parser on captured pages. Cocomic now keeps only the request headers, status and rating maps, the image host rewrite and its home; selectors cover the rest. | R |
| A MangaFree icon with its glyph on black ("it might be better to put it on a white one instead since the text isn't very readable, and it has a white background in the letter holes", #940) | Put a glyph-only logo on the background its own letter holes show, usually white, with a margin; check the 128×128 result by eye. | R |
| `"refreshes": ["content", "listings"]` ("you can remove `listings` from `refreshes`, because `content` already refreshes listing results and this source doesn't implement dynamic listings", #940) | Refresh `listings` only from a source or template that registers `DynamicListings`. `check-sources.py` notes it: many merged sources still send it, `multi.onisaga` among them. | N |
| A Livewire chapter list locking only `img[alt=Coin]` rows ("you use `img[alt=VIP]` elsewhere as well to check for locked chapters, but is it not relevant here?", #950) | Check every lock marker a layout can render in every place it renders chapters. The Livewire row template prints "the coin cost or VIP if not purchased", so its chapter list checks both, as its home already did. | R |
| Art Lapsa rated 1 with a "Show Adult Section" home switch while its other rows and search carry adult titles ("it would maybe be better to just mark the source nsfw and remove the setting to toggle the adult home section", #950) | When adult titles reach rows and search a switch can't filter, rate the source 2 and drop the switch, rather than hiding one row. | R |
| A Keyoapp `main_genres` select without `isGenre` ("I would probably also set `isGenre` to true for these filters", #950) | Every select or multi-select whose id is `genre`, `genres` or ends `_genres` sets `isGenre`. `check-sources.py` fails one that doesn't. | F |
| `fn browse_query(.., filters: Vec<FilterValue>)` that only reads them ("it would be better to pass in a slice here than an owned vector", #948) | A helper that only reads a collection takes a slice (`&[FilterValue]`); keep `Vec` where it consumes the values. `check-sources.py` notes it. | N |
| `fn timestamp(date: Option<String>)` ("I would personally just remove the optional altogether and call with something like `chapter.created_at.as_deref().and_then(timestamp)`", #948) | A parser takes `&str` and callers map an `Option` into it with `as_deref().and_then(..)`; no `Option` or owned parameter it does not need. `check-sources.py` notes it. | N |
| `title.text()` then `.trim()` ("the `text` result is already trimmed. this is done in a few other places where it can also be removed", #950) | `Element::text` normalizes and trims (aidoku-rs `imports/html.rs`), so compare or store it as it comes. Attributes and `own_text` are not documented as trimmed and keep theirs. | R |
| Kitsune Dawn rating series from tags when most adult ones carry none ("it may be good to have a source-level override for this", #950) | When a site's series are adult whatever their tags say, give the template a source-level override, as mangathemesia's `mark_all_nsfw`, and set it on that consumer; apply it everywhere the template rates a series. | R |
| Keyoapp's `update_genres.py` rewriting every `isGenre` filter ("we probably want to limit to the filter id being `genre` instead since now `main_genres` is also marked `isGenre`", #950) | A genre-capture script picks the filter it fills by id, not by `isGenre`: several filters can be genre filters with different lists. | R |
| VyManga's genre grid with chips floating over the next row, lowercase names, a duplicate `Adventure '` and genres that list nothing (owner's screenshots) | Capture genres with a committed script (`scripts/update_genres.py`): collapse whitespace in names, title case names the site gives all in lowercase or all in capitals (the merged Keyoapp capture's rule), keep the site's exact values in `ids`, keep one genre per value the search actually matches, and probe each genre to leave out those that return nothing. `check-sources.py` fails option names with line breaks or doubled spaces. | F |
| `BTreeMap` used for an unordered key-value lookup ("`aidoku-rs` exposes hashbrown's `HashMap` type which I assume would be better than a `BTreeMap`, since from what I can tell we don't need ordering", #952) | Prefer `aidoku::HashMap` (`hashbrown::HashMap` re-exported at the crate root) over `alloc::collections::BTreeMap` whenever key ordering is not needed. `check-sources.py` notes `BTreeMap` unless an adjacent comment explains why key ordering is required, in a source's template too (Dante's was missed until 2026-12-30, because only committed template changes were read). | N |
| `if page > 1 { return Ok(MangaPageResult::default()); }` in a listing that always returns `has_next_page: false` ("`has_next_page: false` is always set so this check is unnecessary", #955) | The app asks for page 2 only after page 1 reports a next page, so an unpaged feed needs no page guard; name the argument `_page`. `check-sources.py` notes it. | N |
| A single-use `fn chapter_request_url(key: &str) -> String` beside the source struct in `lib.rs` ("I would personally put this inline in `get_page_list`, or in `helpers.rs`", #956) | A free helper with one caller goes inline in that caller, or into `helpers.rs` with the other free functions; `lib.rs` keeps the source struct and its trait impls. Confirms the #872 row above; `check-sources.py` notes it, in `models.rs` as well as `lib.rs`; 14 merged sources keep one in `models.rs` (2027-01-01), so there it is a suggestion. | R |
| Reusing `manga.title` when the detail title selector fails could append ` (Novel)` twice ("if the title element selection fails and it reuses the existing title, this could potentially add the `(Novel)` suffix twice", #940) | Make title-suffix helpers idempotent (`!title.ends_with("(Novel)")`) before appending `" (Novel)"` so fallback titles or repeated detail updates never double-label a series. The label checked must be the one appended: Dante checked `[Novel]` and appended `(Novel)`. Check both when a site writes its own. `check-sources.py` notes appending ` (Novel)` without an `ends_with` check for that label nearby. | N |
| `base64 = { version = "0.22.1" }`, `serde = { version = "1.0.188" }` and `serde_json = { version = "1.0.105" }` in `en.cocomic/Cargo.toml` ("I would exclude the patch versions personally, but it's not a strict requirement.", #940; also #878) | Crates.io dependencies in `Cargo.toml` specify `major.minor` (or `major`) without patch versions (`"0.22"`, `"1.0"`). `check-sources.py` notes three-part versions on non-git/non-path dependencies, in the templates a change touches too. | N |

### From #967 (`en.toonkotsu` rework, December 12)

| What was flagged | The rule | |
|---|---|---|
| `fn cover(&self, ..)` cloning `self.cover` while its sibling `title(&mut self)` takes its field ("it seems like this function could also take `&mut self` like the `title` function and avoid this clone", #967) | A helper called while a struct is being converted into another takes `&mut self` and moves fields out with `Option::take` or `core::mem::take`; clone only what is read again afterwards. Confirms the #909 row. | R |
| Chapter dates parsed only as ISO timestamps ("it looks like it also can return simple dates like `2026-08-16`, so a fallback for those might be necessary", #967) | Tally every date shape across several titles' responses, older ones included, before choosing patterns, and try one `parse_date_with_options` pattern per shape. The test runner can't parse a date-only or quoted-literal pattern (`testing.md`), so check those in the app. | R |
| Adult detailed tags hidden when Suggestive is off even with adult ratings on ("if this is the same behavior as the site we can probably keep it, but it seems odd to me", #967) | When a visibility rule looks odd but copies the site, keep it and answer with the site's own code (`(rated < 2 \|\| showAdult) && (rated < 1 \|\| !hideSuggestive)`). | R |

### From the MangaPill and MangaKatana audit (2026-12-07)

| What was flagged | The rule | |
|---|---|---|
| `parse_date(&date, "%+")` passed tests in `aidoku-test-runner` while returning `None` for every chapter date in the app (`en.mangapill`) | Aidoku's `parse_date` family passes format strings to Apple's `DateFormatter` (`AidokuRunner/Imports/Std.swift`), which reads Unicode UTS #35 patterns (`"yyyy-MM-dd'T'HH:mm:ssXXX"`), never `chrono`/`strftime` `%` specifiers (`%+`, `%Y`, `%m`). `check-sources.py` fails `%` specifiers in `parse_date` calls. | F |
| `"supportsTagSearch": true` set alongside static `isGenre` multi-selects without a `"genre"` select handler (`en.mangapill`, `en.mangakatana`) | `AidokuRunner` (`Source.swift:306-326`) short-circuits `matchingGenreFilter` to `.select(id: "genre", value: tag)` when `supportsTagSearch` is `true`, bypassing static `isGenre` ID mapping and filter-chip preselection. Omit `supportsTagSearch` when all series tags belong to a static `isGenre` filter (and normalize tag casing to match `filters.json` options). | R |
| `"hidesFiltersWhileSearching": true` and an `else` branch discarding filters on `mangapill.com/search`, and a multi-select `status` on `mangakatana.com/manga` | Probe the live search form and inline scripts before porting another client's assumptions: MangaPill's `/search` combines `q` with `type`, `status` and `genre`, while MangaKatana's jQuery unchecks sibling `status` checkboxes (`$_GET['status']` keeps only one value). | R |
| Legacy sources (`en.mangapill` v2, `en.mangakatana` v3 in `Aidoku-Community/legacy-sources`) prepared at upstream `version: 1` without `breakingChangeVersion` | Aidoku offers updates only when `info.version > installedSource.version` (`BrowseViewModel.swift:153`) and runs migration only when `installedVersion < breakingChangeVersion` (`SourceManager.swift:560`). Start fork and upstream releases at `legacy_version + 1` (the script's table holds every legacy ID; Omega Scans went out at v1 over v3 because it held only two), and set `breakingChangeVersion` to that version when series or chapter keys differ from legacy (#912). | F |
| `cell.select_first("div")` matched `cell` itself in `aidoku-test-runner` (`en.mangapill`), and `Chapter.title` kept `"Chapter 142"` / `"#12"` / `"Chapter 228: ..."` beside `chapter_number` | `scraper` includes the root element in descendant queries (`cell.select_first("label + div")` targets the value sibling), and `Chapter.formattedTitle` (`AidokuRunner.swift:257-287`) already prepends `Chapter X` / `Ch. X - `, so strip volume/group/chapter prefixes and set `title: None` when only the number remains. | R |

### From the check of `en.baetoon` and `en.lgbtoon` (2026-12-23)

Another assistant had edited both after they were first published; the owner's screenshot of
"Kiss Me if You Can" showed `*"Six months…"*` with its asterisks.

| What was flagged | The rule | |
|---|---|---|
| `escape_markdown` on both sites' descriptions, with a test that expected `First\\'s` | Read what a test asserts against the site's own text before trusting it: this one protected the bug. LGBToon keeps Markdown inside a single `<p>`, so its line breaks are raw newlines that `text()` on the whole element would flatten; decode each line on its own. | F |
| LGBToon opened any upload with the same `number` when the chosen one didn't open | A shared placeholder is not an identity. Prologues, notices and extras all arrive as chapter 0 (44 of 71 sampled series have several), so match those by name as well before opening one for another. | R |
| 40 lines parsing `Ch.`, `c.` and `N: Title` on BaeToon | Tally the names the API sends before parsing them: all 15,600 sampled chapters are `Chapter N`, so a title that repeats the number is dropped and anything else is kept. LGBToon does send `Vol.1 Ch.97` and `Chapter 51 SS END`, so its parser strips the number it repeats. | R |

### From #998, #999, #1010 and #1011 (December 25)

| What was flagged | The rule | |
|---|---|---|
| Arena's home shows adult series, and "series with the "adult" tag are also not classified as nsfw" (#999) | The MangaThemesia template rated a title NSFW only when the site printed `.restrictcontainer`, so rate by its genres as well, ignoring case: Adult, Erotica, Hentai and Smut are NSFW, Ecchi and Mature are Suggestive. When adult titles reach the home page and its cards carry no genres to filter by, rate the source 2. | R |
| BaeToon keyed series by the site's `<slug>-<id>` path ("would it be better to just use the ids from the api?", #1010) | When the API answers to the id alone, the id is the key and the slug only builds `url`: a slug can change with the title. Take it from every link too, so cards, details, pasted links and deep links agree. | R |
| "Korean Studio" kept as an artist beside a filtered "Korean Creator" (#1010) | Tally placeholder credits for each role separately: BaeToon sends one for authors and another for artists. | R |
| "it appears many chapters do not load for me" (LGBToon, #1011) | Request what the site's own links request. LGBToon links chapters by number, and an upload's id opens another chapter until someone has opened its number, so ids that failed had been written off as not hosted. The same mistake put ids in `Chapter.url` and left links by number unresolved. A test that expects a failure needs the site's own reader to fail as well. | R |
| Arena's site changed its theme while its PR was open, so browse, search and home returned nothing (seen in our live tests and a keiyoushi fix) | Rerun the live tests before answering review on a source, not only the ones a comment touches. A new card for the same theme goes in the template's selector lists; so do its home rows. Recheck the chapter date format too: an unread date becomes today without an error. | R |
| A page list that needs `Chapter.url` can be asked for without it (#998, `chapter.url` missing outside a series page) | Reader routing should work from keys. kkantan let Iken's stay ("see if any issues come up later, rather than changing key format"), so don't change a merged key format for it alone. | R |

### From the review of the Dante template (2026-12-30)

| What was flagged | The rule | |
|---|---|---|
| `BTreeMap` lookups in `templates/dante`, a rule already checked, passed every review of its sources | A source's review covers its template: the files changed since the base, uncommitted ones included, and any template upstream doesn't have. `check-sources.py` reads those and `verify-source.sh` lints them on their own, since clippy hides a dependency's warnings when it lints the source. | F |
| A chapter with no pages opened on an empty reader | `get_page_list` refuses an empty list, or one holding a blank url, with a message. `check-sources.py` notes one that builds pages and refuses nothing; 23 of 150 merged sources do that, so it is a note. | N |
| Asking the owner whether a site behind a 403 can work, when browser navigation headers were enough (Temple Scan, Paradise Scans) | Try the steps in [patterns.md](patterns.md), "Requests a site refuses", first, and say which were tried. | R |
| Atsumaru named the site's own Android app in its user agent, and the site blocked it twice within a week (v3, v4) | Leave the user agent out so the app sends its web view's, unless a device shows that one refused. A fixed one that every reader shares is easy to block, and the test runner's 403 is no evidence of what the app gets ([testing.md](testing.md)). | R |

### From #1028 (`en.mangahub`, December 31)

| What was flagged | The rule | |
|---|---|---|
| `self.access_key.borrow().clone()` before a later `borrow_mut` : "could you avoid the clone here with `as_deref` and then releasing it before the mutable borrow?" | Use the cached value inside its own statement, `let cached = self.key.borrow().as_deref().map(..);`, so the borrow ends at the semicolon and `borrow_mut` is free afterwards. `check-sources.py` notes `.borrow().clone()`, which no merged source has. | N |
| Excluding "Super Power" also hid "superpower", because names and slugs were compared on letters alone ("there's both a "Super Power" genre and a "superpower" genre") | Turn a name into the site's own slug and compare that exactly, as merged `en.rinkocomics` does in `slugify`. Check the rule against every genre the site lists, and look for pairs that differ only in punctuation. | R |

### From #1029 and #1031 (`en.templescan`, `en.paradisescans`, January 1)

| What was flagged | The rule | |
|---|---|---|
| `Ok(extract(&flight, r#""series":"#).unwrap_or_default())` on a page's data ("I would maybe return an error if the extraction fails, in case of an update in the future, instead of just unwrapping into an empty list", #1029) | When the page no longer holds the property, return an error naming what is missing. An empty array the site sent is still an empty list. Home keeps the rows that loaded and returns the error only when none did. `check-sources.py` notes it. | N |
| `.map(\|chapter\| Chapter { ..chapter.into() }).filter(\|chapter: &Chapter\| ..)` ("it would be a little nicer to filter before parsing dates and all chapter field data", #1031) | Filter the site's own records, then convert what is left. When the lock takes more than one field, put it in a `locked()` method on the record and use it in both places, as merged `templates/iken` does. `check-sources.py` notes it. | N |

### Missed earlier, from #970 and #989 (found rereading every merged PR, 2027-01-01)

| What was flagged | The rule | |
|---|---|---|
| A retry address added to every failed image ("is this okay to run on cover images as well or should it be limited to only page urls?", #970) | `get_image_request` and `process_page_image` can be handed covers and chapter thumbnails as well as pages. Limit a page-only rewrite or retry to the page endpoint's address. | R |
| 1,728 tags in one filter ("the app appears to stutter loading them all in the filter menu sometimes", "sources like nhentai only use tags with at least a certain number of linked series", #989) | Capture each tag's series count and keep the tags with enough of them: NovelPing keeps 771 with 25 or more. `check-sources.py` notes a filter with more than 800 options; the longest merged one has 771. | N |

### From #1033, #1035 and #1042 (`en.philiascans`, `dante`, `en.lagoonscans`, January 1)

| What was flagged | The rule | |
|---|---|---|
| Hide Locked Chapters refreshed `content`, though Just Updated ignores it ("since changing this setting doesn't update the Just Updated component, I don't think refreshing content is necessary", #1033) | A setting read only for the chapter list or the reader has no `refreshes`. Keep `content` when home or a listing reads it, as `templates/dante` and `en.springtoons` do for locked chapters. | R |
| Hot This Week sent `views` in the listing and `trending` in the sort menu (#1033) | One name, one value. When the site takes two values for the same list, read its script to see which its own menu sends, and use that one everywhere. | R |
| Latest Updates showed only comics on home, and comics with novels once opened ("is it possible to adjust that?", #1035) | A listing opened from a home row holds the same kind of series as the row. Test each listing against what its row shows. | R |
| `sort_unstable_by_key(\|entry\| Reverse(entry.created()))`, which parses a date at every comparison ("some sort of caching might be good for this so it only parses the created date once per entry", #1035) | Use `sort_by_cached_key` when the key parses a date or builds a value, as merged `en.flamecomics` does. A plain field needs no cache. `check-sources.py` notes it. | N |
| A list requested anew for each page, at an address that changes every five minutes ("I wonder if it's possible for the results to shift as we move on to page 4", #1042) | When the source cuts the pages out of one list itself, later pages use the list the first page opened with. Keep what names it in a `RefCell`, as merged `multi.lanraragi` keeps its offset. Keep one for each query and its filters: the source's own search and the global search share the source, so a single value lets one search move the other ("I think technically this isn't sufficient"). | R |
| Viewers set from the site's types, though its "Manga" and "Comic" titles are long strips too ("we should probably just enforce the webtoon reading mode", #1042) | Open a chapter of each type before mapping types to viewers. When every type is a long strip, set `Viewer::Webtoon` for all. | R |

### From #1043, #1044 and #1045 (`en.mangago`, `en.mangatown`, `en.mangahere`, January 2)

| What was flagged | The rule | |
|---|---|---|
| `layout(pages: Vec<Option<Document>>)`, fed by a `.collect()` and turned back into an iterator ("instead of forcing it to be unnecessarily collected into a vector twice", #1043) | Take `impl Iterator<Item = ..>` when the function only walks the values once, and call `next()` on the mapped responses directly. | R |
| `href.strip_prefix(BASE_URL)?` on a link read with `attr("href")` ("ensure the `href` here is always absolute, since it exits if the base url isn't stripped", #1043) | Accept a relative link too: `abs:href`, or `strip_prefix(BASE_URL).unwrap_or(&href)`. Use the second when a link can hold a raw space, which the app's `abs:` refuses before iOS 17. | R |
| A heading found by its position, then a second select indexed by it ("there could be some `div:has(> h2)` that doesn't have a `div` sibling", #1043) | Find the element and take its `next()`. | R |
| Released In and Released Before, two boxes writing one parameter ("do the same thing as the site with a select for on, before, or after, and then an input for a year", #1044, #1045) | One filter for each parameter. Build a comparison as the site does, a select beside one input, and leave out a choice the site ignores. | R |
| `if let Some(pages) = image_list(&html) { return Ok(pages); }` ("could this list of pages end up empty? I would maybe continue on to the fallback if it is", #1045) | A reader with a fallback treats an empty list as missing. | R |
| Chapter links from the site's other reader opened nothing ("switching to the scroll reader on the mobile site uses the `/roll_manga/` path", #1045) | Switch the site's reader modes on a phone and a desktop, and take every address they use in the deep link. | R |

### From the owner's app check (`en.mangahere`, January 1)

| What was flagged | The rule | |
|---|---|---|
| Every home banner opened a 404: the site had removed the series and kept the banners ("it seems some of the banners on mangahere answer w this") | Open every series a banner or pinned row links before adding it, and keep a live test that does. Leave the row out when none open; don't request each card on every home load to filter it. | R |

## Product rules

Commercial price, sale, discount and purchasing controls are omitted from source forms,
filters and settings. Chapter visibility controls remain useful: Show Locked Chapters
uses `showLocked`, defaults off and only appears where chapter lock metadata exists.
Mixed comic/novel catalogues use `labelNovels`, default on, to append `(Novel)` without
changing keys or reader routing, unless the site already marks its novel titles: Rinko Comics
ends them in `[Novel]`, so it has no such setting and shows titles as written (owner's call). A
site that marks novels only with a card badge (Madara's "Novel (…)") gets `(Novel)` from that
badge with no setting (owner, Gourmet Scans). Eternal has novels but no locked chapters; its novel
catalogue form uses `type=novel`.
