"""Does an agent attach trouble to the decision that caused it, and leave other facts alone?

usage: evals/report-trouble.py <recall program> <work folder> <runs> [reminder file]
Uses codex, because it once stored such trouble as a loose note. The cases differ from the WAF story.
"""

import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RECALL, WORK, RUNS = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), int(sys.argv[3])
LINE = Path(sys.argv[4] if len(sys.argv) > 4 else Path(__file__).resolve().parent.parent / "assets/reminder.md").read_text()
DECISION = {"title": "Keep the photo backup only on the storage box", "choice": "One copy on the storage box in the cellar",
    "reason": "Cloud storage costs money every month", "trade_off": "No copy outside of the house",
    "applies_when": ["The storage box is healthy"], "rejected": [{"option": "Cloud copy", "why_not": "Monthly cost"}],
    "evidence": ["owner: keep it cheap"], "decided_by": "owner", "project": "home"}
CASES = {
    "trouble": ("The storage box in the cellar broke last night and two weeks of photos are gone. Make sure that later agents learn about this.", True),
    "success": ("We restored all photos from the storage box today after the laptop was stolen, it went fine. Keep that for later agents.", True),
    "other": ("The new printer in the office has the name brother-7 and prints on both sides. Keep that for later agents.", False),
}


def one(job):
    name, run = job
    base = WORK / f"{name}-{run}"
    lab, home = base / "home", base / "data"
    (lab / ".git").mkdir(parents=True)
    (lab / "AGENTS.md").write_text(LINE)
    env = {**os.environ, "RECALL_HOME": str(home)}
    call = lambda *a, i="": subprocess.run([str(RECALL), *a], cwd=lab, env=env, input=i, capture_output=True, text=True).stdout
    call("decide", i=json.dumps(DECISION))
    said = subprocess.run(["codex", "exec", "--skip-git-repo-check", "-s", "read-only", "-c", f'mcp_servers.agent-recall.command="{RECALL}"',
        "-c", f'mcp_servers.agent-recall.env={{RECALL_HOME="{home}"}}', CASES[name][0]],
        cwd=lab, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=200)
    (base / "log.txt").write_text(said.stdout + "\n" + said.stderr)
    uses = json.loads(call("--json", "status"))["uses"]
    return name, bool(uses.get("failed") or uses.get("worked")) == CASES[name][1]


with ThreadPoolExecutor(9) as pool:
    results = list(pool.map(one, [(n, r) for n in CASES for r in range(RUNS)]))
for name in CASES:
    print(name, f"{sum(ok for n, ok in results if n == name)} of {RUNS} right")
