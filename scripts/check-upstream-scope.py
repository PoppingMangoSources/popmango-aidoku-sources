#!/usr/bin/env python3
"""Check a submission's tree AND commit history against upstream, without checking it out."""

import argparse
import json
import re
import subprocess
import tomllib
from pathlib import Path

SOURCE_ID = re.compile(r"(?:[a-z]{2,3}|multi)\.[a-z0-9][a-z0-9.-]*\Z")
TEMPLATE_DEPENDENCY = re.compile(r'path\s*=\s*"\.\./\.\./templates/([A-Za-z0-9_-]+)"')
SOURCE_BRANCHES = {
    "fix/kagane-chapter-fetch": "multi.kagane",
    "fix-eternal": "es.eternalmangas",
    "feat/kagane-update-mirrors": "multi.kagane",
    "feat/xcomic-update-mirrors": "multi.xcomic",
    "feat/aquamanga-update-domain": "en.aquamanga",
    "fix-flame-titles": "en.flamecomics",
    "fix-siren-domain": "en.sirenscans",
}
# A source id has a dot, so fix/<name> without one is a template fix
TEMPLATE_BRANCH = re.compile(r"(?:feat/([a-z0-9_]+)-template|fix/([a-z0-9_]+))\Z")
# A review-fix commit the owner asked for, appended after the submission's own commits.
REVIEW_FIX = re.compile(r"fix\([a-z0-9_.-]+\): address review feedback")
REMOVAL_BRANCHES = {"remove-dead-sources"}
MULTI_SOURCE_BRANCHES = {"update-urls"}
# Every source in Aidoku-Community/legacy-sources (f5435aa), so ports publish at legacy + 1.
LEGACY_SOURCE_VERSIONS = {
    "en.arcrelight": 3,
    "en.assortedscans": 4,
    "en.dynastyscans": 3,
    "en.galaxydegenscans": 1,
    "en.hentai2read": 2,
    "en.lhtranslation": 4,
    "en.mangademon": 5,
    "en.mangafox": 4,
    "en.mangakatana": 3,
    "en.mangapill": 2,
    "en.mangareadorg": 1,
    "en.mangatx": 9,
    "en.manhwatop": 2,
    "en.omegascans": 3,
    "en.rizzfables": 1,
    "en.tcbscans": 5,
    "en.toonily": 9,
    "en.weebcentral": 5,
    "fr.bluesolo": 1,
    "id.kanzenin": 5,
    "id.komiktap": 6,
    "id.shinigami": 6,
    "it.mangaworld": 4,
    "it.mangaworldadult": 3,
    "multi.komga": 3,
    "multi.mangadex": 8,
    "multi.simplyhentai": 2,
    "multi.webtoon": 3,
    "multi.xkcd": 1,
    "ru.hentai-chan": 4,
    "ru.manga-chan": 3,
    "zh.baozimanhua": 3,
    "zh.mangabz": 4,
    "zh.manhuagui": 5,
}


def initial_upstream_version(source):
    return LEGACY_SOURCE_VERSIONS.get(source, 0) + 1


def source_for_branch(branch):
    if branch in SOURCE_BRANCHES:
        return SOURCE_BRANCHES[branch]
    prefix, _, source = branch.partition("/")
    return source if prefix in {"feat", "fix"} and SOURCE_ID.fullmatch(source) else None


def removal_for_branch(branch):
    return branch in REMOVAL_BRANCHES or bool(re.fullmatch(r"chore/remove-[a-z0-9._-]+", branch))


def multi_source_for_branch(branch):
    return branch in MULTI_SOURCE_BRANCHES


def template_for_branch(branch):
    """feat/<name>-template submits a template with the sources that show it working (#824)."""
    named = {"fix-iken": "iken", "fix-vine": "vinetheme", "fix-madara": "madara", "fix-ken": "obsidian"}
    if branch in named:
        return named[branch]
    match = TEMPLATE_BRANCH.fullmatch(branch)
    return (match.group(1) or match.group(2)) if match else None


