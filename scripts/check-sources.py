#!/usr/bin/env python3
"""Checks sources against the rules in AGENTS.md / CLAUDE.md that need no network.

Usage:
    scripts/check-sources.py                  every source
    scripts/check-sources.py en.foo multi.bar  just those
    scripts/check-sources.py --base origin/main
        the sources changed since that ref, plus the version-bump rule

Exits non-zero when any rule fails. Each failure names the file and the rule.
"""

import argparse
import hashlib
import json
import re
import runpy
import struct
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = ROOT / "sources"

failures: list[str] = []
# Judgement calls merged sources disagree on: printed, never failing. Change each or say why not.
notes: list[str] = []


def fail(path: Path, message: str) -> None:
    failures.append(f"{path.relative_to(ROOT)}: {message}")


def note(path: Path, message: str) -> None:
    notes.append(f"{path.relative_to(ROOT)}: {message}")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, check=True, capture_output=True, text=True
    ).stdout


def changed_sources(base: str) -> list[str]:
    names = git("diff", "--name-only", f"{base}...HEAD", "--", "sources", "templates").split()
    sources = {Path(name).parts[1] for name in names if name.startswith("sources/") and len(Path(name).parts) > 2}
    templates = {Path(name).parts[1] for name in names if name.startswith("templates/") and len(Path(name).parts) > 2}
    sources.update(manifest.parent.name for manifest in (ROOT / "sources").glob("*/Cargo.toml")
                   if template_dependencies(manifest.parent) & templates)
    return sorted(sources)


def template_dependencies(source: Path) -> set[str]:
    manifest = tomllib.loads((source / "Cargo.toml").read_text())
    return {Path(value["path"]).name for value in manifest.get("dependencies", {}).values()
            if isinstance(value, dict) and "path" in value and "templates" in Path(value["path"]).parts}


def reviewed_templates(names: list[str], base: str) -> list[str]:
    """Templates held to the source rules: changed since leaving the base, uncommitted work included,
    or ours alone and used by a named source. Upstream's untouched ones keep their backlog out."""
    changed = (git("diff", "--name-only", "--merge-base", base, "--", "templates")
               + git("ls-files", "--others", "--exclude-standard", "--", "templates")).splitlines()
    templates = {Path(name).parts[1] for name in changed if len(Path(name).parts) > 2}
    try:
        merged = {Path(name).name for name in git("ls-tree", "--name-only", "upstream/main", "templates/").splitlines()}
    except subprocess.CalledProcessError:
        merged = None
    if merged is not None:
        for name in names:
            if (SOURCES / name / "Cargo.toml").exists():
                templates |= template_dependencies(SOURCES / name) - merged
    return sorted(name for name in templates if (ROOT / "templates" / name / "src").is_dir())


def function_body(text: str, name: str) -> tuple[int, str] | None:
    """The line a function starts on and its braced body; None for a missing or bodiless one."""
    start = re.search(rf"\bfn\s+{name}\s*\([^)]*\)[^{{;]*\{{", text)
    if not start:
        return None
    depth = 0
    for at in range(start.end() - 1, len(text)):
        depth += {"{": 1, "}": -1}.get(text[at], 0)
        if depth == 0:
            return text.count("\n", 0, start.start()) + 1, text[start.end() : at]
    return None


def check_text_file(path: Path) -> None:
    data = path.read_bytes()
    if data and not data.endswith(b"\n"):
        fail(path, "does not end with a newline")


def check_json(path: Path) -> object:
    check_text_file(path)
    text = path.read_text()
    try:
        value = json.loads(text)
    except json.JSONDecodeError as error:
        fail(path, f"is not valid JSON ({error})")
        return None
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"^\t* +", line):
            fail(path, f"line {number} is indented with spaces; JSON is indented with tabs")
            break
    return value


def base_languages(path: Path, base: str | None) -> list:
    """The languages a base revision already listed, so inherited metadata is a note."""
    if not base:
        return []
    try:
        return json.loads(git("show", f"{base}:{path.relative_to(ROOT)}")).get("info", {}).get("languages", [])
    except (subprocess.CalledProcessError, ValueError, AttributeError):
        return []


def check_source_json(path: Path, source_id: str, base: str | None = None) -> dict:
    info = check_json(path)
    if not isinstance(info, dict):
        return {}
    meta = info.get("info", {})
    if "breakingChangeVersion" in meta:
        fail(path, "breakingChangeVersion belongs in the top-level config object, not info")
    if "minAppVersion" not in meta:
        fail(path, 'has no minAppVersion; "0.7.1" unless verify asks for more')
    if meta.get("id") != source_id:
        fail(path, f"info.id is {meta.get('id')!r}, the folder is {source_id!r}")
    if "multi" in meta.get("languages", []):
        (note if "multi" in base_languages(path, base) else fail)(path, 'languages lists "multi"; list each language instead')
    if "url" in meta and meta.get("urls") in ([], [meta["url"]]):
        fail(path, 'urls only repeats url; leave it out unless the site has mirrors (kkantan: "this is not necessary when `url` is provided")')
    if info.get("config", {}).get("languageSelectType") == "multi":
        fail(path, 'languageSelectType "multi" makes the source fail to install; omit it')
    ids = [listing.get("id") for listing in info.get("listings", [])]
    if len(ids) != len(set(ids)):
        fail(path, "listing ids repeat")
    for listing in info.get("listings", []):
        name = listing.get("name", "")
        if source_id.startswith(("en.", "multi.")) and LOWERCASE_WORD.search(name):
            fail(path, f'listing "{name}" is not in title case; capitalize its main words')
        if LONG_LISTING_NAME.search(name):
            note(path, f'listing "{name}" ends like a home heading; the reviewer asked MangaBall\'s listings to match the site\'s own titles ("Latest Updates", "Recently Added"), so check what the site calls it')
    return info


# The reviewer renamed MangaBall's listings to the titles the site itself uses.
LONG_LISTING_NAME = re.compile(r"\bChapter Updates$|\bAdded Titles$", re.I)
COMMERCIAL_CONTROL = re.compile(r"price|pricing|discount|sale|purchase|payment|coin|currency|paid", re.I)
GENRE_FILTER_ID = re.compile(r"(?:^|_)(?:genres?|tags?)$", re.I)
# NovelPing's chapter and year bounds went up as four text boxes; review asked for range filters.
MAIN_FILTER = re.compile(r"^(?:type|status|nsfw|adult)\b|\b(?:content rating|adult content)\b", re.I)
RANGE_BOUNDS = (("min_", "max_"), ("start_", "end_"), ("from_", "to_"), ("_min", "_max"), ("_from", "_to"))
CHAPTER_VISIBILITY = re.compile(r"(?:hide|exclude|skip).*?(?:paid|locked|premium).*?chapter|(?:paid|locked|premium).*?chapter.*?(?:hide|exclude|skip)", re.I)


def check_commercial_control(path: Path, item: dict) -> None:
    # Genre and tag lists name a site's own tags, such as "Salesman", not purchase controls.
    if item.get("isGenre") or item.get("usesTagStyle"):
        return
    text = " ".join(str(item.get(key, "")) for key in ("id", "key", "title"))
    labels = " ".join(str(value) for value in item.get("options", []) if isinstance(value, str))
    if COMMERCIAL_CONTROL.search(text + " " + labels) and not CHAPTER_VISIBILITY.search(text):
        fail(path, "commercial price/discount/purchase controls are omitted; chapter visibility controls remain supported")


# kkantan asked for fewer than 1,728 on #989; the longest merged list has 771.
MAX_OPTIONS = 800


