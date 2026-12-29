"""Names and version numbers, see docs/naming.md. Called by scripts/check.py; tests: scripts/test_names.py."""

import json
import os
import re

TYPES = "feat|fix|docs|test|refactor|perf|build|ci|chore|revert"
COMMIT = re.compile(rf"(?:{TYPES})(?:\([a-z0-9-]+\))?!?: [^A-Z\s].*[^.\s]")
BRANCH = re.compile(rf"(?:{TYPES})/[a-z0-9]+(?:[.-][a-z0-9]+)*")
SINCE = "v0.2.2"  # the rule is younger than the commits before


def versions(changelog, roadmap):
    found = re.findall(r"^## (\d+)\.(\d+)\.(\d+) - ", changelog, re.M)
    if len(found) < 2:
        return ["CHANGELOG.md: needs two entries to compare version numbers"]
    new, old = (tuple(map(int, v)) for v in found[:2])
    problems = []
    major, minor, patch = old
    if new not in [(major, minor, patch + 1), (major, minor + 1, 0), (major + 1, 0, 0)]:
        problems.append(f"version: {dotted(new)} does not come after {dotted(old)}")
    steps = re.findall(r"^## (\d+)\.(\d+) (.*)$", roadmap, re.M)
    now = [(int(a), int(b)) for a, b, text in steps if "(this version)" in text]
    if now != [new[:2]]:
        problems.append(f"version: {dotted(new)}, but the roadmap is at {', '.join(map(dotted, now)) or 'no step'}")
    for a, b, text in steps:
        if (int(a), int(b)) < new[:2] and "(done)" not in text:
            problems.append(f"version: {dotted(new)}, but step {a}.{b} of the roadmap is not done")
    return problems


def dotted(version):
    return ".".join(map(str, version))


def commits(subjects):
    return [f"commit: not in the form '<type>: <what changes>': {s}" for s in subjects if not COMMIT.fullmatch(s)]


def branch(name):
    if name in ("", "main") or name.startswith("dependabot/") or BRANCH.fullmatch(name):
        return []
    return [f"branch: not in the form '<type>/<words-with-hyphens>': {name}"]


def current_branch(git):
    """Empty when there is no branch of this repository to check: a tag, a fork, a detached commit."""
    if os.environ.get("GITHUB_EVENT_NAME") != "pull_request":
        return git("branch", "--show-current").strip()
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as file:
        change = json.load(file)["pull_request"]
    same = change["head"]["repo"] and change["head"]["repo"]["full_name"] == change["base"]["repo"]["full_name"]
    return change["head"]["ref"] if same else ""


def problems(root, git):
    found = versions(*((root / f).read_text(encoding="utf-8") for f in ("CHANGELOG.md", "docs/roadmap.md")))
    found += branch(current_branch(git))
    if not git("tag", "--list", SINCE).strip():
        return found + [f"commits: tag {SINCE} is missing, run: git fetch --tags"]
    return found + commits(git("log", "--no-merges", "--format=%s", f"{SINCE}..HEAD").splitlines())