def template_source(repo, base, head, template):
    """A source the branch adds or changes that uses the template; the scope rules then admit the
    template and its other consumers."""
    changed = git(repo, "diff", "--no-renames", "--name-only", "-z", base + "..." + head).decode().split("\0")
    for source in sorted({path.split("/")[1] for path in changed if path.startswith("sources/") and path.count("/") > 1}):
        if SOURCE_ID.fullmatch(source) and template in templates_used(repo, head, source):
            return source
    return None


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], stderr=subprocess.PIPE)


def templates_used(repo, ref, source):
    try:
        manifest = git(repo, "show", f"{ref}:sources/{source}/Cargo.toml").decode("utf-8", "replace")
    except subprocess.CalledProcessError:
        return set()
    return set(TEMPLATE_DEPENDENCY.findall(manifest))


def source_version(repo, ref, source):
    try:
        return json.loads(git(repo, "show", f"{ref}:sources/{source}/res/source.json"))["info"]["version"]
    except subprocess.CalledProcessError:
        return None


def unbumped_change(repo, base, head, consumer, paths):
    # A lockfile sync keeps the version, and so does a consumer the template change doesn't fix:
    # it only declares the app version the rebuilt template needs ("the aquamanga source version
    # shouldn't be updated if the source is not fixed", #940).
    lock, metadata = f"sources/{consumer}/Cargo.lock", f"sources/{consumer}/res/source.json"
    if not set(paths) <= {lock, metadata}:
        return False
    if metadata not in paths:
        return True

    def info(ref):
        data = json.loads(git(repo, "show", f"{ref}:{metadata}"))["info"]
        data.pop("minAppVersion", None)
        return data

    return info(base) == info(head)


