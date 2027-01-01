---
title: Temple Scan (en.templescan)
type: subsystem
created: 2026-11-28
updated: 2027-01-01
sources:
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/8d573caef0c94013b29631c57eca363650b95f56/sources/en.templescan/src/helpers.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/8d573caef0c94013b29631c57eca363650b95f56/sources/en.templescan/src/lib.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/8d573caef0c94013b29631c57eca363650b95f56/sources/en.templescan/src/test.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/8d573caef0c94013b29631c57eca363650b95f56/sources/en.templescan/src/settings.rs
  - ext: https://github.com/PoppingMangoSources/popmango-aidoku-sources/blob/8d573caef0c94013b29631c57eca363650b95f56/sources/en.templescan/res/settings.json
  - ext: https://github.com/Aidoku-Community/sources/pull/936
  - ext: https://templetoons.com/comics
verified_at: 8d573cae
---

## The relaunched site (26 December 2026)

Temple Scan moved to `templecomic.com` with new pages. `fix/en.templescan` rewrites the source for it;
series and chapter keys are unchanged.

- Pages still need the four browser headers described below.
- `/comics` carries the whole catalogue (321 series) in its Flight data under `_d`, and a series
  page carries its details under `_s`.
- Chapters: `GET /api/comic/<slug>/chapters?take=200[&cursor=]`. One with `price` above 0 is locked,
  and its reader page has no token.
- Reader: the page's `"token"` goes to `/api/chapter-images?t=`, which answers `{images: []}`. The
  old key mapping and token scrambling are gone.
- Novels: `/novels` takes `status`, `sort` (`created`, `trending`, `title`), `order`, `tags` and
  `page`. A page has 23 because an ad takes the 24th place. `/comic/<slug>` redirects a novel to
  `/novel/<slug>`, and the text is in `article.novel-prose`.
- Home, in the owner's order: Featured, Trending Series (ranked, weekly), One Shot, Latest Updates,
  New Series, Staff Picks.

> ⚠️ `media.templecomic.com` answers 403 to the old site's `Referer` and 200 to the new one or none,
> so the version before the rewrite loses its images as well as its pages.

## The old site

Everything below describes templetoons.com before the relaunch.

Temple Scan (templetoons.com) is a Next.js app: the catalogue, details and reader data come
from the page's RSC Flight payload, with obfuscated keys (`rsc.rs`) and scrambled reader
tokens (`tokens.rs`). This sandbox can reach the site, so `live_pages_pass_the_site_check` in
`src/test.rs` runs here.

> ⚠️ Every page request without the headers a browser sends when it opens a page gets a 307
> to `/challenge?redirect=…`, the site's own Turnstile page, served with a 200. Probed on
> 2026-11-28: `Accept`, `Sec-Fetch-Dest: document`, `Sec-Fetch-Mode: navigate` and
> `Sec-Fetch-Site: none` are each required, while `Accept-Language`,
> `Upgrade-Insecure-Requests` and the user agent made no difference. `build_request`
> (`sources/en.templescan/src/helpers.rs:202`) sends the four. The live test fails with the
> verification error once `Accept` is removed.

- **No Verify setting.** Up to v13 a web login item opened the check page and sent the cookies
  it collected. It never helped: the redirect comes from the missing headers, so the app kept
  showing the verification error after a pass. v14 removed it.
> ⚠️ Every catalogue and chapter date is `yyyy-MM-ddTHH:mm:ss.SSSZ` (1217 of 1217 on
> 2026-11-28), parsed with one format in UTC. The test runner drops the format's quoted `'T'`,
> so the dates are `None` there and the date sorts are checked in the app, not asserted.

> ⚠️ Descriptions are HTML whose apostrophes arrive as `&#x27;`. `strip_html` parses the
> fragment and takes its text, as merged SoraRaw does. The old hand loop decoded `&#39;` but not
> `&#x27;`, and cut every description at its first `#`, so "Don't" ended the text. No live
> description carried a hashtag (16 of 16 on 2026-11-28), so nothing is cut now.

> ⚠️ Only a query starting with `BASE_URL` is treated as a pasted link. It answers with a card
> of key, title and cover, and a link whose page fails is searched as text.

- **The check page is detected by its script** (`/app/challenge/page-<hash>.js`), not by its
  title: a series title containing "Verify" or "Challenge" would otherwise fail its details.
- **Images take only a Referer.** Covers and pages on `media.templetoons.com` load with it.
  Adding browser image headers (`Sec-Fetch-Dest: image`, `Sec-Fetch-Site: same-site`) got a
  403 in the same probe, so the image request provider leaves them out.
- **Script chunks** (`/_next/static/chunks/*.js`, read for the reader seed) answer without the
  headers, and `build_request` sends them anyway.

The source's own web view keeps its cookies apart from plain requests
([aidoku-host.md](../../.claude/skills/aidoku-source/references/aidoku-host.md)), so passing
the check page in one would not unlock the other. If the check ever comes back with the
headers sent, that is where a fix has to start.

## Merge and archive (1 December 2026)

The relaunched site's fix merged as #1029 (`ebef310`). kkantan approved it with one suggestion that is
not in the merged code: `novels()` should return an error when the page has no series list, as
`catalogue()` does. It also filters locked chapters after converting them. Include both in the next
update.

Merged upstream in #936 (`c728808c`) after dropping the early `if chapter.locked { bail!(..) }`
guard in `get_page_list` (`[[source-checks]]` fails it). Preserved with `src/test.rs` at `8d573cae`
on `merged-sources`; see `[[archives]]`.