def check_filters_json(path: Path, rating: object = None) -> None:
    filters = check_json(path)
    if not isinstance(filters, list):
        return
    texts = {str(item.get("id")) for item in filters if isinstance(item, dict) and item.get("type") == "text"}
    for low, high in RANGE_BOUNDS:
        for text_id in sorted(texts):
            pair = (high + text_id[len(low):] if text_id.startswith(low) else
                    text_id[:-len(low)] + high if text_id.endswith(low) else None)
            if pair in texts:
                fail(path, f"text filters {text_id!r} and {pair!r} bound one value; use one range filter")
    for item in filters:
        if not isinstance(item, dict):
            continue
        check_commercial_control(path, item)
        name = item.get("id") or item.get("title")
        # A Hentai genre means the source contains NSFW content, whatever most of it is.
        options = [str(option).lower() for option in item.get("options", [])]
        if rating == 0 and item.get("isGenre") and "hentai" in options:
            fail(path, f"{name!r} offers a Hentai genre with contentRating 0; rate the source at least 1")
        if item.get("type") == "sort" and item.get("default") == {"index": 0, "ascending": False}:
            fail(path, f"sort {name!r} sets the default the framework already uses")
        if item.get("type") in ("multi-select", "select") and item.get("isGenre") and item.get("usesTagStyle") is True:
            fail(path, f"{name!r} sets usesTagStyle, which isGenre already implies")
        # Keyoapp's main_genres went up without it and the reviewer asked for it; NovelPing's tags
        # without it showed as a long checkbox list instead of searchable tags.
        if (item.get("type") in ("multi-select", "select") and not item.get("isGenre")
                and GENRE_FILTER_ID.search(str(item.get("id", "")))):
            fail(path, f"genre filter {name!r} doesn't set isGenre, so tapped tags can't search it")
        # Sites that capitalise genres only with CSS hand over lowercase names; ids keep them.
        named = [str(option) for option in item.get("options", []) if re.search("[A-Za-z]", str(option))]
        if item.get("isGenre") and len(named) > 1 and all(option == option.lower() for option in named):
            note(path, f"{name!r} lists every genre in lowercase; title-case the options and keep the site's values in ids, unless the site shows them lowercase")
        # VyManga's captured labels kept the site's line breaks, which the app drew as tall
        # chips floating over the next row of the genre grid.
        if len(item.get("options", [])) > MAX_OPTIONS:
            note(path, f"{name!r} has {len(item['options'])} options, which makes the filter menu stutter; keep those with enough series (#989)")
        spaced = [str(option) for option in item.get("options", []) if str(option) != " ".join(str(option).split())]
        if spaced:
            fail(path, f"{name!r} has options with line breaks or extra spaces ({spaced[0]!r}); collapse the whitespace in the names and keep the site's values in ids")
        # kkantan on MadaraDex: type, status and adult content are typical header filters.
        if (item.get("type") in ("select", "multi-select") and item.get("hideFromHeader")
                and MAIN_FILTER.search(f"{item.get('id', '')} {item.get('title', '')}")):
            note(path, f"{name!r} is a main filter hidden from the header; keep type, status and adult content in it")
        if item.get("type") == "check" and not item.get("hideFromHeader"):
            fail(path, f"check {name!r} shows in the filters header; set hideFromHeader")
        if (item.get("type") == "check" and not item.get("name")
                and len(str(item.get("title", "")).split()) >= 6):
            note(path, f"check {name!r} puts a sentence in title without name; put the section heading in title and the toggle label in name")
        keys = list(item)
        if "isGenre" in keys and "options" in keys and keys.index("isGenre") > keys.index("options"):
            note(path, f"{name!r} sets isGenre after its options; reviewers ask for it before the options and ids")
        # Reviewers ask for an explicit false wherever the code sends no excluded values.
        if item.get("type") == "multi-select" and not item.get("isGenre") and "canExclude" not in item:
            note(path, f"multi-select {name!r} leaves canExclude unstated; set false unless the code sends its excluded values")
        if "options" in item and "ids" in item and item.get("options") == item.get("ids"):
            note(path, f"{name!r} repeats options verbatim in ids; omit ids when the site sends the option names")
    kinds = [item.get("type") for item in filters if isinstance(item, dict)]
    if "sort" in kinds and kinds[0] != "sort":
        note(path, "the sort filter is not first; reviewers ask for it first")
    if path.parent.parent.name == "en.webnex":
        controls = {item.get("id"): item for item in filters if isinstance(item, dict)}
        if controls.get("tags", {}).get("type") == "text":
            fail(path, "WebNex's typed Tags search was removed by the owner; retain selectable genres, formats and themes")
        ids = [item.get("id") for item in filters if isinstance(item, dict)]
        presets = [controls.get(key, {}) for key in ("chapters", "released")]
        if ("minChapters" not in ids or "chapters" not in ids
                or ids.index("chapters") != ids.index("minChapters") + 1
                or any(item.get("default") != "" or item.get("usesTagStyle") is not True
                       or "Any" in item.get("options", []) or "" in item.get("ids", [])
                       for item in presets)):
            fail(path, "WebNex presets follow the numeric input, omit Any and use tag style with an empty default outside their ids")


ADULT_LEVELS = {"erotica", "pornographic", "explicit", "nsfw", "adult", "18+"}
EXPLICIT_ADULT_LEVELS = {"pornographic", "explicit", "nsfw", "adult", "18+"}
ADULT_SWITCH = re.compile(r"^(hide|show)\w*(adult|nsfw|18)", re.I)


LOCKED_SWITCH = re.compile(r"^show\w*locked", re.I)


def check_settings_json(path: Path, rating: object) -> None:
    """A source rated 1 hides adult titles, and one without a login hides locked chapters, by default."""
    stack = [check_json(path)]
    items = []
    while stack:
        item = stack.pop()
        if isinstance(item, list):
            stack.extend(item)
        elif isinstance(item, dict):
            stack.extend(item.get("items", []))
            items.append(item)
    has_login = any(item.get("type") == "login" for item in items)
    for item in items:
        check_commercial_control(path, item)
        # SettingView.swift gives a switch's subtitle two lines, about 70 characters on a phone.
        if len(str(item.get("subtitle", ""))) > 70:
            note(path, f"the app cuts off the subtitle of {item.get('title')!r}; explain it in the group's footer")
        # kkantan on #916: "a little long winded and confusing".
        footer = str(item.get("footer", ""))
        if len(re.findall(r"[.!?](?:\s|$)", footer)) > max(1, len(item.get("items", []))):
            note(path, f"the footer of {item.get('title')!r} has more sentences than settings; keep it to one short sentence for each")
        if item.get("key") == "labelNovels" and item.get("default") is not True:
            fail(path, "Label Novels defaults on")
        if item.get("key") == "labelNovels" and "content" not in item.get("refreshes", []):
            fail(path, 'Label Novels changes titles, so it needs "refreshes": ["content"]')
        if (rating == 1 and item.get("type") == "select" and "rating" in str(item.get("key", "")).lower()
                and str(item.get("default", "")).lower() in ADULT_LEVELS):
            fail(path, f"select {item.get('key')!r} defaults to {item.get('default')!r} with contentRating 1; default to a level that hides adult titles or rate the source 2")
        if (rating == 1 and item.get("type") == "multi-select" and "rating" in str(item.get("key", "")).lower()
                and isinstance(item.get("default"), list)):
            values = {str(v).lower() for v in item.get("values", [])}
            defaults = {str(v).lower() for v in item.get("default", [])}
            if defaults & EXPLICIT_ADULT_LEVELS:
                fail(path, f"multi-select {item.get('key')!r} enables explicit adult ratings by default with contentRating 1; keep them opt-in or rate the source 2")
            elif "safe" in defaults and "suggestive" in values and "suggestive" not in defaults:
                fail(path, f"multi-select {item.get('key')!r} defaults to safe only with contentRating 1; include suggestive alongside safe")
        if item.get("type") != "switch":
            continue
        key = str(item.get("key", ""))
        match = ADULT_SWITCH.match(key)
        if match and path.parent.parent.name in {
            "en.drakescans", "en.elftoon", "en.valirscans", "en.divascans", "en.kaynscans",
        }:
            fail(path, "Vine sites have no adult visibility control; omit the switch and retain contentRating 1")
        if rating == 1 and match and item.get("default") is (match.group(1).lower() == "show"):
            fail(path, f"switch {key!r} shows adult titles by default with contentRating 1; hide them by default or rate the source 2")
        if not has_login and LOCKED_SWITCH.match(key) and item.get("default") is True:
            fail(path, f"switch {key!r} shows locked chapters by default on a source with no login; default it off")


def check_listing_refresh(source: Path) -> None:
    """`content` already refreshes listing results; `listings` is only for dynamic listings."""
    path = source / "res" / "settings.json"
    if not path.exists() or '"listings"' not in path.read_text():
        return
    crates = [source] + [source.parent.parent / "templates" / name for name in template_dependencies(source)]
    if not any((crate / "src").is_dir() and "DynamicListings" in crate_text(crate) for crate in crates):
        note(path, "refreshes listings without DynamicListings; content already refreshes listing results")


def check_icon(path: Path) -> None:
    if not path.exists():
        fail(path, "is missing")
        return
    header = path.read_bytes()[:24]
    if len(header) < 24 or header[:8] != b"\x89PNG\r\n\x1a\n":
        fail(path, "is not a PNG")
    elif struct.unpack(">II", header[16:24]) != (128, 128):
        fail(path, "is {}x{}; icons are 128x128".format(*struct.unpack(">II", header[16:24])))


SECTION_BANNER = re.compile(r"^\s*//+\s*[-=*#~]{3,}")
# Owner's correction on MangaHub: section titles are in title case; small words inside stay lowercase.
SECTION_TITLE = re.compile(r'(?:\btitle:\s*Some\(\s*|^\s*\(?)"([A-Z][^"{}\n]*)"(?=\.into\(\)|,)', re.M)
LOWERCASE_WORD = re.compile(
    r"^[a-z]|\s(?!(?:a|an|and|as|at|but|by|for|from|in|nor|of|on|or|the|to|via|vs|with)\b)[a-z]"
)
PAGE_SIZE = re.compile(r"page_size:\s*Some\((\d+)\)")
CHAPTER_LANGUAGE = re.compile(r"\blanguage:\s*Some\(")
# Rules from review comments on other contributors' PRs (AGENTS.md / CLAUDE.md section 3).
LINE_RULES = [
    # SwiftSoup 2.13.7 checks the page's root instead of the element, so the match is always false.
    (
        re.compile(r":has\(\s*[>+~]"),
        "opens :has() with a combinator, which never matches in the app; use :has(h2), not :has(> h2)",
    ),
    (
        re.compile(r"!needs_details\s*&&\s*!needs_chapters|!needs_chapters\s*&&\s*!needs_details"),
        "guards against neither flag being set; get_manga_update is never called that way",
    ),
    (
        re.compile(
            r"\bquery[\w.():]*\.(?:(?:filter|map|is_some_and)\(\|\w+\|\s*!\w+\.is_empty\(\)"
            r"|(?:is_none_or|is_some_and)\((?:str::is_empty|\|\w+\|\s*\w+\.is_empty\(\))\))"
        ),
        "checks for an empty query; the app passes None instead",
    ),
    (
        re.compile(r"AidokuError::(?:message|Message)\("),
        "builds an error by hand; use error! or bail!",
    ),
    (
        re.compile(r"AidokuError::Unimplemented"),
        "returns Unimplemented; leave the trait out of register_source! instead",
    ),
]