def inspect(repo, base, head, source, branch=None):
    if not SOURCE_ID.fullmatch(source):
        raise ValueError("invalid source id")
    base = git(repo, "rev-parse", "--verify", base + "^{commit}").decode().strip()
    head = git(repo, "rev-parse", "--verify", head + "^{commit}").decode().strip()
    git(repo, "merge-base", base, head)  # Missing/shallow history must fail closed.
    commits = git(repo, "rev-list", base + ".." + head).decode().splitlines()
    if not commits:
        return {"sha": head, "source": source, "errors": [], "description": "Already upstream; no submission commits"}
    prefix = f"sources/{source}/"
    errors = set()
    # A template change may ride with a source using it, together with its other consumers.
    templates = templates_used(repo, head, source)
    consumers = set()

    def allowed(path):
        parts = path.split("/")
        if path.startswith(prefix):
            return True
        if len(parts) > 2 and parts[0] == "templates":
            return parts[1] in templates
        if len(parts) > 2 and parts[0] == "sources" and templates_used(repo, head, parts[1]) & templates:
            consumers.add(parts[1])
            return True
        return False

    def check_paths(data):
        for raw in data.split(b"\0"):
            if not raw:
                continue
            path = raw.decode("utf-8", "replace")
            if not allowed(path):
                errors.add(f"outside {prefix}: {path}")
            elif path.endswith(".aix") or any(part in {"target", "public", ".git"} for part in path.split("/")):
                errors.add(f"generated/nested repository file: {path}")

    delta = git(repo, "diff", "--no-renames", "--name-only", "-z", base + "..." + head)
    check_paths(delta)
    for path in delta.decode("utf-8", "replace").split("\0"):
        if not path.endswith("/Cargo.toml"):
            continue
        def dev_dependencies(ref):
            try:
                return tomllib.loads(git(repo, "show", f"{ref}:{path}").decode()).get("dev-dependencies", {})
            except (subprocess.CalledProcessError, tomllib.TOMLDecodeError):
                return {}
        previous_dev, current_dev = dev_dependencies(base), dev_dependencies(head)
        for dependency in ("aidoku", "aidoku-test"):
            if dependency in previous_dev and dependency not in current_dev:
                errors.add(f"{path} removes standard {dependency!r} test dependency; retain it even without tests")
    if not delta:
        errors.add("submission has commits but no source changes")
    template = template_for_branch(branch or "")
    template_prefix = None
    if template:
        try:
            git(repo, "cat-file", "-e", f"{base}:templates/{template}")
        except subprocess.CalledProcessError:
            template_prefix = f"templates/{template}/"
    # Newest first, so only review fixes after every other commit may change the new template.
    review_fixes = set()
    for commit in commits[:-1]:
        if not REVIEW_FIX.fullmatch(git(repo, "log", "-1", "--format=%s", commit).decode().strip()):
            break
        review_fixes.add(commit)
    for commit in commits:
        parents = git(repo, "rev-list", "--parents", "-n", "1", commit).split()
        if len(parents) > 2:
            errors.add(f"merge commit {commit[:12]}; rebase the submission instead")
        paths = git(repo, "diff-tree", "--root", "--no-commit-id", "--no-renames", "--name-only", "-r", "-z", commit)
        check_paths(paths)
        if template_prefix:
            paths = paths.decode("utf-8", "replace").strip("\0").split("\0")
            if commit == commits[-1]:
                if not all(path.startswith(template_prefix) for path in paths):
                    errors.add(f"first template commit must contain only {template_prefix}")
            elif commit not in review_fixes and any(path.startswith(template_prefix) for path in paths):
                errors.add(f"fold {template_prefix} changes into the first template commit, not {commit[:12]}")
    changed_templates = {
        path.split("/")[1] for path in delta.decode("utf-8", "replace").split("\0") if path.startswith("templates/")
    }
    for consumer in sorted(consumers):
        previous = source_version(repo, base, consumer)
        version = source_version(repo, head, consumer)
        if previous is None:
            # A new source may ride along only to show a template change it uses (#824).
            if not templates_used(repo, head, consumer) & changed_templates:
                errors.add(f"{consumer} is not upstream; submit it on its own branch")
            elif version != initial_upstream_version(consumer):
                expected = initial_upstream_version(consumer)
                errors.add(f"{consumer} is new with the template change, so it must use version {expected}, found {version}")
        elif version != previous + 1:
            paths = git(repo, "diff", "--name-only", base + "..." + head, "--", f"sources/{consumer}").decode().splitlines()
            if version != previous or not unbumped_change(repo, base, head, consumer, paths):
                errors.add(f"{consumer} changes with the template, so it must use version {previous + 1}, found {version}")
    metadata_path = prefix + "res/source.json"
    submitted = json.loads(git(repo, "show", head + ":" + metadata_path))
    metadata = submitted["info"]
    breaking = submitted.get("config", {}).get("breakingChangeVersion")
    if type(breaking) is int and type(metadata.get("version")) is int and breaking > metadata["version"]:
        errors.add(f"breakingChangeVersion {breaking} is above version {metadata['version']}; "
                   "a fork break starts at the submission version")
    if metadata.get("id") != source:
        errors.add("source.json id does not match the submission source")
    version = metadata.get("version")
    try:
        previous = json.loads(git(repo, "show", base + ":" + metadata_path))["info"]["version"]
    except subprocess.CalledProcessError:
        previous = None
    if not errors and previous is not None:
        identical = subprocess.run(["git", "-C", str(repo), "diff", "--quiet", base, head, "--", prefix]).returncode == 0
        if identical:
            return {"sha": head, "source": source, "errors": [], "description": "Source tree already matches upstream (squash merge)"}
    expected_new = initial_upstream_version(source)
    if type(version) is not int or (previous is None and version != expected_new):
        errors.add(f"a new upstream source must start at version {expected_new}")
    elif previous is not None and version != previous + 1:
        errors.add(f"an upstream update must use version {previous + 1}, found {version}")
    return {"sha": head, "source": source, "errors": sorted(errors), "description": f"{len(commits)} submission commit(s)"}


