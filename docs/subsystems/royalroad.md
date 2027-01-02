---
title: Royal Road (en.royalroad)
type: subsystem
created: 2027-01-02
updated: 2027-01-02
sources:
  - code: sources/en.royalroad/src/lib.rs
  - code: sources/en.royalroad/src/home.rs
  - code: sources/en.royalroad/src/models.rs
  - code: sources/en.royalroad/src/helpers.rs
  - code: sources/en.royalroad/src/settings.rs
  - code: sources/en.royalroad/src/markdown.rs
  - code: sources/en.royalroad/src/test.rs
  - ext: https://www.royalroad.com
verified_at: 8bae433
---

A web novel site of plain server-rendered pages. There is no public API, and nothing needs an account.

## Access

> ⚠️ Cloudflare answers the sandbox, CI and the test runner with 403, so no live test can run. The tests read
> short excerpts of the site's markup, and before the first release the code was also run on saved copies of five
> lists, a search, three stories and a chapter. Changes to the markup show up in the app first.

The site also uses Anubis on some requests. Its check comes as an ordinary 200 page that the app doesn't
recognise, so `checked_html` names it in an error.

## Keys

Stories and chapters are keyed by number. `/fiction/21220` and `/fiction/21220/chapter/301778` open without the
names that usually follow, and those names change with the title.

## Lists

Home is five of the site's lists, sent together: weekly-popular, rising-stars, complete, latest-updates and
active-popular. The list pages are used instead of the home page because their cards carry the description,
tags and status that the big scroller shows. Rising Stars is one page of 50.

A card's story type and status share one label style, so `status` looks for the words. Lists don't show content
warnings, which is why there is no setting to hide adult stories: the Content Warnings filter excludes them in
a search.

Genres, tags and content warnings are three lists on the search form that fill the same two parameters,
`tagsAdd` and `tagsRemove`.

## Chapters

The story page's table shows one page at a time, but its script holds every chapter as `window.chapters`.
`isUnlocked` is false for chapters that are early access. No story with one was found, so locked chapters are
checked only against a made-up entry.

Most numbered titles look like "Chapter 12 - Name" or "12. Name". Titles such as "v5c15: Name" or "Chapter Two"
keep their whole text and get no number.

## Text

> ⚠️ A sentence saying the chapter was stolen is mixed into the text. Its class is random and is named only in a
> `<style>` block with `speak: never`. `hidden_class` reads it from there. The test runner can't remove
> elements, so only the class is tested.

Status screens are tables. One with several columns stays a table, and a box around some lines becomes a quote,
because a Markdown cell holds one line. Author's notes are quotes before or after the text.

Not checked in the app yet: loading through Cloudflare, chapter dates, the removed sentence and tables.
