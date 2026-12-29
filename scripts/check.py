"""Rules of this repository that no ready-made tool knows. Called by scripts/check.sh."""

import pathlib
import re
import subprocess
import sys

import names

ROOT = pathlib.Path(__file__).resolve().parent.parent
LONG = {"Cargo.lock", "assets/mcp-tools.json"}
# Word rules are about letters of other languages, so these two contain some.
OTHER_LETTERS = {"src/words.rs", "tests/memory.rs"}
# Assembled, so that this file does not find itself.
HOME = re.compile("/(?:Users|home)" + r"/(?!runner\b|you\b|me\b)[A-Za-z][\w.-]*")
problems = []


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def anchors(text):
    heads = re.findall(r"^#+ (.+)$", text, re.M)
    return {re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-") for h in heads}


def links(name, text):
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    for link in re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|srcset|href)="([^"]+)"', text):
        if re.match(r"[a-z]+:", link):
            continue
        path, _, anchor = link.partition("#")
        target = (ROOT / name).parent / path if path else ROOT / name
        if not target.exists():
            problems.append(f"{name}: link to nothing: {link}")
        elif anchor and target.suffix == ".md" and anchor not in anchors(target.read_text(encoding="utf-8")):
            problems.append(f"{name}: no such heading: {link}")


# From Git, because the file system of Windows has no such mode.
executable = {line.split("\t")[1] for line in git("ls-files", "-s", "scripts").splitlines() if line.startswith("100755")}
for name in git("ls-files", "--cached", "--others", "--exclude-standard").splitlines():
    if not (ROOT / name).is_file():
        continue
    text = (ROOT / name).read_text(encoding="utf-8")
    lines = text.count("\n")
    if lines > 200 and name not in LONG:
        problems.append(f"{name}: {lines} lines, at most 200")
    if name not in OTHER_LETTERS and (odd := {c for c in text if c.isalpha() and not c.isascii()}):
        problems.append(f"{name}: letters that English does not have: {''.join(sorted(odd))}")
    if found := HOME.search(text):
        problems.append(f"{name}: path of a person: {found[0]}")
    if name.endswith(".md"):
        links(name, text)
    if name.startswith("scripts/") and name.endswith(".sh") and name not in executable:
        problems.append(f"{name}: not executable")

version = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(), re.M)[1]
locked = re.search(r'name = "openpatina"\nversion = "(.+)"', (ROOT / "Cargo.lock").read_text())[1]
logged = re.search(r"^## (\S+) - \d{4}-\d\d-\d\d$", (ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), re.M)[1]
if not version == locked == logged:
    problems.append(f"version: Cargo.toml {version}, Cargo.lock {locked}, first entry of CHANGELOG.md {logged}")
problems += names.problems(ROOT, git)

pictures = ROOT / "docs/images"
before = {p.name: p.read_bytes() for p in pictures.iterdir()}
subprocess.run([sys.executable, ROOT / "scripts/images.py"], check=True, capture_output=True)
for name in sorted({p.name for p in pictures.iterdir()} | set(before)):
    now = (pictures / name).read_bytes() if (pictures / name).exists() else None
    if now != before.get(name):
        problems.append(f"docs/images/{name}: differs from what scripts/images.py draws (now drawn again)")

print("\n".join(problems) or "rules of the repository: ok")
sys.exit(bool(problems))
