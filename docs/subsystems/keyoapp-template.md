---
title: Keyoapp template
type: subsystem
created: 2026-11-08
updated: 2026-12-23
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/imp.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/home.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/test.rs
  - code: .github/workflows/test.yaml
  - code: scripts/tests/test_template_tests.py
  - code: scripts/test-http.py
  - code: scripts/review-contracts.py
  - code: templates/keyoapp/scripts/update_genres.py
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/v2.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/src/models.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.asmotoon/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.genztoons/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.genztoons/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.genztoons/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.lunatoons/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.kaizenscan/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.sirenscans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.asmotoon/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.timelesstoons/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.kewnscans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.erisscans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.mistscans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/sources/en.grimscans/res/filters.json
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/81e42e5312cda0aed39d174c3dcf3b2797f858c0/templates/keyoapp/README.md
  - code: scripts/check-upstream-scope.py
  - ext: https://github.com/keiyoushi/extensions-source/tree/main/lib-multisrc/keyoapp
  - ext: https://github.com/Aidoku-Community/sources/tree/a6ec13ae4127331c8edee6bad469144245b1db8a/templates
  - ext: https://github.com/Aidoku-Community/sources/pull/872
  - ext: https://github.com/Aidoku-Community/sources/pull/869
  - ext: https://github.com/Aidoku-Community/sources/pull/865
  - ext: https://github.com/Aidoku-Community/sources/pull/824
  - ext: https://github.com/Aidoku-Community/sources/pull/666
verified_at: efa5501
---

