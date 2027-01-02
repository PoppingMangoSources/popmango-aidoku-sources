---
title: Lightnovel template (en.knoxt, en.lazygirltranslations, en.noodlebrainsquad, en.pandatranslations)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: templates/lightnovel
  - code: sources/en.knoxt
  - code: sources/en.lazygirltranslations
  - code: sources/en.noodlebrainsquad
  - code: sources/en.pandatranslations
  - ext: https://knoxt.space
  - ext: https://lazygirltranslations.com
  - ext: https://noodlebrainsquad.org
  - ext: https://panda-translations.com
verified_at: 95730eb
---

The LightNovel WordPress theme, a relative of MangaThemesia that keeps its text in `div.epcontent`. A source gives its
address, the path before a novel's slug and whether its home page names the novels of new chapters.

## Home

One request, in the site's order: Editor's Choice, Trending This Week, Popular Today, Latest Release, the site's own
rows and Popular Series. Each site shows only some of them.

> ⚠️ Lazy Girl Translations and KnoxT link new chapters without naming their novels. `latest_from_list` reads that row
> from the list behind its "View All", which is their one extra request.

## Lists and links

A search and the novel list are different pages, and a search takes the filters as well. Genres are static lists.

> ⚠️ KnoxT keeps novels and chapters at the root, so a link to either looks the same. The page is opened, and one with a
> chapter list is a novel.

Each site lists chapters in its own order; the first one carries `tseplsfrst`, which says which way round the list is.

## Tests

> ⚠️ KnoxT's firewall refuses about half of all requests from the sandbox with 403, whatever the client. Its live tests
> ran on saved pages before the first release and aren't in the repository, where they would fail at random. Whether
> phones see the 403 too is not known yet.
