# popmango-aidoku-sources -- documentation

Aidoku sources published from this fork, and the work behind their upstream submissions.

This directory is a wiki maintained by an LLM: linked markdown pages, nothing outside the
repository. The rules are in [`AGENTS.md`](AGENTS.md) / [`CLAUDE.md`](CLAUDE.md). The rules for writing sources live in
the root `CLAUDE.md` / `AGENTS.md`; this wiki records how particular areas work and the
traps found in them. It grows as work touches new areas.

## Start here

- Working on MangaK or ToonTop: [[mangak-template]]
- Starting a new source, or a site with an odd reader or gate: [patterns.md](../.claude/skills/aidoku-source/references/patterns.md)
- What Aidoku offers a source: [capabilities.md](../.claude/skills/aidoku-source/references/capabilities.md)
- Adding or changing a source check: [[source-checks]]
- Working on Flame Comics: [[flamecomics]]
- Working on Novel Archive: [[novelarchive]]
- Working on KingOfShojo or RokariComics: [[mangathemesia-consumers]]
- Working on Genz Toon or another Keyoapp site: [[keyoapp-template]]
- Working on MangaBall: [[mangaball]] (archived)
- Working on VyManga: [[vymanga]]
- Working on VineTheme, Drake, Elf, Valir, Diva or Kayn: [[vinetheme-template]] (archived)
- Working on yaoi.me: [[yaoime]]
- Working on Toonz, Toonx, LewdManhwa or WebtoonClub (the toonz template): [[toonz]] (template on main; consumers archived)
- Working on Swarm: [[swarm]]
- Working on Ken Scans or Renascans (the obsidian template): [[obsidian]]
- Working on WebNex: [[webnex]] (archived)
- Working on OniSaga: [[onisaga]] (archived)
- Working on Rinko Comics: [[rinkocomics]] (archived)
- Working on Temple Scan: [[templescan]] (archived)
- Working on MangaPill: [[mangapill]]
- Working on MangaKatana: [[mangakatana]]
- Working on MangaTown from upstream: [[mangatown]]
- Working on MangaHere: [[mangahere]]; MangaHome: [[mangahome]]
- Working on ReiManga: [[reimanga]]; MVLEMPYR: [[mvlempyr]]; LNori: [[lnori]];
  Cyrisia: [[cyrisia]]; Bunkobon: [[bunkobon]]; We Tried TLs: [[wetriedtls]];
  HeanCMS sites (We Tried TLs, Lua Comic, Omega Scans): [[heancms]];
  Royal Road: [[royalroad]]; Divine Dao Library: [[divinedaolibrary]]; Exiled Rebels: [[exiledrebels]];
  ReadNovel: [[readnovel]]; KnoxT, Lazy Girl Translations, Noodle Brain Squad or Panda Translations: [[lightnovel]];
  Danmei Novel, Foxaholic or Sleepy Translations: [[madara-novels]]
- Working on MangaBerri, MangaCherri or MangaMikan: [[mangafruit]]
- Working on MangaHub from upstream: [[mangahub]]
- Working on Mangago: [[mangago]]
- Working on the dante template, or Myth Toons and Ophelia Scans from upstream: [[dante]]
- Working on Philia Scans, Paradise Scans or Spring Toons from upstream: [[philiascans]], [[paradisescans]], [[springtoons]]

---

## concepts

_(none yet)_

## architecture

_(none yet)_

## subsystems

- [[mangak-template]] -- the template MangaK and ToonTop share: search, home, ratings
- [[flamecomics]] -- Flame's embedded page data, path keys, the novel lock rule
- [[novelarchive]] -- Novel Archive's API, adult exclusions, dynamic genres, home feeds
- [[mangathemesia-consumers]] -- KingOfShojo and Rokari on upstream's template unchanged
- [[keyoapp-template]] -- the Keyoapp template: whole-catalogue search, generic home, which sites fit
- [[mangaball]] -- MangaBall's API, content modes, language codes, home feeds, what is unverified (archived)
- [[vymanga]] -- VyManga's pages, probed search parameters, expiring chapter links and name keys
- [[mkissa]] -- MKissa's GraphQL feeds, viewer and tag mapping, and the web view reader (archived)