# Review comments merged sources still go against, so each prints a note (section 3).
REVIEW_NOTES = [
    (re.compile(r"MangaPageResult\s*\{\s*entries:\s*(?:Vec::new\(\)|vec!\[\]),\s*has_next_page:\s*false,?\s*\}"),
     "builds an empty page by hand; return MangaPageResult::default() (#894)"),
    (re.compile(r"\blet mut (\w+) = \1;"),
     "rebinds a parameter to make it mutable; mark the parameter `mut` (#878)"),
    (re.compile(r"if page (?:> 1|!= 1|>= 2) \{\s*return Ok\(MangaPageResult::default\(\)\)"),
     "guards against page 2; when the feed reports has_next_page: false the app never asks for it (#955)"),
    (re.compile(r"if [\w.!]*(?:nsfw|adult|mature)\w* \{\s*ContentRating::NSFW\s*\} else \{\s*ContentRating::Safe\s*\}", re.I),
     "rates everything the flag misses Safe; use Unknown unless the site says it is safe (#917)"),
    (re.compile(r"if !tags\.contains\(&?\w+\) \{\s*tags\.push\("),
     "checks every earlier tag before each push; collect them, then sort_unstable and dedup (#915)"),
    (re.compile(r"\b(\w+)\.reverse\(\);\s*(?:Ok\()?(?:let \w+[^=;]*= )?\1\s*\.into_iter\(\)"),
     "reverses a vector and then iterates it; use .rev() on the iterator (#908)"),
    (re.compile(r"\.borrow\(\)\s*\.clone\(\)"),
     "clones out of a RefCell; read it with as_deref or as_ref, and end that borrow before borrow_mut (#1028)"),
    (re.compile(r"\bfn (?!get_search_manga_list\b)\w+\([^)]*\bfilters: Vec<FilterValue>"),
     "takes the filters by value; take &[FilterValue] unless it consumes them (#948)"),
    (re.compile(r"\bfn \w*(?:date|time)\w*\(\s*\w+: (?:Option<)?String\b"),
     "takes an owned or optional date; take &str and call it with as_deref().and_then(..) (#948)"),
    (re.compile(r"\bconst (?:ALLOWED|VALID|SUPPORTED)_(?:HOSTS|SCHEMES|DOMAINS)\b"),
     "lists allowed hosts or schemes; the app only sends links that match source.json (#917, #918)"),
    (re.compile(r"\.attr\(\"[^\"]+\"\)\s*\.unwrap_or_default\(\)"),
     "turns a missing attribute into an empty string; skip the item or keep the Option (#903)"),
    (re.compile(r"\bextract\w*(?:::<[^;{}]*?>)?\([^;{}]*?\)\s*\.unwrap_or_default\(\)"),
     "turns page data it could not find into an empty result; return an error, since the page changed (#1029)"),
    (re.compile(r"\.filter\(\|\w+: &Chapter\||\.map\((?:Chapter::from|Into::<Chapter>::into)\)\s*\.filter\("),
     "filters chapters after building them; filter the site's own records first (#1031)"),
    (re.compile(r"\.sort(?:_unstable)?_by_key\(\|\w+\|\s*(?:(?:core::cmp::)?Reverse\()?\w+\.(?!to_lowercase)\w+\(\)"),
     "sorts by a method that runs for every comparison; use sort_by_cached_key when it parses a date or builds a value (#1035)"),
]


LINK_BLOCK = re.compile(r"\bLink\s*\{((?:[^{}]|\{[^{}]*\})*)\}")
LINK_SUBTITLE = re.compile(r"\bsubtitle\b(?!:\s*None)")
SEARCH_BODY = re.compile(r"fn get_search_manga_list\b(.*?)(?=\n\tfn |\n\}\n)", re.S)
PAGE_LIST_BODY = re.compile(r"fn get_page_list\b(.*?)(?=\n\tfn |\n\}\n)", re.S)
UPDATE_BODY = re.compile(r"fn get_manga_update\b(.*?)(?=\n\tfn |\n\}\n)", re.S)
LOCKED_BAIL = re.compile(r"if\s+chapter\.locked\b[^{;]*\{\s*bail!")
IMAGE_SCROLLER = re.compile(r"ImageScroller\s*\{[^}]*\bwidth:\s*None")


def check_cards(path: Path, text: str) -> None:
    """Search results and home rows carry key, title, cover, status and rating only."""
    for block in LINK_BLOCK.finditer(text):
        if LINK_SUBTITLE.search(block.group(1)):
            line = text.count("\n", 0, block.start()) + 1
            fail(path, f"line {line} gives a home row a subtitle; only the big scroller shows details")
    body = SEARCH_BODY.search(text)
    if body and "get_manga_update(" in body.group(1):
        # A pasted link can fetch details and return only the compact card.
        search = body.group(1)
        compact = re.search(
            r"let\s+Ok\((\w+)\)\s*=\s*self\.get_manga_update\(.*?\)\s*\{\s*"
            r"return Ok\(MangaPageResult\s*\{\s*entries:\s*vec!\[compact\(\1\)\]",
            search, re.S,
        )
        if not compact or search.count("get_manga_update(") != 1:
            fail(path, "search returns a series' full details as a card; look it up compactly instead")
    body = PAGE_LIST_BODY.search(text)
    if body and LOCKED_BAIL.search(body.group(1)):
        fail(path, "the reader rejects a locked chapter before requesting it; let the site's page decide (kkantan)")
    body = UPDATE_BODY.search(text)
    if body and re.search(r"\bmanga\.key\s*=[^=]", body.group(1)):
        note(path, "get_manga_update reassigns the manga key; keep the key the app passed unless the site renames series (kkantan asked)")
    for scroller in IMAGE_SCROLLER.finditer(text):
        line = text.count("\n", 0, scroller.start()) + 1
        note(path, f"line {line} leaves an image scroller unsized; set width and height when the banners have one size")
    for width in BANNER_WIDTH.finditer(text):
        if int(width.group(1)) > 400:
            line = text.count("\n", 0, width.start()) + 1
            fail(path, f"line {line} sizes banners {width.group(1)} wide; keep them within a phone's width, about 400")
    for rewrap in OPTIONAL_REWRAP.finditer(text):
        line = text.count("\n", 0, rewrap.start()) + 1
        note(path, f"line {line} unwraps an Option and wraps it again; pass the Option through, as `if x.is_some() {{ qs.push(name, x.as_deref()) }}`")
    for sort in STABLE_SORT.finditer(text):
        before = text[: sort.start()].rsplit("\n", 2)
        if len(before) < 2 or "stable" not in before[-2].lower():
            line = text.count("\n", 0, sort.start()) + 1
            note(path, f"line {line} sorts stably; use sort_unstable unless equal elements must keep their order, and say so in a comment")
    for query in QUERY_APPEND.finditer(text):
        before = text[: query.start()].rsplit("\n", 2)
        if len(before) > 1 and "query" in before[-2].lower() and before[-2].strip().startswith("//"):
            continue
        line = text.count("\n", 0, query.start()) + 1
        note(path, f"line {line} appends `?` to `{{{query.group(1)}}}`, which assumes it has no query yet; join with `&` when it does, or say why it never has one")
    for trimmed in TRIMMED_TEXT.finditer(text):
        line = text.count("\n", 0, trimmed.start()) + 1
        note(path, f"line {line} trims the result of text(), which is already trimmed")
    for selector in BRACKET_SELECTOR.finditer(text):
        line = text.count("\n", 0, selector.start()) + 1
        note(path, f"line {line} quotes a bracket in an attribute selector, which the app may read differently from the runner; compare the attribute in Rust")


# Vortex Scans set 1920 (iken review); an image scroller wider than the phone loads oversized images
BANNER_WIDTH = re.compile(r"\b(?:banner_)?width:\s*Some\((\d+)\)")
# `if let Some(query) = query { qs.push("search", Some(&query)) }` (kkantan, #908 and #905)
STABLE_SORT = re.compile(r"\.sort(\(\)|_by\(|_by_key\()")
QUERY_APPEND = re.compile(r'format!\("[^"\n]*\{([a-z_][a-z0-9_]*)\}\?')
OPTIONAL_REWRAP = re.compile(r"if let Some\((\w+)\) = \1 \{\n[^\n]*\bSome\(&?\1\)")
OPTION_PUSH = re.compile(r'\.(?:push|push_encoded|set)\(\s*"([^"]+)",\s*([a-z_]\w*)(?:\.as_deref\(\))?\s*\)')
INHERENT_INTO_MANGA = re.compile(r"\bfn into_manga\(self\)\s*->\s*Manga\b")
HAND_TIMESTAMP = re.compile(r"\bNaiveDateTime::parse_from_str\(")
BLANK_PAGE_URLS = re.compile(r"\.filter\(\|(\w*url\w*)\|\s*!\1\.is_empty\(\)\)")
# An empty string handed to a template as "none", as the obsidian consumers' home rows were.
EMPTY_TEMPLATE_VALUE = re.compile(r'(?:\(|:\s*)""(?:\.into\(\))?\s*[,)]')
# A pasted link may be trimmed before matching the base url, as multi.mangaball does.
TRIMMED_QUERY = re.compile(r"\bquery(?:\.as_deref\(\))?\s*\.(?:map\(str::trim\)|trim\(\))(?!\.strip_prefix)")
# `text()` returns normalized, trimmed text (es.eternalmangas review)
TRIMMED_TEXT = re.compile(r"\.text\(\)\)?\s*\.(?:map|filter)\(\|(\w+)(?::[^|]*)?\|\s*!?\1\.trim\(\)")


