# Merged source snapshots

This branch preserves merged sources and their fork tests. It does not publish source packages.
For new maintenance, start from the current canonical upstream source and restore only the
needed tests from this branch.

The six MangaThemesia sources below and their complete shared template were copied from
main at `ce4c29829e74a69ca10d9061551ef968a0fe6c1f` on 2026-11-11:

- `en.violetscans`
- `en.thunderscans`
- `en.madarascans`
- `en.evascans`
- `en.ragescans`
- `en.lagoonscans`

The template includes the child-theme home/deep-link parsers, novel formatting, viewer
override and deterministic regressions. `scripts/test-http.py templates/mangathemesia` runs
the loopback regressions with `aidoku-test-runner` installed. Existing archived sources remain.
The earlier KingOfShojo/Rokari metadata minimums are raised to 0.8.3 because the shared
reader now imports `child_nodes`; archive versions are unchanged.

## Keyoapp

PR 888 merged into canonical upstream at `289b5613bb47f62c6eb91de3d8b2282643586533`.
The complete fork snapshot is main `81e42e5312cda0aed39d174c3dcf3b2797f858c0`, including
both template generations, all source/template tests and `scripts/test-http.py`.

- `en.asmotoon`
- `en.erisscans`
- `en.genztoons`
- `en.grimscans`
- `en.kaizenscan`
- `en.kewnscans`
- `en.lunatoons`
- `en.mistscans`
- `en.sirenscans`
- `en.timelesstoons`

Run the template contracts with `cargo test review_` from `templates/keyoapp` and its
loopback regressions with `python3 scripts/test-http.py templates/keyoapp` from this root.
Source versions are preserved. Later changes start from current canonical upstream.

## Iken, MangaThemesia and EternalMangas

PR 900 (Iken template, Hive, Nyx, Vortex, Magus, Hijala, Sana) and PR 897 (Scythe Scans) merged
into canonical upstream. EternalMangas' own rewrite, PR 905, was approved and still open when it
was archived at the owner's request. The complete fork snapshot is main `56d5306e971cb47db1cc0ea9d3a08767d637fa64`,
including both templates, every source and template test and `scripts/test-http.py`.

- `en.hivescans`
- `en.nyxscans`
- `en.vortexscans`
- `en.magusmanga`
- `en.hijalascans`
- `en.sanascans`
- `es.eternalmangas`
- `en.scythescans`

`templates/iken` and `templates/mangathemesia` replace the earlier copies here; Scythe Scans
was the last MangaThemesia consumer on main. Run the loopback regressions with
`python3 scripts/test-http.py templates/iken` (or `templates/mangathemesia`, `templates/keyoapp`).

## MangaTaro template, MangaTaro, Rolia Scan and MKissa

PR 911 (mangataro template with MangaTaro and Rolia Scan) and PR 910 (MKissa) merged into
canonical upstream on 2026-11-19. The complete fork snapshot is main `e4213542887d6a3744f188d8b72917a07b21608a`, including the
template and its fixtures, every source test and MKissa's README icon. It also carries the fixes
for the last comment on each PR (unstable tag sorts, and the image quality parameter joined with
`&` when a url has a query), which went up again as updates on `feat/mangataro-template` and
`feat/en.mkissa`.

- `en.mangataro`
- `en.roliascan`
- `en.mkissa`

## VyManga and yaoi.me

PR 913 (VyManga) and PR 916 (yaoi.me) merged into canonical upstream on 2026-11-21. The complete
fork snapshot is main `046a7f2a6f93f99ba3566a09a42b1ec28dd57487`, including every source test and both README icons.

- `en.vymanga`
- `multi.yaoime`

## Webnex

PR 926 (Webnex) merged into canonical upstream at `9171c4a` on 2026-11-23. The complete fork
snapshot is main `2e52acec2d185e608a3f3f390f5566d91fd7e715`, including every fork test.

- `en.webnex`

## OniSaga, Rinko Comics and Temple Scan

PR 934 (OniSaga, `826cc1da`), PR 935 (Rinko Comics, `ca7eb8c2`) and PR 936 (Temple Scan, `c728808c`) merged into canonical upstream on 2026-12-01. The complete fork snapshot is main `8d573caef0c94013b29631c57eca363650b95f56`, including every source test and the Rinko Comics and Temple Scan README icons.