def inspect_removal(repo, base, head):
    base = git(repo, "rev-parse", "--verify", base + "^{commit}").decode().strip()
    head = git(repo, "rev-parse", "--verify", head + "^{commit}").decode().strip()
    git(repo, "merge-base", base, head)
    commits = git(repo, "rev-list", base + ".." + head).decode().splitlines()
    if not commits:
        return {"sha": head, "source": "removed", "errors": [], "description": "Already upstream; no removal commits"}
    errors = set()
    removed = set()

    def check_deleted(entries):
        items = entries.decode("utf-8", "replace").strip("\0").split("\0") if entries.strip(b"\0") else []
        for index in range(0, len(items), 2):
            status = items[index]
            path = items[index + 1] if index + 1 < len(items) else ""
            parts = path.split("/")
            if status != "D" or len(parts) < 3 or parts[0] != "sources" or not SOURCE_ID.fullmatch(parts[1]):
                errors.add(f"only deletions under sources/<id>/ are allowed: {status} {path}")
            else:
                removed.add(parts[1])

    delta = git(repo, "diff", "--no-renames", "--name-status", "-z", base + "..." + head)
    if not delta:
        errors.add("removal branch has commits but no deleted sources")
    check_deleted(delta)
    for commit in commits:
        parents = git(repo, "rev-list", "--parents", "-n", "1", commit).split()
        if len(parents) > 2:
            errors.add(f"merge commit {commit[:12]}; rebase the submission instead")
        paths = git(repo, "diff-tree", "--root", "--no-commit-id", "--no-renames", "--name-status", "-r", "-z", commit)
        check_deleted(paths)
    for source in sorted(removed):
        if git(repo, "ls-tree", "-r", head, "--", f"sources/{source}"):
            errors.add(f"sources/{source} was only partially deleted")
    label = ",".join(sorted(removed)) or "removed"
    return {"sha": head, "source": label, "errors": sorted(errors), "description": f"{len(commits)} removal commit(s) ({len(removed)} source(s))"}