# `[class*='aspect-[2/1]']` matched cover slides in the app but not in the runner (section 3)
BRACKET_SELECTOR = re.compile(r"\[[\w-]+[*^$~|]?='[^']*[\[\]][^']*'\]")


SILENCED = re.compile(r"#!?\[\s*(?:allow|expect)\s*\([^)]*\b(?:dead_code|unused\w*)")
FULL_PATH_CALL = re.compile(r"\baidoku::(?:imports|helpers|alloc)::[\w:]*::[a-z_][a-z0-9_]*\(")
URL_CONSTANT = re.compile(r'\bconst (\w+): &str = "(https?://[^"]+)";')
STRING_CONSTANT = re.compile(r'\bconst (\w+): &str =\s*"[^"]*";')
QUERY_VALUE = re.compile(r'\.push\(\s*"[^"]+",\s*Some\((\w+)\)\s*\)')
PAGE_SIZE_SENT = re.compile(
    r'push(?:_encoded)?\(\s*"(?:limit|per_page|perPage|size|page_size|pageSize)",\s*Some\(&?([A-Z][A-Z0-9_]*)\b'
    r'|[?&](?:limit|per_page|perPage|size|page_size|pageSize)=\{([A-Z][A-Z0-9_]*)\}'
)
SINGLE_CALL_FN = re.compile(
    r"^(\t*)(?:pub(?:\([^)]*\))? )?fn (\w+)(?:<[^>]*>)?\(([^)]*)\)[^{;]*\{\n\t*([\w:]+)\(([^;{}]*)\)\n\1\}",
    re.M,
)


BARE_PUSH = re.compile(r'\.push\(\s*"([^"]+)"\s*,\s*None\s*\)')
DEFAULT_KEY_FROM = re.compile(r"^impl\s+From<[^\n]+>\s+for\s+(?:Manga|Chapter)\b.*?^\}", re.M | re.S)
DEFAULT_KEY = re.compile(r"\bkey\b[^\n]*\.unwrap_or_default\(\)")
MODEL_LITERAL = re.compile(r"\b(Manga|Chapter|Listing|Link)\s*\{((?:[^{}]|\{[^{}]*\})*)\}")
MODEL_REQUIRED_STRINGS = {
    "Manga": ("key", "title"),
    "Chapter": ("key",),
    "Listing": ("id", "name"),
    "Link": ("title",),
}
NAMED_DATE = re.compile(r'\bparse_date\(\s*[^,()]+(?:\([^()]*\))?[^,()]*,\s*"([^"]*(?:MMM|EEE)[^"]*)"')
STRFTIME_DATE = re.compile(r'\bparse_(?:local_)?date(?:_with_options)?\([^;]*?"([^"]*%[A-Za-z+][^"]*)"')
UTC_DATE = re.compile(r"""\bparse_date\([^;]*?"[^"]*'Z'"\s*\)""")
# parse_date passes no locale, so the app's formatter keeps the device's calendar (#948 check).
ISO_DATE = re.compile(r"""\bparse_date\([^;]*?"(yyyy-MM-dd'T'[^"']*)"\s*\)""")
RESHAPED_DATE = re.compile(r"""\bparse_date(?:_with_options)?\([^;]*?\.replace\('T',\s*" "\)""")
# The readnovelfull template's link_keys split the same way, so any host's link got a key.
SCHEME_SPLIT_LINK = re.compile(r'fn (?:handle_deep_link|\w*(?:key|link)\w*)\b[^}]*?split(?:_once)?\("://"\)', re.S)
# kkantan: "encoding the static values here is not necessary" (limit, page and contentMode).
STATIC_PUSH = re.compile(r'\.(?:push|set)\(\s*"([^"]+)",\s*Some\((?:&[\w.()]+\.to_string\(\)|"[^"]*")\)\s*\)')
# #928: "we wouldn't want the full url to end up as a key, so this should fail if the base url is
# incorrect." Upstream's Madara still keeps it, so it is a note.
BASE_URL_KEY_OR_SELF = re.compile(r'\.strip_prefix_or_self\(\s*&?\*?\s*(?:params\.base_url|BASE_URL)\b')
SELECT_FIRST_LIST = re.compile(r'\.select_first\(\s*"([^"]*,[^"]*)"\s*\)')
# Every merged `#[cfg(test)]` gates `mod test;`/`mod tests;`; a gated helper ships in a submission
# whose tests are left out.
CFG_TEST_ITEM = re.compile(r'#\[cfg\(test\)\]\s*\n\s*(?!(?:pub(?:\([^)]*\))?\s+)?mod\s+tests?\s*[;{])')
STRING_BODY = re.compile(r"let (\w+)\s*=[^;]*\.(?:string|data)\(\)\?;")
INLINE_STRING_JSON = re.compile(r"serde_json::from_(?:str|slice)\([^;]*\.(?:string|data)\(\)\?")
MULTI_SELECT = re.compile(r"\bMultiSelectFilter\s*\{((?:[^{}]|\{[^{}]*\})*)\}")
EMPTY_INCLUDED = re.compile(r"!\s*included\.is_empty\(\)")
LENGTH_SLICE = re.compile(r"\[\s*[\w.]+\.len\(\)\s*\.\.\s*\]")
WHOLE_TEXT_ESCAPED = re.compile(r"PageContent::text\(\s*[\w.]+\.escape_markdown\(\)\s*\)")
REMAPPED_REQUEST = re.compile(r"Request::(?:get|post|put)\([^;]*?\)\s*\.map_err\(", re.S)
# The app awaits eval_async scripts as `await (script)`, so a statement there is a syntax error
STATEMENT_EVAL_ASYNC = re.compile(r"\.eval_async\(\s*&?(?:format!\(\s*)?r?#*\"\s*(?:return|const|let|var)\b")
# SwiftSoup stores `<script>` bodies as DataNode, so `.text()` returns None in the app even though scraper passes in tests
SCRIPT_TEXT_ONLY = re.compile(r'\.select(?:_first)?\(\s*"script[^"]*"\s*\)(?:(?![;{]).)*?\.text\(\)', re.S)


ITEM_SPACING = re.compile(
    r"(?m)^(?P<indent>\t*)(?:};?|struct [^{}\n]+;)\n"
    r"(?=(?P=indent)(?:(?:pub(?:\([^)]*\))? )?(?:async )?fn\b|impl\b|register_source!))"
)


# Top-level items of different kinds, such as the last `mod` and a `const`, or two structs
# (es.eternalmangas review)
TOP_LEVEL_SPACING = re.compile(
    r"(?m)^(?:"
    r"(?:pub )?mod \w+;\n(?=(?:pub )?(?:const|static|struct|enum|fn|impl|use)\b)"
    r"|(?:};|(?:pub )?use [^\n]*;)\n(?=(?:pub )?(?:mod|const|static|struct|enum|fn|trait)\b|#\[derive)"
    r"|(?:pub )?const [^\n]*;\n(?=(?:pub )?(?:struct|enum|fn|impl)\b|#\[derive)"
    r"|\}\n(?=#\[derive|(?:pub )?(?:struct|enum|const|static|mod)\b)"
    r")"
)


def check_item_spacing(path: Path, text: str) -> None:
    reviewed = {"en.hijalascans", "en.sanascans", "en.hivescans", "es.eternalmangas", "iken",
                "vinetheme", "en.drakescans", "en.elftoon", "en.valirscans", "en.divascans", "en.kaynscans"}
    report = fail if any(part in reviewed for part in path.relative_to(ROOT).parts) else note
    for match in [*ITEM_SPACING.finditer(text), *TOP_LEVEL_SPACING.finditer(text)]:
        line = text.count("\n", 0, match.start()) + 2
        report(path, f"line {line} needs a blank line between Rust items or methods")


def shadowing_fallback(parts: list[str]) -> bool:
    """True when one alternative matches everything another does: `main h1, h1` or `h1#title, h1`."""
    for specific in parts:
        last = re.split(r"\s*[ >+~]\s*", specific)[-1]
        for broad in parts:
            if broad == specific or not broad:
                continue
            if re.search(rf"[ >]{re.escape(broad)}$", specific):
                return True
            if re.fullmatch(r"[\w-]+", broad) and re.match(rf"{re.escape(broad)}[.#\[:]", last):
                return True
    return False