- [[vinetheme-template]] -- current Vine sites, Flight reader data, home rows and novel routing (archived)
- [[yaoime]] -- yaoi.me's settings cookie, browse parameters, chapter variants and the signed reader
- [[toonz]] -- the toonz template: its content cookie, streamed pages, home rows per site and the challenged Toonz pages (template on main; consumers archived)
- [[dante]] -- the dante template: one catalogue filtered locally, home feeds joined by id, page keys and the test runner's 403
- [[obsidian]] -- the obsidian template: Ken Scans' and Renascans' API, home rows, flight picks and renewed page links
- [[swarm]] -- Swarm's API, local exclusions, encrypted page request, languages and uploads
- [[onisaga]] -- OniSaga's JSON RPC API, home shelves, Zod limits, age cookie and signed reader manifests (archived)
- [[rinkocomics]] -- Rinko Comics' paid-chapter permalinks, load-more AJAX, runner-safe fact reading and genre slugs (archived)
- [[templescan]] -- Temple Scan's relaunched site: page data, chapter and reader endpoints, novels, home rows (archived)
- [[mangahub]] -- MangaHub's GraphQL queries, reader key, hidden genres and what is unverified
- [[paradisescans]] -- Paradise Scans' JSON API, its unrated series and locked new chapters
- [[philiascans]] -- Philia Scans' flight data, encrypted pages, web view key and banner pages
- [[springtoons]] -- Spring Toons' page data, filters and chapter numbering
- [[madara-template]] -- the Madara template: home rows in page order, the sort parameter, GET paging over load-more, locked and text chapters, and the Zin/Zaza clones
- [[webnex]] -- WebNex's streamed shelves, browse parameters that alias, chapter and year presets, section visibility and the plain-request reader (archived)
- [[xcomic]] -- XCOMIC's GraphQL API, editions, feeds and filters (upstream only)
- [[toonkotsu]] -- Toonkotsu's reworked site: browse API, server-component details, SVG page stitching
- [[kagane]] -- Kagane's mirrors, chapter index, ratings and search body (upstream only)
- [[atsumaru]] -- Atsumaru's Typesense search, feeds, ratings, deduplication and novel keys (upstream only)
- [[mangapill]] -- MangaPill's legacy v3 continuity, unpaged listings, combined search, viewer mapping and Group N chapter labels
- [[mangago]] -- Mangago's phone and desktop layouts, home rows and the sort it ignores (upstream only)
- [[mangakatana]] -- MangaKatana's legacy v4 key migration, throttle recovery, single-select status, tag normalization and inline reader scripts
- [[mangatown]] -- MangaTown's home rows and their lists, search against directory, and the page-by-page reader
- [[mangahere]] -- MangaHere's three hosts, age cookie, image referer, packed readers and withheld chapters
- [[mangahome]] -- MangaHome's two readers, which filters the site ignores, and its home rows
- [[mangafruit]] -- the template behind MangaBerri, MangaCherri and MangaMikan, and what differs per site
- [[reimanga]] -- ReiManga's signed reader, packed image files and feeds without chapter ids
- [[mvlempyr]] -- MVLEMPYR's whole-catalogue search, chapter tag ids and derived slugs
- [[lnori]] -- LNori's one-page library, volume naming and illustrated volumes as Markdown
- [[cyrisia]] -- Cyrisia's whole-library search, comic referers and text read out of EPUB files
- [[bunkobon]] -- Bunkobon's categories, download limit and volumes cut into parts unread
- [[heancms]] -- the heancms template: home rows from the page's own data, hiding adult series, tag lists and Lua Comic's encrypted novels
- [[wetriedtls]] -- We Tried TLs' shuffled comic pages, paid chapters and slugs the chapter list refuses
- [[royalroad]] -- Royal Road's lists, chapter script, hidden sentence and why no live test can run
- [[lightnovel]] -- the lightnovel template: home rows, the extra list request and links that don't say what they open
- [[madara-novels]] -- Danmei Novel, Foxaholic and Sleepy Translations, and which of them couldn't be tested live
- [[divinedaolibrary]] -- Divine Dao Library's home rows, its two lists and dates without a year
- [[exiledrebels]] -- Exiled Rebels' open WordPress API, covers on chapters and genres from the menu
- [[readnovel]] -- ReadNovel's embedded page data, filters and chapter pages

## decisions

- [[skill-layout]]: why the root file is a short hub and the work is split into the
  aidoku-source, aidoku-submit and aidoku-archive skills

## reference

_(none yet)_

## operations

- [[source-checks]] -- what `scripts/check-sources.py` checks, where it runs, fail vs note
- [[obsidian-kkantan-rows]] -- the obsidian template checked against each of the 183 kkantan rows in standards, with a verdict per row
- [[readme-and-site]] -- the README art, the install page, and why images load from the repo
- [[archives]] -- sources kept off main: the archive procedure and every archived source's last copy

## history

_(none yet)_

---

## Using this wiki

```
/docs-sync     right after a deploy or release -- reads only what changed since verified_at
/docs-lint     integrity check (orphans, broken links, broken sources, stale, unverified)
/docs-query    ask the docs. If it is not there, the answer says so
/docs-status   commits not yet reflected, stale pages, recent work
```

Codex can invoke the same workflows as `$docs-sync`, `$docs-lint`, `$docs-query` and
`$docs-status`. The shared linter is `python3 scripts/docs-lint.py --root .`.

Every page carries `verified_at`, the commit it was checked against. Change code, run
`/docs-sync`.

- [[iken-template]]: shared API, home layouts, reader keys and verification.

- [[webnex-audit]] -- full attachment/source coverage and submission verification boundaries.
