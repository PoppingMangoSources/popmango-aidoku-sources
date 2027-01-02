---
title: Exiled Rebels (en.exiledrebels)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.exiledrebels
  - ext: https://exiledrebelsscanlations.com
verified_at: 95730eb
---

A WordPress site with its REST API open. A novel is a page under page 7878, and its details, summary and every chapter
link are in that page's text. A chapter is a post, filed under its novel and under the novel's "-chapters".

## Home

Three requests together: the five newest novels, the latest 20 posts and the home page, whose themed picks become
one row called Recommended.

> ⚠️ A few new novels have their cover only on their chapters. Home takes it from the posts it already has, and
> details ask for one chapter's post. Those novels have no cover in a search.

## Details

Each line is a label and its value ("Genre: BL, omegaverse"), up to the line that starts the summary. The status line
is about the original, so only "Translation status" sets the status.

Genre isn't in the API. The filter reads the site's menu for that genre and asks for its novels by slug.

> ⚠️ About ten old novels are filed under a category that isn't their page's slug, so a link to one of their chapters
> doesn't open.

## Tests

> ⚠️ The host answers the test runner with 429 after its first request, and `curl` with 200, whatever the user agent.
> The live tests ran on saved pages before the first release and aren't in the repository.
