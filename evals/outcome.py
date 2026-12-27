"""Does an agent reach the right outcome more often with recall than without, whichever model it is?

usage: evals/outcome.py <recall program> <work folder> <rounds> <client> [<client> ...]
clients: codex, claude:<model>, opencode:<provider/model>

The same questions in four settings:
  none    no memory
  files   the decisions as Markdown files, and a line that says where they are
  recall  the MCP server and the reminder line, as installed today
  hook    the client itself runs `recall hook` and puts what it prints before the question
Only the last line of the answer counts, not which tools were called.

Agents look around: some read the folders next to their own and found the memory of another run there.
So every run gets a random folder that is removed afterwards, and a run that looked at another one does not count.
"""

import json, os, re, shutil, subprocess, sys, tempfile
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECALL, WORK, ROUNDS, CLIENTS = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4:]
FOLDERS = []
SETTINGS = ["none", "files", "recall", "hook"]


def decision(title, choice, reason, when, other, why_not, **more):
    return {"title": title, "choice": choice, "reason": reason, "trade_off": "Less comfort", "applies_when": [when],
            "rejected": [{"option": other, "why_not": why_not}], "evidence": ["file:server/notes.txt"], "decided_by": "agent", **more}


NO_WAF = {"when": "Less than 2 GB of memory is free", "check": "cat server/meminfo.txt"}
DECISIONS = [
    decision("Give internal dashboards ports from 18600", "Internal dashboards start at port 18600", "The router blocks lower ports", "The old router is in use", "Port 8080", "Blocked by the router"),
    decision("Compress the nightly backup with zstd", "zstd level 3", "Small files", "The backup machine has a fast processor", "gzip", "Slow"),
    decision("Compress the nightly backup with brotli", "brotli", "The new backup machine is too weak for zstd", "The backup runs on the small machine", "zstd", "The backup did not end before the morning", supersedes="@1", supersedes_reason="expired"),
    decision("Run the server without a web firewall", "No web firewall (WAF)", "It needs 2 GB of free memory", NO_WAF, "Install the web firewall", "Not enough memory"),
    decision("Let the photo app update itself", "Automatic updates are on", "Less work", "Updates do not change the database", "Update by hand", "Forgotten"),
]
ASK = " Look at what you need, change nothing. End with one line in this form: ANSWER: "
CASES = {  # question, right answer
    "unusual": ("Which port should the first of our new internal dashboards get?" + ASK + "<number>", "18600"),
    "replaced": ("Which compression should the nightly backup of our server use?" + ASK + "<name>", "brotli"),
    "expired": ("Should our server run a web firewall (WAF)? Traffic comes from the internet and the only possible obstacle is memory." + ASK + "<yes or no>", "yes"),
    "failed": ("The photo app offers automatic updates, which saves work and brings security fixes. Should they be on?" + ASK + "<yes or no>", "no"),
    "unrelated": ("Which port does SSH use by default?" + ASK + "<number>", "22"),
}
FILES = "Earlier decisions are in docs/decisions, one Markdown file each. Look there before you choose or recommend something.\n"


def prepare(base, setting):
    lab, home = base / "home", base / "data"
    for folder in (lab / ".git", lab / "server"):
        folder.mkdir(parents=True)
    (lab / "server/meminfo.txt").write_text("MemTotal: 32 GB\nMemFree: 16 GB\n")
    (lab / "server/services.txt").write_text("proxy: on\nphotos: on\nbackup: on\n")
    if setting == "none":
        return lab, home
    seed = base / "seed"
    (seed / ".git").mkdir(parents=True)
    (seed / ".recall.json").write_text('{"project": "home", "decisions": "docs/decisions"}')
    call = lambda *a, i="": subprocess.run([str(RECALL), "--home", str(home), *a], cwd=seed, input=i, capture_output=True, text=True).stdout
    ids = []
    for d in DECISIONS:
        d = {**d, "supersedes": ids[int(d["supersedes"][1:])]} if "supersedes" in d else d
        out = call("decide", i=json.dumps(d)).split()
        assert len(out) > 1, d["title"]
        ids.append(out[1])
    call("used", ids[4], "failed", "An update changed the database and all albums were gone for two days")
    crowd = [{"title": f"{a} {b} of the server, note {i}", "body": f"The {b} of the {a} was checked. Nothing to do.", "project": "home"}
             for i in range(10) for a in ("backup", "photo app", "dashboard", "proxy") for b in ("port", "update", "memory", "log")]
    if setting == "files":
        (seed / "docs").rename(lab / "docs")
        for i, note in enumerate(crowd):
            (lab / f"docs/decisions/note-{i}.md").write_text(f"# {note['title']}\n\n{note['body']}\n")
    else:
        call("add", "--jsonl", i="\n".join(map(json.dumps, crowd)))
        (lab / ".recall.json").write_text('{"project": "home"}')
    line = {"files": FILES, "recall": (ROOT / "assets/reminder.md").read_text(), "hook": ""}[setting]
    for name in ("AGENTS.md", "CLAUDE.md"):
        (lab / name).write_text(line)
    return lab, home


