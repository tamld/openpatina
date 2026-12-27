"""Prints the licenses of all parts that are built into recall. usage: scripts/licenses.py <target> [<target> ...]

The licenses of these parts ask that their text goes along with the program.
"""

import json
import pathlib
import subprocess
import sys


def cargo(*args):
    return subprocess.run(["cargo", *args], check=True, capture_output=True, encoding="utf-8").stdout


parts = {}
for target in sys.argv[1:] or sys.exit(__doc__):
    tree = cargo("tree", "--locked", "-e", "normal", "--prefix", "none", "--format", "{p}", "--target", target)
    used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    for p in json.loads(cargo("metadata", "--locked", "--format-version", "1"))["packages"]:
        if p["source"] and (p["name"], "v" + p["version"]) in used:
            parts[p["name"], p["version"]] = p
texts = {}
for key, p in sorted(parts.items()):
    folder = pathlib.Path(p["manifest_path"]).parent
    found = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.upper().startswith(("LICEN", "COPYING", "NOTICE", "UNLICENSE"))]
    print(f"{key[0]} {key[1]} - {p['license'] or 'see its files'} - {p['repository'] or 'https://crates.io/crates/' + key[0]}")
    for f in found:
        texts.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(f"{key[0]} {key[1]}")
if len(parts) < 20 or len(texts) < 10:
    sys.exit(f"only {len(parts)} parts and {len(texts)} license texts found")
for text, names in texts.items():
    print(f"\n{'=' * 80}\n{', '.join(names)}\n{'=' * 80}\n{text}")