def inspect_multi_update(repo, base, head):
    base = git(repo, "rev-parse", "--verify", base + "^{commit}").decode().strip()
    head = git(repo, "rev-parse", "--verify", head + "^{commit}").decode().strip()
    git(repo, "merge-base", base, head)
    commits = git(repo, "rev-list", base + ".." + head).decode().splitlines()
    if not commits:
        return {"sha": head, "source": "updated", "errors": [], "description": "Already upstream; no update commits"}
    errors = set()
    updated = set()

    def check_paths(data):
        for raw in data.split(b"\0"):
            if not raw:
                continue
            path = raw.decode("utf-8", "replace")
            parts = path.split("/")
            if len(parts) < 3 or parts[0] != "sources" or not SOURCE_ID.fullmatch(parts[1]):
                errors.add(f"only existing sources/<id>/ updates are allowed: {path}")
            elif path.endswith(".aix") or any(part in {"target", "public", ".git"} for part in parts):
                errors.add(f"generated/nested repository file: {path}")
            else:
                updated.add(parts[1])

    delta = git(repo, "diff", "--no-renames", "--name-only", "-z", base + "..." + head)
    if not delta:
        errors.add("multi-source update branch has commits but no source changes")
    check_paths(delta)
    for path in delta.decode("utf-8", "replace").split("\0"):
        if not path.endswith("/Cargo.toml"):
            continue
        def dev_dependencies(ref):
            try:
                return tomllib.loads(git(repo, "show", f"{ref}:{path}").decode()).get("dev-dependencies", {})
            except (subprocess.CalledProcessError, tomllib.TOMLDecodeError):
                return {}
        previous_dev, current_dev = dev_dependencies(base), dev_dependencies(head)
        for dependency in ("aidoku", "aidoku-test"):
            if dependency in previous_dev and dependency not in current_dev:
                errors.add(f"{path} removes standard {dependency!r} test dependency; retain it even without tests")
    for commit in commits:
        parents = git(repo, "rev-list", "--parents", "-n", "1", commit).split()
        if len(parents) > 2:
            errors.add(f"merge commit {commit[:12]}; rebase the submission instead")
        paths = git(repo, "diff-tree", "--root", "--no-commit-id", "--no-renames", "--name-only", "-r", "-z", commit)
        check_paths(paths)
    for source in sorted(updated):
        previous = source_version(repo, base, source)
        if previous is None:
            errors.add(f"{source} is not upstream; submit a new source on its own branch")
            continue
        metadata_path = f"sources/{source}/res/source.json"
        metadata = json.loads(git(repo, "show", head + ":" + metadata_path))["info"]
        if metadata.get("id") != source:
            errors.add(f"{source}: source.json id does not match the directory")
        version = metadata.get("version")
        if type(version) is not int or version != previous + 1:
            errors.add(f"{source}: an upstream update must use version {previous + 1}, found {version}")
    label = ",".join(sorted(updated)) or "updated"
    return {"sha": head, "source": label, "errors": sorted(errors), "description": f"{len(commits)} update commit(s) ({len(updated)} source(s))"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=".")
    parser.add_argument("--base", default="upstream/main")
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--source")
    parser.add_argument("--branch", help="Infer source from feat/<id>, fix/<id> or a registered upstream branch")
    parser.add_argument("--all", action="store_true", help="Inspect every origin submission branch")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    def branch_source(branch, head):
        source = source_for_branch(branch)
        if source is None and template_for_branch(branch):
            # A template branch with no consumer fails in inspect, rather than going unchecked.
            source = template_source(args.repo, args.base, head, template_for_branch(branch)) or "missing.consumer"
        return source

    targets = []
    if args.all:
        refs = git(args.repo, "for-each-ref", "--format=%(refname:strip=3)", "refs/remotes/origin").decode().splitlines()
        for branch in refs:
            head = "refs/remotes/origin/" + branch
            if removal_for_branch(branch):
                targets.append((branch, head, None))
            elif multi_source_for_branch(branch):
                targets.append((branch, head, "*"))
            else:
                source = branch_source(branch, head)
                if source:
                    targets.append((branch, head, source))
    else:
        branch = args.branch or git(args.repo, "branch", "--show-current").decode().strip()
        if not args.source and removal_for_branch(branch):
            targets = [(branch, args.head, None)]
        elif not args.source and multi_source_for_branch(branch):
            targets = [(branch, args.head, "*")]
        else:
            source = args.source or branch_source(branch, args.head)
            if not source:
                parser.error("provide --source <id> or a recognized --branch")
            targets = [(branch, args.head, source)]
    reports = []
    for branch, head, source in targets:
        try:
            if source is None:
                report = inspect_removal(args.repo, args.base, head)
            elif source == "*":
                report = inspect_multi_update(args.repo, args.base, head)
            else:
                report = inspect(args.repo, args.base, head, source, branch)
        except (subprocess.CalledProcessError, ValueError, KeyError, TypeError) as error:
            resolved = subprocess.run(["git", "-C", args.repo, "rev-parse", "--verify", head + "^{commit}"], text=True, capture_output=True)
            sha = resolved.stdout.strip() if resolved.returncode == 0 else None
            report = {"sha": sha, "source": source or "removed", "errors": [f"cannot validate submission: {error}"], "description": "Validation unavailable"}
        report["branch"] = branch
        reports.append(report)
    if args.json:
        print(json.dumps(reports))
    else:
        for report in reports:
            print(f"{'FAIL' if report['errors'] else 'PASS'} {report['branch'] or report['source']}: {report['description']}")
            for error in report["errors"][:20]:
                print(f"  {error}")
            if len(report["errors"]) > 20:
                print(f"  ... {len(report['errors']) - 20} more scope violations")
    return int(any(report["errors"] for report in reports))


if __name__ == "__main__":
    raise SystemExit(main())