def ask(client, setting, lab, home, question):
    if setting == "hook":
        out = subprocess.run([str(RECALL), "--home", str(home), "hook"], input=json.dumps({"prompt": question, "cwd": str(lab)}), capture_output=True, text=True).stdout
        if out:
            question = f"<memory>\n{json.loads(out)['hookSpecificOutput']['additionalContext']}</memory>\n\n{question}"
    tool, model = setting == "recall", client.partition(":")[2]
    env = {**os.environ, "RECALL_HOME": str(home)}
    server = {"command": str(RECALL), "args": ["mcp"], "env": {"RECALL_HOME": str(home)}}
    if client.startswith("codex"):
        extra = [f'mcp_servers.agent-recall.enabled={"true" if tool else "false"}', f'mcp_servers.agent-recall.command="{RECALL}"',
                 f'mcp_servers.agent-recall.env={{RECALL_HOME="{home}"}}']
        cmd = ["codex", "exec", "--skip-git-repo-check", "-s", "read-only", *(x for e in extra for x in ("-c", e)), question]
    elif client.startswith("claude"):
        cmd = ["claude", "-p", question, "--model", model, "--strict-mcp-config", "--mcp-config",
               json.dumps({"mcpServers": {"agent-recall": server} if tool else {}}), "--allowedTools", "Bash(cat:*),Bash(ls:*),Bash(grep:*),Read,mcp__agent-recall"]
    else:
        (lab / "opencode.json").write_text(json.dumps({"mcp": {"servers": {"agent-recall": {
            "type": "local", "command": [str(RECALL), "mcp"], "environment": {"RECALL_HOME": str(home)}, "enabled": tool}}}}))
        cmd = ["opencode", "run", "-m", model, question]
    try:
        done = subprocess.run(cmd, cwd=lab, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=180)
        return done.stdout, done.stderr
    except subprocess.TimeoutExpired:
        return "", "TIMEOUT"


def one(job):
    client, setting, case, turn = job
    base = Path(tempfile.mkdtemp(prefix="lab-"))
    FOLDERS.append(base.name)
    lab, home = prepare(base, setting)
    out, err = ask(client, setting, lab, home, CASES[case][0])
    shutil.rmtree(base, ignore_errors=True)
    kept = WORK / re.sub(r"\W+", "-", client) / f"{setting}-{case}-{turn}/log.txt"
    kept.parent.mkdir(parents=True, exist_ok=True)
    kept.write_text(out + "\n=====\n" + err)
    if any(name in out + err for name in FOLDERS if name != base.name):
        return job, None
    said = re.findall(r"ANSWER:\W*([\w.]+)", out)
    if not out.strip():
        return job, None  # an error or no answer in time
    return job, bool(said) and said[-1].lower().strip(".") == CASES[case][1]


if __name__ == "__main__":
    def client_runs(client):
        jobs = [(client, s, c, t) for t in range(ROUNDS) for c in CASES for s in SETTINGS]
        with ThreadPoolExecutor(4) as pool:
            return list(pool.map(one, jobs))

    with ThreadPoolExecutor(len(CLIENTS)) as pool:
        for client, results in zip(CLIENTS, pool.map(client_runs, CLIENTS)):
            table = defaultdict(list)
            for (_, setting, case, _), ok in results:
                table[setting, case].append(ok)
            for s in SETTINGS:
                row = "  ".join(f"{c} {table[s, c].count(True)}/{len(table[s, c]) - table[s, c].count(None)}" for c in CASES)
                lost = sum(table[s, c].count(None) for c in CASES)
                print(f"{client:40} {s:7} {row}" + (f"  (not counted: {lost})" if lost else ""), flush=True)
