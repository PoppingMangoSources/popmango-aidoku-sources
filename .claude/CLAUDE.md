# popmango-aidoku-sources
What type of app are you building: a fork of Aidoku-Community/sources: Aidoku manga and novel source plugins, published from `main` and submitted upstream one source per PR.
Language and tech stack: Rust (pinned 1.99.0) compiled to wasm32 with the aidoku-rs crate; Python and shell tooling in `scripts/`; the install site in `public/`.
Who are the target users: Aidoku users on iOS and iPadOS who add this repository's source list; upstream reviewers (kkantan) for submissions.
Data storage: none of its own; sources read sites over HTTP, and settings live in the app's defaults.
Any constraints: the root `AGENTS.md` / `CLAUDE.md` is the source of truth (hard rules in section 0); this file only adds the two sections below.

# AI strategy
Use Haiku for simple tasks; Sonnet for main dev; Opus for complex arch or if Sonnet fails 2x.
Keep context low: Grep before Read, targeted reads only.

# Rules
Concise responses. No overengineering. No unrequested extras.