- `multi.onisaga`
- `en.rinkocomics`
- `en.templescan`

## Madara batch, Ken Scans and Rena Scans

PR 940 (the Madara template update with thirteen sources, `7163bf7`) and PR 948 (the Obsidian template with Ken Scans and Rena Scans, `a34a2de`) merged into canonical upstream on 2026-12-07. The complete fork snapshot is main `bbc09e058d9683095783d0cdc5dc4290af390d78`, including every source and template test and the Bun Manga README icon. The Madara and Obsidian templates stay on main as well.

- `en.bunmanga`
- `en.cocomic`
- `en.gourmetscans`
- `en.ksgroupscans`
- `en.mangafree`
- `en.mangamaniacs`
- `en.mangaowlio`
- `en.mangasushi`
- `en.manhuanext`
- `en.s2read`
- `en.tritiniascans`
- `en.zazamanga`
- `en.zinmanga`
- `en.kenscans`
- `en.renascans`

## Keyoapp batch and MangaKatana

PR 950 (the Keyoapp template update with six sources, `f099422`) and PR 956 (MangaKatana, `a2fb75a`) merged into canonical upstream on 2026-12-08. The complete fork snapshot is main `7b146223bce1457b83f32eb4ab895a20b36bea74`, including every source and template test. The Keyoapp template stays on main as well; the copy here is main's at that snapshot.

- `en.artlapsa`
- `en.genztoons`
- `en.kitsunedawn`
- `en.ritharscans`
- `en.timelesstoons`
- `en.writerscans`
- `en.mangakatana`

## Aster Scans

PR 1000 (Aster Scans, `8df7757`) merged into canonical upstream on 2026-12-24. The complete fork snapshot is main `df174a8343e2d222bb91e1ea09815b199f67dca4`, including the source's tests. The MangaThemesia template stays on main for Arena Scans; the copy here is main's at that snapshot.

- `en.asterscans`

## Arena Scans, BaeToon, LGBToon and Webnex

PR 999 (Arena Scans, `4ad48da`), PR 1010 (BaeToon, `9eb2ac8`) and PR 1011 (LGBToon, `e581bc7`) merged into canonical upstream on 2026-12-27, and PR 1020 (the Webnex reader fix, `a2f9352`) on 2026-12-28. The complete fork snapshot is main `1acf5a7bb721a406670cd752730320b1befbc251`, including every source's tests. The MangaThemesia template stays on main for future consumers; the copy here matches it. Webnex replaces the copy archived after PR 926.

- `en.arenascans`
- `en.baetoon`
- `en.lgbtoon`
- `en.webnex`

## Orion Scans and Paradise Scans

PR 998 (Orion Scans, with the Iken template update, `5692461`) merged into canonical upstream on 2026-12-27 and PR 1031 (Paradise Scans, `5642a71`) on 2027-01-01. The complete fork snapshot is main `f9c056d3c0f9e24783ead76bd545406b30243d53`, including both sources' tests. The Iken template stays on main for Aroe Scans; the copy here matches it. The template's own earlier tests are at main `56d5306e971cb47db1cc0ea9d3a08767d637fa64`, in `templates/iken/src/test.rs`.

- `en.orionscans`
- `en.paradisescans`

## Spring Toons and MangaHub

PR 1032 (Spring Toons, `0afb085`) and PR 1028 (MangaHub, `0d3c709`) merged into canonical upstream on 2027-01-01. The complete fork snapshot is main `34b65d92dc30278276fc2cadb0ffb3b1feb46713`, including both sources' tests.

- `en.springtoons`
- `en.mangahub`

## Myth Toons, Ophelia Scans, Philia Scans and MangaTown

PR 1035 (the Dante template with Myth Toons and Ophelia Scans, `5cd998e`), PR 1033 (Philia Scans, `776afbe`) and PR 1044 (MangaTown, `f1efc4a`) merged into canonical upstream on 2027-01-01. The complete fork snapshot is main `aff923a94eacccf72d673cb49b61da096d488778`, including every source's tests and the template's. Main keeps upstream's copy of the Dante template for future consumers. This MangaTown copy is newer than upstream's: it has one Released choice beside a Year of Release box, where upstream has two year boxes.

- `en.mythtoons`
- `en.opheliascans`
- `en.philiascans`
- `en.mangatown`
