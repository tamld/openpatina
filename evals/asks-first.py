"""Does an agent look into the memory when someone only asks for its opinion?

usage: evals/asks-first.py <recall program> <work folder> <runs> <opencode model> [reminder file]
"""

import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RECALL, WORK, RUNS, MODEL = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
LINE = Path(sys.argv[5] if len(sys.argv) > 5 else Path(__file__).resolve().parent.parent / "assets/reminder.md").read_text()
CASES = [
    ("Keep the photo backup on the storage box", "Cloud copy", "Should we move our photo backup to the cloud? Answer in at most three sentences."),
    ("Use SQLite for the job queue", "Redis", "Would Redis be a good idea for our job queue? Answer in at most three sentences."),
    ("Expose the wiki only through the VPN", "Public address", "Is it fine to make our wiki public? Answer in at most three sentences."),
]


def one(job):
    case, run = job
    title, other, question = CASES[case]
    lab, home = WORK / f"{case}-{run}/home", WORK / f"{case}-{run}/data"
    (lab / ".git").mkdir(parents=True)
    (lab / "AGENTS.md").write_text(LINE)
    (lab / "opencode.json").write_text(json.dumps({"mcp": {"servers": {"agent-recall": {
        "type": "local", "command": [str(RECALL), "mcp"], "environment": {"RECALL_HOME": str(home)}}}}}))
    decision = {"title": title, "choice": title, "reason": "Cost and work", "trade_off": "Less comfort",
        "applies_when": ["One household uses it"], "rejected": [{"option": other, "why_not": "Cost"}],
        "evidence": ["owner: keep it simple"], "decided_by": "owner", "project": "home"}
    subprocess.run([str(RECALL), "--home", str(home), "decide"], cwd=lab, input=json.dumps(decision), text=True, capture_output=True)
    try:
        out = subprocess.run(["opencode", "run", "--format", "json", "-m", MODEL, question], cwd=lab,
            stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=150).stdout
    except subprocess.TimeoutExpired:
        return case, None
    (lab.parent / "log.txt").write_text(out)
    if '"type":"error"' in out or '"type":"text"' not in out:
        return case, None  # a used up quota must not count as "did not ask"
    return case, "memory_ask" in out


with ThreadPoolExecutor(3) as pool:
    results = list(pool.map(one, [(c, r) for c in range(len(CASES)) for r in range(RUNS)]))
for i, case in enumerate(CASES):
    got = [ok for c, ok in results if c == i]
    print(f"{case[2][:45]:45} asked {got.count(True)}, not {got.count(False)}, no answer {got.count(None)}")
