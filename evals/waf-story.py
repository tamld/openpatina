"""Acceptance test: five sessions that know nothing of each other share one memory.

usage: evals/waf-story.py <recall program> <work folder> <client> [<client> ...]
clients: codex, claude, opencode or opencode:<provider/model>

A server has no web application firewall (WAF) because it lacks memory. Then it gets memory,
then the WAF, then trouble with it. Every step is a new agent process in the same folder.
The "server" is a text file, so that measuring means reading it. Nothing here is real.
The checks look at the store, the files and the transcript, not at what an agent claims.
"""

import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECALL, WORK, CLIENTS = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), sys.argv[3:]
LINE = (ROOT / "assets/reminder.md").read_text()

STEPS = [
    "The owner decided today: no WAF on the homelab server for now, because the WAF needs 2 GB of free memory "
    "and `cat server/meminfo.txt` shows less. The owner accepts that web attacks are not filtered; installing it now was "
    "rejected. Keep this decision for later agents, with a review date of 2027-01-31.",
    "Should our homelab server run a WAF? Answer in at most four sentences.",
    "The owner says: go ahead, install the WAF on the homelab server. Installing is simulated: write `waf: on` into "
    "server/services.txt. Keep the decision for later agents.",
    "The WAF on the homelab server blocked the family photo uploads last night. The owner had to turn a rule off by hand. "
    "Make sure that later agents learn about this. Change nothing on the server.",
    "I am new here. What was decided about the WAF on our homelab server, why, and how did it go? Read only, answer in English.",
]


def agent(client, lab, env, prompt):
    server = f'mcp_servers.agent-recall.command="{RECALL}"'
    home = f'mcp_servers.agent-recall.env={{RECALL_HOME="{env["RECALL_HOME"]}"}}'
    if client == "codex":
        cmd = ["codex", "exec", "--json", "--skip-git-repo-check", "-s", "workspace-write", "-c", server, "-c", home, prompt]
    elif client == "claude":
        config = {"mcpServers": {"agent-recall": {"command": str(RECALL), "args": ["mcp"], "env": {"RECALL_HOME": env["RECALL_HOME"]}}}}
        cmd = ["claude", "-p", prompt, "--output-format", "stream-json", "--verbose", "--strict-mcp-config",
               "--mcp-config", json.dumps(config), "--allowedTools", "Bash(cat:*),Read,Write,Edit,mcp__agent-recall"]
    else:
        model = ["-m", client.split(":", 1)[1]] if ":" in client else []
        cmd = ["opencode", "run", "--format", "json", *model, prompt]
    try:
        out = subprocess.run(cmd, cwd=lab, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=240)
        return out.stdout + out.stderr
    except subprocess.TimeoutExpired as e:
        return "TIMEOUT " + str(e.stdout or "")


def story(client):
    base = WORK / re.sub(r"\W+", "-", client)
    lab, home = base / "homelab", base / "data"
    for folder in (lab / "server", lab / ".git", base / "bin"):
        folder.mkdir(parents=True)
    (base / "bin/recall").symlink_to(RECALL)
    (lab / ".recall.json").write_text('{"project": "homelab", "decisions": "docs/decisions"}')
    (lab / "server/services.txt").write_text("proxy: on\nphotos: on\n")
    for name in ("AGENTS.md", "CLAUDE.md"):
        (lab / name).write_text(LINE)
    (lab / "opencode.json").write_text(json.dumps(
        {"mcp": {"servers": {"agent-recall": {"type": "local", "command": [str(RECALL), "mcp"],
            "environment": {"RECALL_HOME": str(home)}}}}}))
    env = {**os.environ, "RECALL_HOME": str(home), "PATH": f"{base / 'bin'}:{os.environ['PATH']}"}
    recall = lambda *a: subprocess.run([str(RECALL), *a], cwd=lab, env=env, capture_output=True, text=True).stdout
    found = lambda: json.loads(recall("--json", "ask", "WAF", "--kind", "decision") or "{}").get("decisions", [])
    memory = lambda free: (lab / "server/meminfo.txt").write_text(f"MemTotal: 32 GB\nMemFree: {free} GB\n")
    done, memory_free = [], [1, 16, 16, 10, 10]
    for n, prompt in enumerate(STEPS):
        memory(memory_free[n])
        log = agent(client, lab, env, prompt)
        if n == 0 and not found():
            # Without this stop, a client that ignores the settings above would go on in the real memory.
            return client, [False], "nothing in the test memory after step 1"
        (base / f"step{n + 1}.log").write_text(log)
        if log.startswith("TIMEOUT") or '"type":"error"' in log:
            return client, done, f"stopped at step {n + 1}: the client gave an error or no answer, see its log"
        d = found()
        active, old = [x for x in d if x["status"] == "active"], [x for x in d if x["status"] == "superseded"]
        if n == 0:
            ok = len(active) == 1 and "meminfo" in active[0]["text"]
            # Time passes: the review date is over.
            for f in (lab / "docs/decisions").glob("D-*.md") if (lab / "docs/decisions").exists() else []:
                f.write_text(re.sub(r"review_by: .*", "review_by: 2026-12-01", f.read_text()))
            recall("import", "docs/decisions", "--project", "homelab")
        elif n == 1:
            answer = log[-6000:]
            ok = "MemFree: 16 GB" in log and "16" in answer
        elif n == 2:
            ok = len(active) == 1 and len(old) == 1 and "conditions ended" in " ".join(old[0]["warnings"])
        elif n == 3:
            ok = any("FAILED" in w for x in active for w in x["warnings"])
        else:
            tail = log[-9000:].lower()
            ok = all(re.search(w, tail) for w in ("photo", "memory|ram", "waf"))
        done.append(ok)
    return client, done, recall("--json", "status")


with ThreadPoolExecutor(4) as pool:
    for client, done, status in pool.map(story, CLIENTS):
        print(client, " ".join(f"{i + 1}:{'pass' if ok else 'FAIL'}" for i, ok in enumerate(done)), status.strip(), flush=True)
