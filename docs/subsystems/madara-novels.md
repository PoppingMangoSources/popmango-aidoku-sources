---
title: Madara novel sites (en.danmeinovel, en.foxaholic, en.sleepytranslations)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.danmeinovel
  - code: sources/en.foxaholic
  - code: sources/en.sleepytranslations
  - ext: https://danmeinovel.com
  - ext: https://www.foxaholic.com
  - ext: https://sleepytranslations.com
verified_at: 95730eb
---

Three novel sites on the `madara` template.

- **Danmei Novel** writes its headings in capitals and its chapters as "Vol.3 Chapter 9 Part 1" or "Chap 73 END".
  `names.rs` tidies both.
- **Foxaholic** has its own home page, so `home.rs` reads it. Nearly all of its newest chapters are paid, so the rows
  show novels alone. The site files its translators as artists, which are left out.
- **Sleepy Translations** needs only its address and paths.

## Tests

> ⚠️ Cloudflare refuses the sandbox on Foxaholic. Its home page is tested on an excerpt, and nothing else has been
> checked outside the app.

> ⚠️ Sleepy Translations' host answers the test runner with 429 after its first request, and `curl` with 200, whatever
> the user agent. Its live tests ran on saved pages before the first release and aren't in the repository.
