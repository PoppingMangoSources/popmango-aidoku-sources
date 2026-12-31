# PR titles and bodies

How the owner writes upstream PRs, read from all 81 they had opened by 2026-12-31. The newest win
where they differ. Pick the shape that fits, fill it from the final diff and leave out any section
with nothing in it. The owner opens the PR, so hand over the title and body as a draft.

A `pull_request_template.md` here would not help: GitHub reads it from the repository a PR is
opened into, which is upstream's.

## Every body

- **Normal sentences with capitals.** The lowercase style is for review replies only; the owner
  rewrote a yaoi.me body drafted that way (#1041).
- Open with what the PR does, or what changed on the site and what readers saw break ("home and
  search were empty"). No greeting, no sign-off.
- `Closes #123` goes on its own first line when an issue asked for it.
- Bold a source's name and put its domain in code: **Philia Scans** (`philiascans.org`).
- Put setting names in Title Case, and paths, keys, headers and fields in `code`.
- Say when saved series keep working, or that `breakingChangeVersion` is set and libraries migrate.
- Say what needs a newer app version, and why.
- A quirk says what the site does, then what the source does about it. Leave out anything a reviewer
  would assume of every source.
- No test results, checklists, "verified" lines or commit lists, no mention of AI and no dashes as
  punctuation. A device check still open goes to the owner in chat, not in the body.
- Length follows the change: one sentence is a complete body for a new url.

## Titles

The title becomes the squashed commit message.

| Change | Title |
|---|---|
| New source | `feat: add en.philiascans` |
| New template | `feat: add dante template` |
| Template update that brings sources | `feat(madara): update template and add new sources` |
| New url | `fix(en.lagoonscans): update url` |
| Rebrand | `fix(en.mangafree): follow rebrand to eggplants` |
| Site redesign | `fix(en.templescan): update for site redesign` |
| Something broke | `fix(en.webnex): restore chapter pages` |
| Removal | `chore: remove en.hijalascans` |

## Small fix

One to three sentences: what changed on the site, then what the source does now (#1024, #1037, #1003).

```markdown
Updates <Name> to `<new domain>`. The old domain <what it does now>, so <what readers saw>.
```

## Fix with several changes

An opening sentence, then plain bullets that each start with a verb (#1020, #1007, #1021). End with
what is unchanged when a reviewer would wonder.

```markdown
Updates <Name> for <what the site changed>, which broke <what>.

- <Verb> <change>, <why, when it isn't obvious>.
- <Verb> <change>.
- <Search and details> are unchanged.
```

When a change adds things to the search panel, use short bold labels under one heading (#1041):

```markdown
# UPDATES

**Sorts**: <What works differently now, and what was added.>

**Filters**: <What was added.>
```

## Site redesign

A paragraph on what moved and whether saved series survive, then a heading for each area that
changed (#1029, #996, #967).

```markdown
<Name> <relaunched at `domain` / moved every page to a new design>, so <what came back empty>. Series and chapter keys are the same, so saved series keep working.

# Browsing and Details

- Read <what> from <where>
- <Add / Drop> <what>

# Filters

- <Add / Follow / Regenerate> <what>

# Settings

- <Setting Name>, <what it does and its default>

# Home

- Rows in the site's order: <Row>, <Row> and <Row>
```

## New source

One sentence listing only what it supports, then numbered quirks with bold labels (#1033, #1032, #1031).
Three to five is usual.

```markdown
Adds **<Name>** (`<domain>`) as an English source with search, filters, details, chapters, a home page, listings and deep links. <It reads the site's own JSON API.>

**SOURCE QUIRKS**

1. **<Reader>**: <what the site does>. <What the source does about it, and what readers notice.>
2. **Locked Chapters**: hidden by default with a setting to show them.
3. **Content Rating**: <where each title's rating comes from, and why the source is rated 18+ if it is>.
```

A source on a template that needed no change is shorter (#1000):

```markdown
Adds **<Name>** (`<domain>`) on the <Template> template, with no template changes.

- Browse, search, sorts, and the site's status, type and genre filters
- Genre list captured from the site's own search form
- Details, chapters, pages, home and series deep links from the template
```

## New template

Name the sites that use it, then the quirks they share (#1035, #989, #948).

```markdown
Adds a **<Template>** template for <two> sites that run the same <engine>, with **<Name>** (`<domain>`) and **<Name>** (`<domain>`) as English sources. Both have search, filters, details, chapters, a home page, listings and deep links.

**SOURCE QUIRKS**

1. **<Search>**: <what the engine does, and what the template does about it>.
```

## Template update

List every source it touches and what happens to each, then the shared changes apart from each
site's quirks (#998, #950, #978). Say which consumers keep their version.

```markdown
Updates the **<Template>** template for <why>, and adds <two> new sources.

**Sources**

- <Name> (`<id>`): new, rated 18+
- <Name> (`<id>`): <chapters load again>

# Template Changes

- <What sources can now do, or what the template now handles>
- Existing consumers are unchanged and keep their versions

# Source Quirks

1. **<Name>**: <what its site does, and what the source does about it>
```