Keyoapp and all ten consumers merged in [888](https://github.com/Aidoku-Community/sources/pull/888)
and left main after snapshot `81e42e5`. The complete template, consumers, tests and loopback
fixtures remain on [merged-sources](https://github.com/PoppingMangoSources/popmango-aidoku-sources/tree/merged-sources).
The implementation details below describe that preserved snapshot; subsequent maintenance
starts from the current upstream template/consumers and restores only the needed fork tests.
The V2 and Livewire update merged as [950](https://github.com/Aidoku-Community/sources/pull/950)
(`f099422`) with Art Lapsa, Genz Toons, Kitsune Dawn, Rithar Scans, Timeless Toons and Writer
Scans; those six left main after snapshot `7b14622`, while `templates/keyoapp` stays on main for
future consumers (owner's call, 2026-12-09).

> ⚠️ `merged-sources` holds one `templates/keyoapp` for all fourteen archived consumers, so
> archiving a template update rebuilds the older ones against it. The 950 template reads coin
> chapters from `data-ch-locked="1"`, and four older home fixtures (Asmotoon, Kaizen, Luna,
> Siren) marked them only with a coin image until `2061723` added the attribute. Run every
> archived consumer's `review_` tests before pushing a template copy there.

> ⚠️ No Keyoapp consumer remains on main, so its consumers and dedicated HTTP fixtures are
> archived together. The main test workflow retains the active MangaThemesia/Iken HTTP
> suites. Portable public-API contracts remain on main and run against candidate worktrees;
> CI calibrates contract edits against canonical upstream. See [[source-checks]] for the
> enforced lessons and manual-evidence boundaries.

The Keyoapp template ports keiyoushi's first-generation `Keyoapp` library: a site lists its whole
catalogue on `/series/`, a series page carries its chapters, and a chapter page its images. Genz
Toons is the first consumer; the same live checks (catalogue, details, chapters, pages, home,
chapter deep links) passed against Grim, Mist, Eris, Kewn and Timelesstoons on 2026-11-08.

> ⚠️ The second generation is `KeyoappV2` in `templates/keyoapp/src/v2.rs`, with Asmodeus,
> Siren, Kaizen, Luna Toons and Mist as consumers (keiyoushi still files Kaizen under the first).
> A plain sandbox HTTP client can receive 403 while Firecrawl or the Aidoku runner succeeds;
> report runner results separately from browser observations. Art Lapsa, Kitsune Dawn and Rithar are
> custom in keiyoushi (`/series/` is a 404). MeiToon answers "the website has been stopped".

> ⚠️ V2 search is `/?_ajax=search` with `q`, `sort`, `type`, `status`, `tag[]` and
> `offset` (20 a page), answering `{html, has_more}`; the site filters, so `has_more` is the next
> page. A–Z sorts the raw titles, so ones with a leading space come first; that is the site's
> order. A tapped tag sends its name lowercased as `tag[]`, which is how the browse ids read.

> ⚠️ V2 sites pick one of two series layouts: Asmodeus's banner one (`h1.l2-title`,
> `.l2-meta span` "Mangatoon · Action · Ongoing", `p.l2-by`, `.l2-tagline a`) and Siren's,
> Kaizen's and Luna's labelled blocks (`div.bg-surface.rounded-lg` holding a `.text-xs` label
> and a `span.text-sm` value, tags as `a[href*='tag%5B%5D']`, cover from `og:image`). Details
> read the first and fall back to the second. An unknown slug answers 200 with no
> `[data-series-uid]`, so details fail with "Series not found".

> ⚠️ V2 chapters come from `/?_chapters_html=1&series_slug=` as `{rows_html}`; coin rows carry
> `data-ch-locked="1"` and are skipped. A new series can have no chapters at all, so the live
> tests pick the first series that has one. Dates are short ("4h ago", "6d ago").

> ⚠️ The V2 home is one row per `section` under its first `h2`. Featured cards put the title in
> `title` (Asmodeus) or an `h3` (Kaizen's image slider); Recently Updated `article`s become a
> chapter list of the newest free chapter. Novels stay, with the site's own titles ("[ Novel ] …"
> on some Asmodeus cards). Editor's Choice repeats for mobile and its `data-ec-clone` copies have
> no title, so both drop out. Its cards are covers and titles only, so it is a card row, not a big
> scroller. Search cards reuse the same card conversion.

> ⚠️ Newly Added cards can sit inside `#home-newly-added` or in its immediately adjacent
> `#series-grid`. Scope the fallback with `#home-newly-added + #series-grid` and use the normal
> card conversion; a document-wide lookup can attach an unrelated grid to an empty row.

> ⚠️ Trending uses Today from the initial homepage. Most Reviewed uses Month by the owner's
> explicit choice, with one extra request when that row exists. Keep these defaults separate.

> ⚠️ A V2 series and chapter share the path shape (`/slug`, `/slug-chapter-4`), so a deep link
> fetches the page: `[data-series-uid]` makes it a series, and `#sidebar-ch-list` names a
> chapter's series in `data-series-slug`.

> ⚠️ The site ignores `q`, `genre`, `type` and `status` on `/series/` (every request returns all
> 263 Genz cards), and filters in the browser from each card's `title`, `tags`, `data-type` and
> `data-status`. So search reads the one page and filters it the same way, with no next page,
> as keiyoushi does. A card's `title` attribute also carries the alternative titles, so a query
> matches those too.

> ⚠️ Genres, types and statuses are each site's own lists from the `initializeDropdownMenu`
> script, written to the consumer's static `filters.json` (the template's README has the
> console snippet), so tags are tappable without `supportsTagSearch`. Every filter is
> include-only, as on the site and in keiyoushi: a series needs every chosen genre and any one
> chosen type or status, and none can be excluded (the owner's call; the local filtering could
> exclude, but the site offers no such control).

> ⚠️ A card's `tags` is a JSON list (`["Drama","Sports"]`, apostrophes written `___`), and a
> name can hold a comma ("Host Club, Unrequited Love" on Kaizen), so it splits between quotes.
> Some Genz names carry stray spaces and tabs (`" \taction"`, `"shounen  "`), which the site's
> own filter then misses; the template trims them.

> ⚠️ A pasted series link (`<base>/series/<slug>/`) as the query finds that card by its path,
> with or without the trailing slash, query or fragment, from the same catalogue page. Normalize
> absolute card hrefs before comparing: Genz serves absolute links. Missing catalogue markup
> is an error, while a present but empty catalogue is a valid empty result.

> ⚠️ An unknown series redirects (302) to `/not-found/`, which has no `div.grid > h1`, so the
> details and chapter paths fail with "Series not found" rather than return an empty series.

> ⚠️ A series page links only its first genres above the title (Mechanic: Slayer shows Action and
> Adventure of six), so details tags are those, as the site shows and keiyoushi reads. Its
> `meta[name=keywords]` starts with every genre, then a per-site tail of brand and type words
> (Timelesstoons' tail even lists Action and Shounen), so it can't give the tags, but the
> content rating reads it too: an Eris series linking Romance and Drama lists Mature and Smut
> there, and rated Safe before.

> ⚠️ Novels appear among comics everywhere, unlike in keiyoushi, which drops them. First
> generation novel chapters are text in `div.tiptap.novel-reader` (`p` with `em`, `strong`,
> `span`, `br` on Genz, Mist and Timelesstoons), read as one Markdown paragraph per `p`, since the
> reader's Markdown overflows its stack on one long paragraph; text is escaped, so a `<Status>`
> window reads as `\<Status\>`. Escape only Markdown syntax, since escaping ordinary punctuation
> adds inline nodes too. Emphasis closes before each paragraph break, including a `<br>` inside
> `strong` or `em`, and reopens in the next paragraph. Second generation novel chapters (Asmodeus, Siren) mix image pages
> (`img.reader-page`) and written ones (`div.reader-page` holding `.prose-note` paragraphs), so
> each reader page is read as one or the other. The chapter page itself says which, so reading
> needs only the keys; merged sources put a novel flag in the key only because their APIs read
> novels from another endpoint. Novels get `Viewer::Unknown`, as in the merged novel sources.
> Walking text nodes needs `child_nodes`, which raises every consumer's `minAppVersion` to 0.8.3.

> ⚠️ A latest poster carries a 5px blurred copy of its cover as a backdrop before the series link
> (Kewn), so a card's cover is looked up inside the link first.

> ⚠️ Details labels ("Status", "Author", "Artist", "Type") are read through the children of a
> `div.grid` whose first child names the label in a `span` and whose second child holds the
> value. The test runner cannot walk siblings, and the page's search menu uses the same words
> with no value beside them. Avoid reintroducing `+` selectors for this layout (Grim and Mist
> previously showed the wrong reader in the app).

> ⚠️ About half the series on Grim, Mist and Timelesstoons have no synopsis anywhere (no
> `#expand_content`, no meta description), so a missing description is `None`, not an error.

> ⚠️ Coin chapters carry `img[alt=Coin]` and need a login, so chapter lists and Latest Updates
> skip them; "Upcoming" rows are links with a future date and an `Upcoming` badge, also skipped.
> Dates are "6 hours ago" or "Aug 3, 2026".

> ⚠️ Pages are `#pages > img[uid]`, and the reader builds each url from a `realUrl` template in a
> script (`https://cdn.meowing.org/uploads/${uid}` on every site checked), which needs no referer.
> An image without a `uid` fails the page list rather than dropping that page.

> ⚠️ The home is generic: every `h2` over cards becomes a row in the site's order, with the
> untitled featured slider first. Latest Updates is a chapter list of five per page; Pinned
> Series uses the same `.latest-poster` markup, so the heading tells them apart and Pinned is a
> card row like the rest. Some rows repeat for the mobile layout ("Editor's Choice"), so titles
> are kept once; headings with no cards ("Sync Local Library") and Bulk Discounted Series (coin
> chapters for sale) are skipped (the owner's call). Genz's Pinned Series lists the same series
> as its Latest Updates, so Genz hides it with `Params::hidden_rows`; Mist, Timelesstoons and Eris
> keep theirs.

> ⚠️ A row's cards are found by climbing at most three parents from its heading, and the climb
> stops at a block holding another row's heading: otherwise a heading with no cards near the
> top of the page reaches `<body>` and takes every card on it (caught by the offline fixture).
> `parse_home` is apart from the request so `review_` tests can check the layout against a
> cut-down page with no network.

> ⚠️ The featured slider is covers on Genz (`aspect-[0.74/1]`) and 2:1 banners on Mist, Kewn
> and Timelesstoons (`aspect-[2/1]`, 1000px wide), so a banner slider is an image scroller sized
> 400 by 200 and the rest a card row. The class of each `a.splide__slide > div` is compared in
> Rust: the selector `[class*='aspect-[2/1]']` matched Genz's covers in the app (showing them as
> cropped banners) though the runner read it correctly. The banner slides carry only a title and the image: Mist's
> descriptions and genres belong to its Collections carousel (themed groups, not series), so a
> big scroller there would cost a details request per slide. Chromium shows `--clone` slides
> that the script adds; the served page has none.

> ⚠️ Editor's Choice is a big scroller. Its picks are `.editor-pick-button` divs with no link:
> the site's script opens `/series/<data-id>`, loads the cover from `data-img` on the upload
> host and decodes `data-description` from base64. The key keeps the trailing slash so it
> matches the search cards, or the same series would be added to the library twice.

> ⚠️ A chapter path holds the series id, not its slug, so a chapter deep link fetches the chapter
> page for its series link, skipping the menu's bare `/series/` link (Kewn's chapter pages put it
> first).

> ⚠️ The submission branch is `feat/keyoapp-template`. `check-upstream-scope.py` validates a
> `feat/<template>-template` or `fix/<template>` branch through one of its changed consumers, and
> the pre-push hook verifies every crate it changes.

## Review against merged sources

The 2026-11-11 review used canonical upstream `9d24296`. Every production Rust line in
the six template modules and ten consumer entry points was reread, with manifests and
filter mappings checked as well. MangaK and VineTheme retain the same generic trait
delegates; Madara, MangaThemesia and MangaReader scope synopsis/metadata extraction;
FreeWebNovel and MangaPlus split credits; ReManga preserves order when deduplicating names.
Flame and NovelBuddy justify the separate text-node/element walk. The home parsers and
generation-specific requests remain separate: their layouts, pagination and reader formats
differ. No extra wrapper, renamed helper, dependency or abstraction was needed.
The rating parser now consumes tags once, following NovelArchive and RawDevart, instead
of cloning its iterator for repeated scans; rating precedence stays unchanged.

Validation for this review: all ten consumers passed formatting, warning-failing Clippy,
packaging and `aidoku verify`; their 18 offline regressions passed. The template passed
11 ordinary regressions and both loopback HTTP tests. The live suites passed for Asmodeus
(13), Siren (11) and Timeless (10); other live suites were not rerun. Repository gates passed
103 script tests, source rules, instruction synchronization and workflow checks. The separate
wiki link checker still reports eight existing missing NovelArchive paths. Device rendering
was not checked.

> ⚠️ Short V1 descriptions lack `#expand_content`. Accept the short synopsis paragraph as
> well as the expanded container. Both generations split credits on commas and ampersands,
> trim and deduplicate names without changing credit order. Empty bylines must allow the
> labelled author fallback; author and artist lists remain independent. The loopback regression
> exercises actual detail requests for short/expanded/empty/missing descriptions and both
> V2 credit layouts. Blank detail titles and slugs are rejected.

The 2026-11-09 audit covered the eleven commits from `fc3d3cf` through `ae92053`, every
Rust line in the template and ten consumers, their manifests, locks, resources and main-only
tests. The main rules, skill references, workflows, hooks and checking scripts were read
alongside the changes. Upstream comparisons used `a6ec13a`, including MangaK, MangaThemesia,
MangaReader, Madara, VineTheme and Zaimanhua templates, and NovelArchive, NovelBuddy and
Wenku8 for text chapters. The reviewer comments on #872, #869, #865, #824 and #666 were
checked individually; reusable new lessons live in the root guide and source-review reference.

| File | Responsibility and review decision |
|---|---|
| `templates/keyoapp/src/lib.rs:8` | Generic source/trait delegates, as in merged MangaK and VineTheme; keep this wiring explicit. |
| `templates/keyoapp/src/imp.rs:21` | V1 requests and full-catalogue filtering; a separate parser permits offline error and pasted-link checks. |
| `templates/keyoapp/src/v2.rs:26` | V2 search and chapter endpoints; preserve the site's pagination and separate protocol. |
| `templates/keyoapp/src/home.rs:14` | Both home parsers and their private row helpers; keeps layout logic out of request methods. |
| `templates/keyoapp/src/helpers.rs:13` | Shared conversions, dates and Markdown; `manga_from_link`, `manga_from_card`, `manga_from_page` and `chapter_from_link` name their inputs. |
| `templates/keyoapp/src/models.rs:1` | Two response objects matching captured endpoint fields; no shared response abstraction needed. |

> ⚠️ Search, home, pasted links and deep links must return the same series key. V1 keeps
> `/series/<slug>/`; V2 takes the canonical slug from the page. Strip query/fragment variants
> before classifying a deep link. The app already chooses the source by host, but arbitrary
> pasted search URLs still need an exact base/path boundary. Keep chapter identity separate
> from the displayed chapter number, including hyphens in the key.

> ⚠️ `chapter_from_link` owns V1 paid/upcoming filtering, so latest rows and chapter lists
> cannot disagree. Preserve both image and written V2 novel pages: Asmo currently serves
> each format, and the previous README's image-only claim was wrong.

The current filter IDs and order match every site's full definition, including all genre
options: Genz 105, Grim 39, Mist 66, Eris 79, Kewn 36, Timeless 192, Asmo 99, Siren 163,
Kaizen 245 and Luna 617. V1 has six type and four status values; V2 has seven sorts,
six type choices and three status choices. Browser-visible lists can be shorter than the
full DOM definition, so a visible-option count alone does not prove missing filters.

| Review | Checked against Keyoapp |
|---|---|
| #872 | V1 catalogue is one page, V2 uses `has_more`; chapters have no observed extra-page mechanism. Preserve complete keys, fail missing catalogue markup, keep absent values optional, avoid repeated allocations, keep helpers out of wiring and retain title/cover links. Icons retain each site's branding and pass 128px/opacity verification. No page-limit truncation exists. |
| #869 | No redundant included-values or higher-page guard; host dispatch is left to the app; listing conversions omit detail fields. |
| #865 | Untitled cards are skipped; no redundant chapter language or login-state logic. Search covers comics and novels through the same catalogue/API. Pasted URLs use a base/path boundary. Viewer/description belong to details; author and artist labels are read independently. Response fields match captured schemas. |
| #824 | Chapter requests need only keys; compact cards, SDK date parsing, ten consumers, sort-first V2 filters, static tappable genres, empty descriptions as `None`, observed coin/upcoming rules and explicit disabled exclusions. No speculative next-update timestamp is added. |
| #666 | No unused-variable suppression workaround; browse and query share one endpoint per generation. V1's local filtering remains necessary because the server ignores filter/query parameters. |

Normal request counts remain: V1 search/home/pages/details plus chapters each use one
request, direct series deep links use none and chapter deep links use one. V2 search,
pages, details, chapter lists and deep links each use one; home uses one plus one per `Page`
row (sent together), or plus the monthly review request without rows. Details plus chapters use
two with a partial details result. A valid pasted V2 series uses one, while an unrecognized
pasted page can fall through to search for a second. Neither generation fetches each card's
details to build rows.

> ⚠️ Main owns nine template `review_` regressions for canonical links, absolute hrefs,
> malformed catalogues, missing titles, unavailable chapters, novel paragraphs (including literal
> block syntax after breaks), and newly added row bounds. The ten consumers add offline
> layout/filter regressions. CI and pre-push now include
> changed templates as well as dependent sources; the workflow selection regression executes
> the actual shell step. Strip the template test module and test file on submission, as for
> source tests.

> ⚠️ On 2026-11-09 the Aidoku runner's live suites passed for Genz, Grim, Mist, Eris, Kewn,
> Timeless, Asmo and Siren. Kaizen and Luna's search requests returned HTTP 403 with a
> Cloudflare "Just a moment..." page instead of JSON, confirmed using the runner's own request
> implementation. Their offline fixtures, resource checks, compilation and package verification
> passed; browser/Firecrawl observations do not replace their blocked runner or device checks.
> The native relative/absolute date behavior and long novel rendering still need an app check.

> ⚠️ The fork checks HTTP status before parsing every template response. A non-2xx result
> returns `HTTP <status>` and logs the request URL, content type and a Unicode-safe preview
> capped at 240 characters. Malformed JSON and missing V1 catalogue markup also log the
> response without replacing the original parser error (`templates/keyoapp/src/helpers.rs:15`,
> `templates/keyoapp/src/imp.rs:31`). A `Page` home row whose page answers non-2xx is dropped, not the home; without rows, the
> monthly Most Reviewed fetch keeps its existing fallback.

`scripts/test-http.py:30` runs the ignored HTTP regression against a loopback fixture.
It checks 403/404/429/503 before decoding, successful 2xx responses, malformed JSON,
missing catalogue markup and bounded diagnostic output. Source tests runs it separately
when the changed crates include the template. The fixture needs no external website.

Validation on 2026-11-10: all ten consumers passed formatting, warning-failing Clippy,
packaging and `aidoku verify`; the template's nine ordinary regressions, the separate
HTTP fixture regression and 97 repository script tests passed. Eight live source suites
passed. Kaizen and Luna remained blocked by HTTP 403 Cloudflare challenge pages, now
identified directly in failure logs. Asmodeus initially compared different slugs from two
live responses; the filter case and full 13-test suite passed on retry. The existing upstream
submission was inspected without modification: scope and upstream CI checks passed.

> ⚠️ Mist now uses `https://mistscans.org` and V2. The old `.com` returned 522 while `.org` exposed the V2 catalogue and reader. Its series and chapter keys now use the V2 flat paths rather than V1 `/series/.../` and `/chapter/...` paths. Keep the source id `en.mistscans`.

> ⚠️ Genz Toon and Timeless Toons moved to `.net` and the V2 layout. Branch `fix/keyoapp`
> (2026-12-05, from upstream `36bc758`) moves both to `KeyoappV2` at version 2 with
> `breakingChangeVersion` 2, since V1 keys `/series/<slug>/` became `/<slug>`. Their filters
> come from the browse form through the template README's V2 snippet (Genz 103 genres,
> Timeless 209; every id is the lowercased label). Both keep `contentRating` 0, the owner's
> call, though their genres include Ecchi and Mature (Timeless also Smut), which rate those
> series per tag.

> ⚠️ Timeless uses a third series layout: `h1.l3-title`, credits as `.l3-person` (name in
> `.truncate`, role in `.l3-role`) and two unlabelled `.l3-fact`s, "Ongoing series" and
> "Manhwa". The fact that `status()` recognises (after dropping " series") is the status, and
> the other is the type. Genz joins credits with a slash ("Park Jungyeol/ wooden horse"), so
> `names()` splits on `/` as well as commas and ampersands.

> ⚠️ One `_chapters_html` response holds every chapter (130 rows on a Genz novel), and the
> slug alone is enough. Rows carry `data-ch-date` in epoch seconds, read before the relative
> text, and `data-ch-locked`. `showLocked` (off by default, the fork's policy) keeps locked rows
> marked `locked`; consumers without a `settings.json` keep hiding them. Discounted Series is a
> coin-sale row, hidden through `hidden_rows`. Locked rows move between series: on
> 2026-12-05 Genz's Pay to Win Martial God had none and its Crazy Villain novel had two, so the
> live tests name a series that has them.

> ⚠️ A third engine, Laravel Livewire, runs Art Lapsa, Kitsune Dawn and Ritharscans. The
> branch's second commit (`feat(keyoapp): add the livewire generation`) adds
> `KeyoappLivewire` in `templates/keyoapp/src/livewire.rs` and the three sources at version 1
> (Art Lapsa and Kitsune rated 1, Rithar 0, as keiyoushi rates them). It follows
> keiyoushi's KeyoappLivewire from commit `0239d3e`, rechecked against the live sites.

> ⚠️ Livewire search is a plain GET of `/search` with `title`, `page`, `sort`, `status`,
> `type`, `main_genres` and `genre`. `genre` takes one numeric id (`genre=1&genre=4` acts as
> 4, `genre[]` matches nothing), so it is an `isGenre` select, and tags are tappable through
> its options without `supportsTagSearch`. The next page exists only while `a[rel=next]` is
> a link. Keys are `/series/<uuid>` and `/read/<uuid>`: lists link absolutely, chapter pages
> relatively.

> ⚠️ Avoid `wire:key` selectors: the colon needs escaping, and escaping may not match in
> both the app and the test runner. Cards are read from series links that hold an image (each
> card links its cover and its title). Facts are `dt`/`dd` pairs walked as children, since
> the runner cannot walk siblings; the terms may be plural ("Authors"). Format gives the
> viewer, because the Type link's text is the origin language.

> ⚠️ Livewire chapters are all on the series page (one request, no partial result). Coin rows
> carry `img[alt=Coin]` in the list and `img[alt=VIP]` on the home's latest posters. Dates are
> "2w ago", "3mos ago", "1yr ago" or "New", so `chapter_date` gained weeks, months (30 days)
> and years; "New" stays undated. Removing those units fails the Rithar locked-chapter test.

> ⚠️ Livewire pages are `JSON.parse('...')` inside the `immersiveReader` x-data: a JavaScript
> string (`"`, `\\\/`) decoded as a JSON string, and then parsed again as a page list,
> which is why the template depends on `serde_json`. A locked chapter has no page list.

> ⚠️ Each Livewire consumer lists its home sections in `Params::home_rows` as (title,
> `Feed`, `Layout`), the way merged toonz takes `home_rows` and mangataro `sections`, in the
> order the owner asked for (2026-12-05). Home chapter rows carry no `url`, per #934. A branch
> named `fix/<template>` is a template branch to the scope check and pre-push hook; before
> that, `fix/keyoapp` fell through to a `merge-base` with `origin/main`, found none and the
> hook exited without a message. Art Lapsa: Featured,
> Popular (ranked, 3), Trending Free, New, Latest Chapters, One-Shot, Complete, Adult, The
> Best (ranked, 5). Kitsune Dawn: the same without Trending Free and Adult. Rithar: Featured,
> Popular, Latest Chapters, The Best (ranked, 5). A `review_home_layout` fork test pins each
> list. Headings match case-insensitively, so a row's title can differ in case from the site's.

> ⚠️ The Livewire home's Latest chapters list is the twelve newest updates, mostly coin
> chapters (1 of 12 with a free chapter on Art Lapsa on 2026-12-05). With `showLocked` off,
> `livewire.rs` swaps a `(Heading, Chapters)` row for `Tab("free")` (12 of 12). Rithar has only
> three free series, so its row never fills further.

> ⚠️ A V2 consumer with `home_rows` gets `parse_home_v2_rows`; one without keeps the page-order
> `parse_home_v2` and its monthly Most Reviewed patch. Keep that path even when no fork source
> uses it: Asmotoon, Kaizen, Luna, Mist and Siren use it upstream, and live only on upstream and
> `merged-sources`. It was removed once as dead code after a check of the fork alone. `Heading`
> takes the first `section` with that `h2` (Editor's Choice repeats), `Under` reads a heading
> shown under another title (Genz's "Recently Updated" as "Recently Updated Comics"), and
> `Page` fetches a path through the checked `fetch_all` (Most Reviewed's monthly fragment,
> `/recently-updated?type=novel`). `Big` cards take the description from the card's `p`, tags
> from `span.rounded-full` or Timeless's `.slider6-meta` ("Manga · Drama · Romance", type
> first), and the Newly Added "Author:" cell. Some Genz featured cards carry no genres at all.
> `check-sources.py` refuses any `Request::` in `v2.rs`, so requests go through helpers.

> ⚠️ Genre lists come from `templates/keyoapp/scripts/update_genres.py` (V2: the `/?browse=1`
> tag links; Livewire: the search form's genre select). It title-cases lowercase names the same
> way as `helpers::tags`, including the `ACRONYMS` list ("caring ml" is "Caring ML"); change both
> together, or filter names and detail tags drift apart.

> ⚠️ V2 recently updated rows are `a.ru-row`; coin rows add `ru-row--paid` and
> `data-ch-locked="1"` and no longer carry a coin image (Asmotoon, Lunatoons, Siren, Genz and
> Timeless on 2026-12-05). The exact date is `time[datetime]` (ISO with `+00:00`); the test
> runner drops the quoted `'T'` and returns `None`, so tests do not assert those dates.

> ⚠️ The featured carousel's classes differ by site: Rithar's is `section.home-slider` with
> `a.home-slider__link`, Art Lapsa's and Kitsune's `section.home-spotlight` with
> `a.home-spotlight__link`. All three mark the section `data-home-section="slider"`, which the
> template selects on. Selecting `a.home-spotlight__link` left Rithar's Featured row empty
> while its live test still passed, because that test listed Featured as missing.

> ⚠️ The Best repeats for mobile and holds Today/Weekly/Monthly panels; the template reads
> `[x-show*=weekly]`, nine series on each site against 11 to 21 across all periods. The live
> test fails above ten entries, which catches a fallback to every period. Announcements and
> Continue with have no series and fall out of the three-parent climb.

> ⚠️ New, One-shot, Complete, Free and Adult are tabs of the Latest chapters block, loaded
> by a Livewire call: a JSON POST to the `data-update-uri` of `script[data-update-uri]` with
> its `data-csrf` as `_token`, the `wire:snapshot` of `main#main-content > div`, and a
> `switchType` call naming the tab, with `X-Livewire: 1`. The answer's
> `components[0].effects.html` is the whole home component (about 400KB) holding that tab's
> posters. The tab POSTs go out together through `send_all`, so Art Lapsa's home costs one GET
> and up to four POSTs. `Tab("adult")` is sent only with the `showAdult` setting on.

> ⚠️ Without the home page's session cookie the POST answers HTTP 419. The app shares one
> cookie store, but the test runner keeps none, so the template copies the GET's `Set-Cookie`
> pairs into a `Cookie` header itself, as merged `zh.bilinovel` and `multi.ehentai` do. Both
> hosts join repeated `Set-Cookie` headers with ", ", which also splits expiry dates; pieces
> whose first part has no `name=` are dropped. Removing the header turns every tab row empty
> in the live tests. A failed tab drops only its row; the heading rows still load.

> ⚠️ The fork's live tests (15 for Art Lapsa, 14 for the others, passing 2026-12-05) stay in
> the session scratchpad until they are saved to `merged-sources`. The app has not been
> checked: the tab rows rest on the runner and the shared cookie store.

> ⚠️ The 2026-11-11 main CI failures are HTTP evidence before parsing: Grim's catalogue/home
> returned 522; Kaizen, Luna and Mist returned Cloudflare 403 challenge HTML. Fresh direct
> requests reproduced these responses. Firecrawl also received Grim's origin-timeout page,
> but loaded the other three catalogues. Do not change selectors or suppress live failures
> to make these responses pass. The passing template contracts are independent of those sites;
> an unknown-series test that merely accepts an error can also pass on a challenge.
> [[source-checks]] describes the retained logs and per-crate CI summary.