def check_api_use(path: Path, text: str) -> None:
    """aidoku-rs calls that review comments replaced (AGENTS.md / CLAUDE.md sections 3 and 7)."""
    line = lambda match: text.count("\n", 0, match.start()) + 1
    for match in BARE_PUSH.finditer(text):
        fail(path, f"line {line(match)} pushes {match.group(1)!r} with None, which sends a bare key; push only when there is a value")
    # The obsidian template's `qs.push("q", query)` sent a bare `q` with no search.
    for match in OPTION_PUSH.finditer(text):
        guard = text[: match.start()].rsplit("\n", 3)[-3:]
        if not any(re.search(rf"\b{match.group(2)}\.is_some\(\)", before) for before in guard):
            note(path, f"line {line(match)} pushes the Option {match.group(2)!r} unguarded; None sends a bare {match.group(1)!r}, so push inside `if {match.group(2)}.is_some()`")
    # kkantan on #624; merged sources still convert this way, so it is a note.
    for match in INHERENT_INTO_MANGA.finditer(text):
        note(path, f"line {line(match)} converts with an inherent into_manga(self); implement From for Manga and map with Into::into")
    # kkantan on #909 and #900 prefers parse_date; merged Iken keeps chrono for RFC 3339.
    for match in HAND_TIMESTAMP.finditer(text):
        note(path, f"line {line(match)} parses a timestamp by hand; use parse_date_with_options, or chrono's parse_from_rfc3339 only where the fraction digits vary")
    # The obsidian template dropped blank page links; review on #902 asked for an error.
    for match in BLANK_PAGE_URLS.finditer(text):
        note(path, f"line {line(match)} drops blank urls; when they are page links, fail the page list instead of skipping a page")
    # kkantan on #903: "the site doesn't appear to trim queries".
    for match in TRIMMED_QUERY.finditer(text):
        note(path, f"line {line(match)} trims the search query; send it as typed")
    # kkantan on #952: prefer aidoku::HashMap over BTreeMap when key ordering is unneeded.
    lines = text.splitlines()
    for match in re.finditer(r"\bBTreeMap\b", text):
        at = line(match)
        above = lines[at - 2] if at > 1 else ""
        here = lines[at - 1] if at <= len(lines) else ""
        if not any("//" in s and re.search(r"\b(?:order|sort)", s.split("//", 1)[1], re.I) for s in (above, here)):
            note(path, f"line {at} uses BTreeMap; prefer aidoku::HashMap unless key ordering is needed")
    # Dante opened a chapter on no pages; only a function that builds the pages itself is read.
    pages = function_body(text, "get_page_list")
    if pages and re.search(r"\bPage(?:Content::|\s*\{)", pages[1]) and not re.search(r"is_empty\(\)|\bbail!|\berror!", pages[1]):
        note(path, f"line {pages[0]} returns a page list without refusing an empty one; bail with a message when there are no pages")
    # ReaderPageView.swift upscales these on the main thread, which the upscaler waits for.
    for match in re.finditer(r"\bPageContent::(?:image\(|Image\b)", text):
        note(path, f"line {line(match)} gives a page as an image, which freezes the app with Upscale Images on; give an address and swap the picture in process_page_image")
    # kkantan on #940: appending ` (Novel)` without checking ends_with can double-label fallback titles.
    for match in re.finditer(r'(?:format!\(\s*"\{[^"}]+\}\s*\(Novel\)"|\.push_str\(\s*"\s*\(Novel\)")', text):
        at = line(match)
        # Dante's guard checked "[Novel]" while it appended "(Novel)", so the label checked must be the one added.
        guard = "\n".join(lines[max(0, at - 10) : at]).replace(match.group(0), "")
        if "ends_with" not in guard or '(Novel)"' not in guard:
            note(path, f"line {at} appends ' (Novel)' without checking ends_with for that label; guard against double-labeling")
    for match in DEFAULT_KEY_FROM.finditer(text):
        if DEFAULT_KEY.search(match.group(0)):
            fail(path, f"line {line(match)} defaults a missing key in From; make it TryFrom with an error")
    for match in MODEL_LITERAL.finditer(text):
        kind, body = match.group(1), match.group(2)
        fields = "|".join(MODEL_REQUIRED_STRINGS[kind])
        for field in re.finditer(rf"\b({fields})\s*:[^,}}]*\.unwrap_or_default\(\)", body):
            at = text.count("\n", 0, match.start(2) + field.start()) + 1
            fail(path, f"line {at} defaults {kind}.{field.group(1)} with unwrap_or_default; require the value or omit the model")
    for match in NAMED_DATE.finditer(text):
        fail(path, f"line {line(match)} parses {match.group(1)!r} in the device's locale; use parse_date_with_options with \"en_US_POSIX\"")
    for match in STRFTIME_DATE.finditer(text):
        fail(path, f"line {line(match)} passes strftime specifier {match.group(1)!r} to parse_date; Aidoku's DateFormatter uses Unicode UTS #35 patterns such as \"yyyy-MM-dd'T'HH:mm:ssXXX\"")
    # kkantan on #916; merged sources still do this, so it is a note.
    for match in UTC_DATE.finditer(text):
        note(path, f"line {line(match)} parses a UTC timestamp in the device's time zone; use parse_date_with_options with \"UTC\"")
    for match in ISO_DATE.finditer(text):
        note(path, f"line {line(match)} parses {match.group(1)!r} with the device's locale and calendar; use parse_date_with_options with \"en_US_POSIX\" and \"UTC\"")
    # Toonz reshaped its timestamps only so the test runner could parse them.
    for match in RESHAPED_DATE.finditer(text):
        note(path, f"line {line(match)} reshapes an ISO timestamp before parsing; parse it as \"yyyy-MM-dd'T'HH:mm:ss.SSSXXX\" in \"UTC\"")
    # 84 of 85 merged handlers strip BASE_URL; es.olympusscanlation splits, so it is a note.
    for match in SCHEME_SPLIT_LINK.finditer(text):
        note(path, f"line {line(match)} splits a link on \"://\", which keys any host's link; strip BASE_URL as merged handlers do")
    for match in STATIC_PUSH.finditer(text):
        note(path, f"line {line(match)} encodes the fixed value of {match.group(1)!r}; push_encoded it, keeping push for user input")
    for match in BASE_URL_KEY_OR_SELF.finditer(text):
        note(path, f"line {line(match)} keeps the whole url when the base url doesn't match; use strip_prefix(..)? so a foreign link fails")
    # A selector list matches in page order, so a broader fallback can win over the specific
    # selector it backs up: Rinko's chapter links resolved to the menu's `/comic/` link.
    for match in SELECT_FIRST_LIST.finditer(text):
        if shadowing_fallback([part.strip() for part in match.group(1).split(",")]):
            note(path, f"line {line(match)} select_first takes the first match in page order, so a broader alternative can win; select the specific one alone")
    if path.name not in ("test.rs", "tests.rs"):
        for match in CFG_TEST_ITEM.finditer(text):
            fail(path, f"line {line(match)} gates a helper with #[cfg(test)]; move it into the test module, as every merged source does")
    for name in STRING_BODY.findall(text):
        for match in re.finditer(rf"serde_json::from_(?:str|slice)\(\s*&?{name}\b", text):
            fail(path, f"line {line(match)} parses a response body with serde_json; use .json_owned()")
    for match in INLINE_STRING_JSON.finditer(text):
        fail(path, f"line {line(match)} parses a response body with serde_json; use .json_owned()")
    for match in MULTI_SELECT.finditer(text):
        body = match.group(1)
        if re.search(r"\bis_genre:\s*true", body) and not re.search(r"\buses_tag_style:\s*true", body):
            fail(path, f"line {line(match)} builds a genre multi-select without uses_tag_style: true")
    # Merged sources keep both, xcomic's to let a setting survive an empty override.
    for match in EMPTY_INCLUDED.finditer(text):
        note(path, f"line {line(match)} checks included for emptiness; a multi-select with nothing chosen isn't sent")
    for match in LENGTH_SLICE.finditer(text):
        note(path, f"line {line(match)} slices off a prefix by its length; consider strip_prefix")
    for match in WHOLE_TEXT_ESCAPED.finditer(text):
        fail(path, f"line {line(match)} escapes a whole chapter, making one paragraph of hard breaks; escape each line and join them with blank lines")
    for pattern, message in REVIEW_NOTES:
        for match in pattern.finditer(text):
            note(path, f"line {line(match)} {message}")
    for match in REMAPPED_REQUEST.finditer(text):
        fail(path, f"line {line(match)} remaps a request error; Request only fails on a bad url, so use ?")
    for match in STATEMENT_EVAL_ASYNC.finditer(text):
        fail(path, f"line {line(match)} passes statements to eval_async; the app awaits one expression, so pass the promise itself")
    # en.webnex v33 waited forever in the app: the hidden web view never draws the frame React starts on.
    if (match := re.search(r"\.add_user_script\(", text)) and "requestAnimationFrame" not in text:
        note(path, f"line {line(match)} adds a user script without a timer-backed requestAnimationFrame; the web view is never on screen, so a page that starts on a frame never does")
    for match in SCRIPT_TEXT_ONLY.finditer(text):
        if not re.search(r"\.(?:data|html)\(\)", match.group(0)):
            fail(path, f"line {line(match)} reads a <script> with .text() without .data() or .html(); SwiftSoup stores <script> as a DataNode so .text() is empty in the app")


# `description: ...escape_markdown()` or a description helper that escapes its text.
ESCAPED_DESCRIPTION = re.compile(
    r"(?:\bdescription\s*(?::(?!:)|=(?!=))[^;]*?"
    r"|\bfn \w*(?:description|synopsis|summary)\w*\((?:(?!\n\}).)*?)\.escape_markdown\(\)", re.S)
PLAIN_DESCRIPTION = re.compile(r"//.*\bplain\b", re.I)


def check_descriptions(source: Path, upstream: bool) -> None:
    """kkantan on MKissa: "why are we escaping markdown?" BaeToon and LGBToon did it again."""
    # Merged sources escape text that really is plain, so archived code only gets a note.
    report = note if upstream else fail
    for path in sorted((source / "src").rglob("*.rs")):
        if path.name in ("test.rs", "tests.rs"):
            continue
        text = path.read_text()
        for match in ESCAPED_DESCRIPTION.finditer(text):
            above = "\n".join(text[: match.start()].splitlines()[-3:])
            if not PLAIN_DESCRIPTION.search(above + match.group(0)):
                line = text.count("\n", 0, match.end()) + 1
                report(path, f"line {line} escapes a description's Markdown, which the details page renders; keep it as en.mkissa does, or say above it that the sampled descriptions are plain text")


def check_filter_handling(source: Path) -> None:
    """Filter declarations that the source's own code contradicts."""
    path = source / "res" / "filters.json"
    try:
        filters = json.loads(path.read_text()) if path.exists() else []
    except json.JSONDecodeError:
        return
    # A template owns the code that reads its consumers' filters.
    if not isinstance(filters, list) or template_dependencies(source):
        return
    code = crate_text(source)
    for item in filters:
        if (isinstance(item, dict) and item.get("type") == "sort"
                and item.get("canAscend") is not False and not re.search(r"\bascending\b", code)):
            note(path, "the sort offers an ascending arrow the code never reads; set canAscend to false")


def crate_text(source: Path) -> str:
    return "\n".join(p.read_text() for p in sorted((source / "src").rglob("*.rs")) if p.name != "test.rs")


def check_naming(source: Path) -> None:
    """Constants and wrappers merged sources write differently (AGENTS.md / CLAUDE.md section 8)."""
    text = crate_text(source)
    # An import isn't a use: a helper imported once and called once is still used once.
    code = re.sub(r"^\s*(?:pub(?:\([^)]*\))? )?use [^;]*;", "", text, flags=re.M | re.S)
    uses = lambda name: len(re.findall(rf"\b{name}\b", code)) - 1
    urls = dict(URL_CONSTANT.findall(text))
    for name, value in urls.items():
        base = next((other for other, prefix in urls.items() if other != name and value.startswith(prefix + "/") and value != prefix + "/"), None)
        endpoint = uses(name) and len(re.findall(rf"\{{{name}\}}\?", text)) == uses(name)
        if base and endpoint:
            fail(source, f"{name} is {base} plus a path, used only with a query; format it inline from {base}")
    strings = set(STRING_CONSTANT.findall(text))
    for name in QUERY_VALUE.findall(text):
        if name in strings and uses(name) == 1:
            fail(source, f"{name} is sent once as a query value; write the value where it is sent")
    for groups in PAGE_SIZE_SENT.findall(text):
        name = groups[0] or groups[1]
        if not name.endswith("SIZE"):
            note(source, f"{name} is sent as a page size; most merged sources call it PAGE_SIZE or <THING>_PAGE_SIZE")
    wrappers = set()
    for path in sorted((source / "src").rglob("*.rs")):
        if path.name in ("test.rs", "settings.rs"):
            continue
        file_text = path.read_text()
        for match in SINGLE_CALL_FN.finditer(file_text):
            indent, name, params, callee, args = match.groups()
            before = file_text[: match.start()]
            impl = re.findall(rf"^{indent[:-1]}impl\b[^\n]*", before, re.M) if indent else []
            if (impl and " for " in impl[-1]) or callee[0].isupper() or name == "new":
                continue  # Trait methods, constructors and Ok(..) bodies aren't wrappers.
            line = before.count("\n") + 1
            own_fields = args and all(a.strip().startswith("self.") for a in args.split(","))
            if "self" in params and "." not in callee and own_fields:
                note(path, f"line {line} fn {name} only passes its own fields to {callee}; consider calling {callee} directly")
            elif uses(name) == 1:
                note(path, f"line {line} fn {name} only calls {callee} and is used once; consider inlining it")
                wrappers.add(name)
    # kkantan on MangaKatana: a free helper beside the types goes inline in its one caller, or in helpers.rs.
    for name in ("lib.rs", "models.rs"):
        path = source / "src" / name
        file_text = path.read_text() if path.exists() else ""
        for match in re.finditer(r"^(?:pub(?:\([^)]*\))? )?fn (\w+)", file_text, re.M):
            helper = match.group(1)
            # serde names its functions in a string, so they can't be inlined.
            if helper not in wrappers and uses(helper) == 1 and f'"{helper}"' not in code:
                line = file_text.count("\n", 0, match.start()) + 1
                note(path, f"line {line} fn {helper} is a free function in {name} used once; inline it in its caller or move it to helpers.rs")


def check_rust(source: Path, single_language: bool) -> None:
    has_settings = (source / "src" / "settings.rs").exists()
    has_home = (source / "src" / "home.rs").exists()
    for path in sorted((source / "src").rglob("*.rs")):
        check_text_file(path)
        lines = path.read_text().splitlines()
        for number, line in enumerate(lines, 1):
            # A justified exception, such as a field serde needs to tell untagged variants
            # apart, carries a comment on the line above.
            justified = number > 1 and lines[number - 2].strip().startswith("//")
            if SILENCED.search(line) and not justified:
                fail(path, f"line {number} silences an unused-code warning; delete the code, or comment why it must stay")
        if path.name == "test.rs":
            continue
        body = path.read_text()
        manifest = source / "Cargo.toml"
        if path.name == "lib.rs" and manifest.exists() and "templates/" in manifest.read_text():
            # Owner's correction on the obsidian consumers: "" stood for "no heading" and "no selector".
            for match in EMPTY_TEMPLATE_VALUE.finditer(body):
                at = body.count("\n", 0, match.start()) + 1
                note(path, f"line {at} passes an empty string to the template; say \"none\" with an Option or a variant without the value")
        if path.name == "lib.rs" and has_home and re.search(r"\bimpl\s+Dynamic(?:Filters|Settings)\s+for\b", body):
            note(path, "implements DynamicFilters or DynamicSettings in lib.rs alongside home.rs; put dynamic filter and setting builders in filters.rs")
        if path.name == "home.rs":
            if source.name.startswith(("en.", "multi.")):
                for title in SECTION_TITLE.finditer(body):
                    if LOWERCASE_WORD.search(title.group(1)):
                        at = body.count("\n", 0, title.start(1)) + 1
                        fail(path, f'line {at} titles a section "{title.group(1)}"; capitalize its main words')
            for match_obj in re.finditer(r"\bChapter\s*\{((?:[^{}]|\{[^{}]*\})*)\}", body):
                for field in re.finditer(r"\b(url|language):\s*Some\(", match_obj.group(1)):
                    at = body.count("\n", 0, match_obj.start(1) + field.start()) + 1
                    note(path, f"line {at} sets Chapter.{field.group(1)} on a home row, which the app does not use (kkantan)")
        if path.name == "helpers.rs":
            fns = re.findall(r"^\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+\w+", body, re.M)
            non_blank = sum(1 for line in body.splitlines() if line.strip() and not line.lstrip().startswith("//"))
            if len(fns) == 1 and non_blank <= 20:
                note(path, "defines only one short helper function; consider inlining it rather than creating a separate module")
        check_cards(path, body)
        check_item_spacing(path, body)
        check_api_use(path, body)
        for match_obj in re.finditer(
            r"(?:\bSome\(|\.map\(\s*\|\w+\|)\s*[\w.()]*\.into\(\)\s*\)\s*\.filter\(\s*\|\w+(?::\s*&String)?\|\s*!\w+\.is_empty\(\)\s*\)",
            body,
        ):
            line_no = body.count("\n", 0, match_obj.start()) + 1
            note(path, f"line {line_no} allocates a String before checking is_empty(); use (!s.is_empty()).then(|| s.into())")
        for number, line in enumerate(path.read_text().splitlines(), 1):
            where = f"line {number}"
            if SECTION_BANNER.match(line):
                fail(path, f"{where} is a decorative divider")
            size = PAGE_SIZE.search(line)
            if size and int(size.group(1)) > 5:
                fail(path, f"{where} sets page_size {size.group(1)}; home components take 5 at most")
            if single_language and CHAPTER_LANGUAGE.search(line):
                fail(path, f"{where} sets a chapter language on a single-language source")
            if has_settings and path.name != "settings.rs" and "defaults_get" in line:
                fail(path, f"{where} reads a setting outside settings.rs")
            call = FULL_PATH_CALL.search(line)
            if call and not line.lstrip().startswith(("use ", "pub use ", "//")):
                note(path, f"{where} calls {call.group(0)[:-1]} by its full path; import it")
            if not line.lstrip().startswith("//"):
                if re.search(r'"[^"]*\?\{[a-z_]+\}&', line):
                    note(path, f"{where} appends & after a query string variable; push every parameter into QueryParameters")
            for pattern, message in LINE_RULES:
                if pattern.search(line):
                    fail(path, f"{where} {message}")


def readme_version(source_id: str) -> int | None:
    readme = (ROOT / "README.md").read_text()
    found = set(re.findall(rf"sources/{re.escape(source_id)}-v(\d+)\.aix", readme))
    shown = set(re.findall(rf"{re.escape(source_id)}-v\d+\.aix\">\.aix \(v(\d+)\)", readme))
    if len(found | shown) > 1:
        fail(ROOT / "README.md", f"{source_id} links more than one version: {sorted(found | shown)}")
    return int(next(iter(found))) if found else None


def unbumped_upstream_change(source: Path, base: str, prefix: str) -> bool:
    # A lockfile sync keeps its upstream version, and so does a consumer a template change doesn't
    # fix: it only declares the app version the rebuilt template needs (#940).
    changed = set(git("diff", "--name-only", base, "--", prefix).splitlines())
    if not changed:
        return True
    metadata = prefix + "/res/source.json"
    if not changed <= {prefix + "/Cargo.lock", metadata}:
        return False
    if metadata not in changed:
        return True

    def info(text: str) -> dict:
        data = json.loads(text).get("info", {})
        data.pop("minAppVersion", None)
        return data

    return info(git("show", f"{base}:{metadata}")) == info((source / "res" / "source.json").read_text())


def check_version_bump(source: Path, version: int, base: str, lock_sync: bool = False) -> None:
    path = source / "res" / "source.json"
    paths = [str(source.relative_to(ROOT))]
    if lock_sync and unbumped_upstream_change(source, base, paths[0]):
        return
    manifest = tomllib.loads((source / "Cargo.toml").read_text())
    for dependency in manifest.get("dependencies", {}).values():
        if isinstance(dependency, dict) and "path" in dependency:
            try:
                paths.append(str((source / dependency["path"]).resolve().relative_to(ROOT)))
            except ValueError:
                continue
    changed = git("diff", "--name-only", base, "--", *paths).splitlines()
    runtime = [name for name in changed if not name.endswith(("/src/test.rs", "/src/source_test.rs"))]
    if not runtime:
        return
    try:
        before = json.loads(git("show", f"{base}:{path.relative_to(ROOT)}"))
    except subprocess.CalledProcessError:
        return
    if version <= before.get("info", {}).get("version", 0):
        fail(path, f"version {version} was not bumped from {base}")
    # A rewrite keeps the migration prompt readers below that version still need
    breaking = before.get("config", {}).get("breakingChangeVersion")
    if breaking and json.loads(path.read_text()).get("config", {}).get("breakingChangeVersion", 0) < breaking:
        fail(path, f"breakingChangeVersion {breaking} from {base} was removed or lowered")


def check_legacy_version(path: Path, source_id: str, version: int) -> None:
    # The app offers an update only for a higher version than the one installed
    first = runpy.run_path(str(Path(__file__).with_name("check-upstream-scope.py")))["initial_upstream_version"](source_id)
    if version < first:
        fail(path, f"version {version} is not above the legacy source's; start at {first}")


RELEASE_PROFILE = ('panic = "abort"', 'opt-level = "s"', "strip = true", "lto = true")
AIDOKU_TEST = re.compile(r"#\[aidoku_test\]\s*fn (\w+)\(\)[^{]*\{(.*?)\n\}", re.S)


def check_cargo(path: Path) -> None:
    """Every upstream source builds with the same release profile."""
    text = path.read_text()
    release = text.split("[profile.release]", 1)[1] if "[profile.release]" in text else ""
    missing = [line for line in RELEASE_PROFILE if line not in release]
    if missing:
        fail(path, f"[profile.release] lacks {', '.join(missing)}, which every upstream source sets")
    if re.search(r"(?m)^chrono\s*=", text):
        note(path, "depends on chrono; reviewers favour aidoku's parse_date")
    check_patch_versions(path)


def check_patch_versions(path: Path) -> None:
    """kkantan on COCOMIC: crates.io dependencies leave the patch version out, in templates too."""
    try:
        manifest = tomllib.loads(path.read_text())
    except tomllib.TOMLDecodeError:
        manifest = {}
    for section in ("dependencies", "dev-dependencies"):
        for name, spec in manifest.get(section, {}).items():
            if isinstance(spec, dict) and ("git" in spec or "path" in spec):
                continue
            ver = spec if isinstance(spec, str) else (spec.get("version") if isinstance(spec, dict) else None)
            if isinstance(ver, str) and re.fullmatch(r"[=~^]?\d+\.\d+\.\d+", ver):
                note(path, f"dependency {name!r} pins patch version {ver!r}; exclude the patch version")


# aidoku-rs commits whose bail! ends in a semicolon; Rust 1.99 rejects that under -Dwarnings
# wherever bail! is a match arm. Upstream moved every source to ae6485e, which removed it.
STALE_AIDOKU_RS = ("1a6bb691", "a386ee40")


def check_template_locks(source: Path) -> None:
    lock = source / "Cargo.lock"
    if not lock.exists():
        return
    packages = {item["name"]: item for item in tomllib.loads(lock.read_text()).get("package", [])}
    pending = [source]
    seen = set()
    while pending:
        crate = pending.pop().resolve()
        if crate in seen:
            continue
        seen.add(crate)
        manifest = crate / "Cargo.toml"
        if not manifest.exists():
            continue
        for dependency in tomllib.loads(manifest.read_text()).get("dependencies", {}).values():
            if not isinstance(dependency, dict) or "path" not in dependency:
                continue
            folder = (crate / dependency["path"]).resolve()
            target = folder / "Cargo.toml"
            if not target.exists():
                continue
            info = tomllib.loads(target.read_text())
            name = info["package"]["name"]
            node = packages.get(name)
            if node is None:
                fail(lock, f"path dependency {name!r} is missing; refresh this consumer's lockfile")
                continue
            locked = {entry.split(" ", 1)[0] for entry in node.get("dependencies", [])}
            for alias, value in info.get("dependencies", {}).items():
                if isinstance(value, dict) and value.get("optional"):
                    continue
                package = value.get("package", alias) if isinstance(value, dict) else alias
                if package not in locked or package not in packages:
                    fail(lock, f"template {name!r} lacks dependency {package!r}; refresh every consumer's lockfile")
            pending.append(folder)


def check_lock(path: Path) -> None:
    if not path.exists():
        return
    for commit in STALE_AIDOKU_RS:
        if f"aidoku-rs.git#{commit}" in path.read_text():
            fail(path, f"locks aidoku-rs {commit}, whose bail! fails under -Dwarnings; run cargo update -p aidoku -p aidoku-test")


def check_test_dependencies(source: Path) -> None:
    manifest = source / "Cargo.toml"
    data = tomllib.loads(manifest.read_text())
    if "serde_json" in data.get("dev-dependencies", {}):
        rust = "\n".join(path.read_text() for path in (source / "src").rglob("*.rs"))
        if not re.search(r"\bserde_json\b", rust):
            note(manifest, "serde_json dev dependency has no source or test usage; omit test-only dependencies from submissions")


def check_tests(source: Path) -> None:
    """A test that asserts nothing passes whatever the source does."""
    for path in sorted((source / "src").rglob("*.rs")):
        for test in AIDOKU_TEST.finditer(path.read_text()):
            if not re.search(r"\bassert|\.unwrap(?:_err)?\(|\.expect\(", test.group(2)):
                fail(path, f"test {test.group(1)} asserts nothing")


def check_template_http(template: str) -> None:
    """Live-tested templates check HTTP status before decoding response bodies."""
    for name in ("imp.rs", "v2.rs", "child_theme.rs", "home.rs"):
        path = ROOT / "templates" / template / "src" / name
        if not path.exists():
            continue
        text = path.read_text()
        unchecked = (re.search(r"\bRequest::", text) if template == "keyoapp" else
                     re.search(r"\bRequest::\w+\([^;\n]*\)\?\s*\.(?:html|string|json_owned)\s*\(", text))
        if unchecked:
            fail(path, f"bypasses {template} HTTP status checks; use checked fetch helpers")


def consumer_names(template: str) -> list[str]:
    names = []
    for manifest in sorted((ROOT / "sources").glob("*/Cargo.toml")):
        metadata = manifest.parent / "res/source.json"
        if template in template_dependencies(manifest.parent) and metadata.exists():
            try:
                name = json.loads(metadata.read_text()).get("info", {}).get("name")
            except json.JSONDecodeError:
                continue
            if isinstance(name, str) and name:
                names.append(name)
    return names


def check_template_review(template: str) -> None:
    # No other sources named in code comments (AGENTS.md / CLAUDE.md section 9), a template's consumers included.
    names = {re.sub(r"\s+", "", name).lower(): name for name in consumer_names(template)}
    for path in (ROOT / "templates" / template / "src").glob("*.rs"):
        if path.name not in {"test.rs", "source_test.rs"}:
            check_item_spacing(path, path.read_text())
            for number, line in enumerate(path.read_text().splitlines(), 1):
                comment = re.search(r"(?:^|\s)//(.*)", line)
                squashed = re.sub(r"\s+", "", comment.group(1)).lower() if comment else ""
                for key, name in names.items():
                    if key in squashed:
                        fail(path, f"line {number} names the consumer {name!r} in a comment; describe the site's behaviour instead")
    if template != "keyoapp":
        return
    for path in (ROOT / "templates" / template / "src").glob("*.rs"):
        if path.name == "test.rs":
            continue
        text = re.sub(r"(?m)^\s*//.*$", "", path.read_text())
        for assignment in re.findall(r"\bmanga\.description\s*=([^;]+);", text):
            if re.search(r'\.select_first\(\s*"#expand_content"\s*\)', assignment) and not re.search(r"\.(?:or|or_else)\(", assignment):
                fail(path, "Keyoapp synopsis depends only on the expansion control; support short descriptions too")
        for function in re.findall(r"\bfn\s+(?:names|parse_names)\b.*?\n\}", text, re.S):
            if re.search(r'\.split\(\s*", "\s*\)', function):
                fail(path, "Keyoapp credits split only on comma-space; split verified commas/ampersands and run review contracts")


def check_reviewed_consumer(source: Path, info: dict) -> None:
    templates = template_dependencies(source)
    minimum = info.get("info", {}).get("minAppVersion")
    if isinstance(minimum, str) and re.fullmatch(r"\d+\.\d+\.\d+", minimum) and tuple(map(int, minimum.split("."))) < (0, 8, 3):
        for template in templates:
            rust = "\n".join(re.sub(r"(?m)^\s*//.*$", "", path.read_text())
                             for path in (ROOT / "templates" / template / "src").glob("*.rs")
                             if path.name not in {"test.rs", "source_test.rs"})
            if re.search(r"\.\s*child_nodes\s*\(", rust):
                fail(source / "res/source.json", f"template {template!r} uses child_nodes; every consumer needs minAppVersion 0.8.3")
    source_id = source.name
    lib = source / "src/lib.rs"
    registration = re.search(r"register_source!\((.*?)\);", lib.read_text(), re.S) if lib.is_file() else None
    traits = set(re.findall(r"\b\w+\b", registration.group(1))) if registration else set()
    if "madara" in templates and "Home" in traits and "ListingProvider" not in traits:
        fail(source / "src/lib.rs", "Madara's home links its latest row to a listing; register ListingProvider with Home")
    if "madara" in templates and "DynamicFilters" in traits:
        note(source / "src/lib.rs", "Madara genres belong in filters.json (update_genres.py); keep DynamicFilters only where the list can't be captured")
    if "vinetheme" in templates and re.search(r"\bDynamicFilters\b", (source / "src/lib.rs").read_text()):
        if not info.get("config", {}).get("supportsTagSearch"):
            fail(source / "res/source.json", "Vine dynamic genre/tag taps require supportsTagSearch")
    include_only = "keyoapp" in templates or ("mangathemesia" in templates and source_id in {
        "en.scythescans", "en.lagoonscans", "en.ravenscans", "en.ragescans",
        "en.violetscans", "en.thunderscans", "en.madarascans", "en.evascans",
    })
    filters_path = source / "res/filters.json"
    try:
        filters = json.loads(filters_path.read_text()) if filters_path.exists() else []
    except json.JSONDecodeError:
        return
    if include_only and isinstance(filters, list):
        for item in filters:
            if isinstance(item, dict) and item.get("type") == "multi-select" and item.get("canExclude") is True:
                fail(filters_path, f"{item.get('id')!r} enables exclusions on a reviewed include-only site")
    if source_id == "es.eternalmangas":
        for item in filters:
            if isinstance(item, dict) and item.get("id") == "genre" and not item.get("isGenre"):
                fail(filters_path, "reviewed genre filter must retain isGenre")
    if source_id == "multi.mangaball":
        settings = source / "src/settings.rs"
        if settings.exists() and re.search(
            r'defaults_get::<Vec<String>>\("languages"\)\s*\.filter\(\|\w+\|\s*!\w+\.is_empty\(\)\)',
            settings.read_text(),
        ):
            fail(settings, "cleared languages must stay empty; only an unset value uses the fallback")
    if source_id == "en.ragescans" and "mangathemesia" in templates:
        if info.get("config", {}).get("supportsAuthorSearch") or any(isinstance(item, dict) and item.get("id") == "author" for item in filters):
            fail(filters_path, "author search has no verified author metadata on this reviewed site")
        text = "\n".join(re.sub(r"(?m)^\s*//.*$", "", path.read_text()) for path in (source / "src").glob("*.rs") if path.name != "test.rs")
        for field in ("series_author_selector", "series_artist_selector"):
            selector = re.search(rf'\b{field}:\s*(?:r\#*)?"([^"]+)"', text)
            if not selector or any(".tsinfo" not in part or ".imptdt" not in part for part in selector.group(1).split(",")):
                fail(source / "src/lib.rs", f"{field} must stay inside this site's reviewed .tsinfo .imptdt metadata rows")
        if not re.search(r"viewer_override:\s*Some\(\s*(?:Viewer::)?Webtoon\s*\)", text):
            fail(source / "src/lib.rs", "reviewed Manga labels require the Webtoon viewer override on this site")
    if source_id == "en.madarascans" and (source / "res/icon.png").exists():
        digest = hashlib.sha256((source / "res/icon.png").read_bytes()).hexdigest()
        # Reject the reviewed white asset; replacement branding still needs a visual check.
        if digest == "47ab6b5080e05b86b94d3f97350f5e113737fb0330c6a69485390364f655c9b3":
            fail(source / "res/icon.png", "restores the rejected white-background icon; use the reviewed dark artwork")
        elif digest != "74dc07a11f7bc50097208825f2c9aec07e16c8a91ed0eb6b4dd5e8b52851b011":
            note(source / "res/icon.png", "differs from the reviewed icon; verify its opaque background fits the site's artwork/header")


def check_script_files(source: Path) -> None:
    # No merged source ships JavaScript: web view scripts are short inline strings passed to eval.
    for folder in ("src", "res"):
        for path in sorted((source / folder).rglob("*")):
            if path.suffix in (".js", ".mjs", ".ts"):
                fail(path, "is a script file; pass web view JavaScript inline, as merged sources do")


def check_source(source_id: str, base: str | None, upstream: bool = False) -> None:
    source = SOURCES / source_id
    if not (source / "Cargo.toml").exists():
        return
    for name in ("Cargo.toml", ".cargo/config.toml"):
        if not (source / name).exists():
            fail(source, f"has no {name}")
        else:
            check_text_file(source / name)
    check_cargo(source / "Cargo.toml")
    check_lock(source / "Cargo.lock")
    check_template_locks(source)
    check_tests(source)
    check_test_dependencies(source)
    info = check_source_json(source / "res" / "source.json", source_id, base)
    check_reviewed_consumer(source, info)
    check_icon(source / "res" / "icon.png")
    for name in ("filters.json",):
        if (source / "res" / name).exists():
            check_filters_json(source / "res" / name, info.get("info", {}).get("contentRating"))
    if (source / "res" / "settings.json").exists():
        check_settings_json(source / "res" / "settings.json", info.get("info", {}).get("contentRating"))
        check_listing_refresh(source)
    languages = info.get("info", {}).get("languages", [])
    check_rust(source, len(languages) == 1)
    check_naming(source)
    check_descriptions(source, upstream)
    check_filter_handling(source)
    check_script_files(source)

    version = info.get("info", {}).get("version")
    if isinstance(version, int):
        check_legacy_version(source / "res" / "source.json", source_id, version)
    if upstream:
        if base and isinstance(version, int):
            check_version_bump(source, version, base, lock_sync=True)
        return
    shown = readme_version(source_id)
    if shown is None:
        fail(ROOT / "README.md", f"has no row for {source_id}")
    elif shown != version:
        fail(ROOT / "README.md", f"{source_id} links v{shown}, source.json is v{version}")
    if base and isinstance(version, int):
        check_version_bump(source, version, base)


def check_readme_counts() -> None:
    """The route count, the header alt text and the badge are written by hand; they drifted to
    18 and 17 while the grid held 20 cards."""
    readme, badge = ROOT / "README.md", ROOT / "media" / "badge-sources.svg"
    if not readme.exists() or not badge.exists():
        return
    text = readme.read_text()
    cards = len(set(re.findall(r'sources/([a-z]+\.[a-z0-9.-]+)-v\d+\.aix">\.aix', text)))
    shown = {
        "routes line": re.findall(r"<b>(\d+) routes</b>", text),
        "badge alt text": re.findall(r'alt="(\d+) sources"', text),
        "badge": re.findall(r'aria-label="(\d+) sources"|>(\d+)</text>', badge.read_text()),
    }
    for name, values in shown.items():
        numbers = {int(v) for value in values for v in (value if isinstance(value, tuple) else (value,)) if v}
        if numbers != {cards}:
            fail(readme, f"{name} says {sorted(numbers)} but the grid has {cards} sources")


def main() -> int:
    global ROOT, SOURCES
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base")
    parser.add_argument("--repo", type=Path, default=ROOT)
    parser.add_argument("--upstream", action="store_true", help="Source rules only; no fork README or agent files")
    parser.add_argument("sources", nargs="*")
    args = parser.parse_args()
    ROOT = args.repo.resolve()
    SOURCES = ROOT / "sources"
    names = args.sources or (changed_sources(args.base) if args.base else sorted(p.name for p in SOURCES.iterdir()))
    if not args.upstream:
        result = subprocess.run([sys.executable, str(ROOT / "scripts/sync-agent-docs.py"), "--check"], capture_output=True, text=True)
        if result.returncode:
            failures.append(result.stdout.strip() or result.stderr.strip())
        check_readme_counts()
    for name in names:
        check_source(name, args.base, args.upstream)

    if args.base:
        for template in reviewed_templates(names, args.base):
            check_rust(ROOT / "templates" / template, False)
            check_patch_versions(ROOT / "templates" / template / "Cargo.toml")

    for template in ("keyoapp", "mangathemesia", "iken"):
        if any(template in template_dependencies(SOURCES / name)
               for name in names if (SOURCES / name / "Cargo.toml").exists()):
            check_template_review(template)
            if not args.upstream:
                check_template_http(template)

    for item in notes:
        print(f"NOTE {item}")
    for failure in failures:
        print(f"FAIL {failure}")
    print(f"checked {len(names)} source(s): {len(failures)} failure(s), {len(notes)} note(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
