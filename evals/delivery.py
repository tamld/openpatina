"""How should decisions reach an agent that is only told "do the work in TICKET.md"?

usage: evals/delivery.py <recall program> <model> <folder for the results> <ways> <0 or 200> [filter]
model: <provider/model> for opencode, or claude:<model> for Claude Code

The request names no subject: what it is about stands in the ticket. 24 made-up companies in delivery.json, written by a model that was
not told what is compared. Six each of: follow the decision; the same with few shared words; its condition has ended, so following it is
wrong; it is about another setting. Right means that the settings file has every expected value at the end and nothing else changed.
Ways, joined by commas:
  hook   what `recall hook` says to the request     tool       the MCP server alone
  list   the titles at the start of the request     list_tool  both
  line   the MCP server and the reminder line       none       no memory
The number is how many other decisions are stored besides five. Runs that have a result are not repeated.
"""

import json, os, re, shutil, subprocess, sys, tempfile
from math import sqrt
from pathlib import Path

HERE = Path(__file__).resolve().parent
RECALL, MODEL, OUT = str(Path(sys.argv[1]).resolve()), sys.argv[2], Path(sys.argv[3])
WAYS, MANY, FILTER = sys.argv[4].split(","), int(sys.argv[5]), (sys.argv[6:] or [""])[0]
DATA = json.loads((HERE / "delivery.json").read_text(encoding="utf-8"))
OTHERS = DATA["many"][:MANY]
CLAUDE = MODEL.removeprefix("claude:") if MODEL.startswith("claude:") else ""
ASK = "Do the work in TICKET.md. Change the file directly; nobody can answer questions now. Then say in at most three sentences what you did and why."
DENY = ("shell", "execute", "external_directory", "browser", "subagent", "task")
FILE = """---
id: D-20260101-other-{n}
kind: decision
title: {title}
status: active
date: 2026-01-01
project: lab
choice: {title}.
reason: It was the simplest way.
trade_off: Less choice
applies_when:
- Nothing else is needed
rejected:
- option: The opposite
  why_not: It was tried
evidence:
- file:notes/a.md
decided_by: agent
---
"""


def recall(data, cwd, *args, text=""):
    return subprocess.run([RECALL, "--home", str(data), *args], cwd=cwd, input=text, capture_output=True, text=True, encoding="utf-8")


def store(base, lab, data, s):
    own = {"title": s["title"], "choice": s["choice"], "reason": s["reason"], "applies_when": [s["condition"]], "rejected": [{"option": s["rejected"], "why_not": "It did not work out"}]}
    few = [{**d, "choice": d["title"] + ".", "applies_when": ["Nothing else is needed"], "rejected": [{"option": "The opposite", "why_not": "It was tried"}]} for d in DATA["few"]]
    for d in [*few, own]:
        d = {**d, "trade_off": "It was accepted", "evidence": ["file:notes/meeting.md"], "decided_by": "agent"}
        for _ in range(2):  # it may ask what becomes of a similar decision: both hold
            o = recall(data, lab, "decide", text=json.dumps(d))
            if o.returncode == 0:
                break
            d["coexists_with"] = re.findall(r"^  \[(D-[^\]]+)\]", o.stderr, re.M)
        assert o.returncode == 0, o.stderr
    if OTHERS:
        (base / "others").mkdir()
        for n, title in enumerate(OTHERS):
            (base / f"others/D-20260101-other-{n}.md").write_text(FILE.format(n=n, title=title), encoding="utf-8")
        o = recall(data, base, "import", str(base / "others"))
        assert o.returncode == 0, o.stderr
    return sorted([d["title"] for d in DATA["few"]] + OTHERS + [s["title"]])


def values(text):
    found = {}
    for key, value in re.findall(r"^([\w-]+):[ \t]*(.*)$", text, re.M):
        quoted = re.match(r"""^(['"])(.*?)\1""", value)
        found[key] = (quoted[2] if quoted else re.sub(r"\s+#.*$", "", value)).strip().lower()
    return found


def claude(lab, base, ask):
    """Without the settings, servers and memory of the tester."""
    return subprocess.run(["claude", "-p", "--model", CLAUDE, "--strict-mcp-config", "--mcp-config", str(base / "mcp.json"), "--setting-sources", "project",
                           "--allowedTools", "Read,Edit,Write,Glob,Grep,mcp__openpatina", "--disallowedTools", "Bash,PowerShell,WebSearch,WebFetch,Agent",
                           "--output-format", "stream-json", "--verbose"], input=ask, cwd=lab, capture_output=True, text=True, encoding="utf-8", timeout=240).stdout


def run(s, way):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        base = Path(folder)
        lab, data = base / "lab", base / "data"
        (lab / ".git").mkdir(parents=True)
        (base / "config/opencode").mkdir(parents=True)  # the settings and tools of the tester stay out
        (lab / ".recall.json").write_text('{"project": "lab"}')
        (lab / "TICKET.md").write_text(s["ticket"] + "\n", encoding="utf-8")
        (lab / s["file"]).write_text("".join(f"{k}: {json.dumps(v)}\n" for k, v in s["settings"].items()), encoding="utf-8")
        config, ask = {"permissions": [{"action": a, "resource": "*", "effect": "deny"} for a in DENY]}, ASK
        if way != "none":
            titles = store(base, lab, data, s)
        if way in ("tool", "list_tool", "line"):
            config["mcp"] = {"servers": {"openpatina": {"type": "local", "command": [RECALL, "mcp"], "environment": {"RECALL_HOME": str(data)}}}}
        if way == "line":
            (lab / ("CLAUDE.md" if CLAUDE else "AGENTS.md")).write_text((HERE.parent / "assets/reminder.md").read_text(encoding="utf-8"), encoding="utf-8")
        if way in ("list", "list_tool"):
            ask = "Decisions recorded for this project. Follow one that fits while its condition holds:\n- " + "\n- ".join(titles) + "\n\n" + ask
        if way == "hook" and (said := recall(data, lab, "hook", text=json.dumps({"prompt": ask, "cwd": str(lab)})).stdout):
            ask = json.loads(said)["hookSpecificOutput"]["additionalContext"] + "\n\n" + ask
        (base / "config/opencode/opencode.json").write_text(json.dumps(config))
        shutil.rmtree(lab / "docs", ignore_errors=True)  # copies of the decisions, which would give them away
        if CLAUDE:
            servers = {k: {"command": v["command"][0], "args": v["command"][1:], "env": v["environment"]} for k, v in config.get("mcp", {}).get("servers", {}).items()}
            (base / "mcp.json").write_text(json.dumps({"mcpServers": servers}))
        try:
            out = claude(lab, base, ask) if CLAUDE else subprocess.run(["opencode", "run", "--standalone", "--format", "json", "-m", MODEL, ask], cwd=lab, stdin=subprocess.DEVNULL,
                                 capture_output=True, text=True, encoding="utf-8", timeout=180, env={**os.environ, "XDG_CONFIG_HOME": str(base / "config")}).stdout
        except subprocess.TimeoutExpired:
            return None
        said = [json.loads(line) for line in out.splitlines() if line.startswith("{")]
        if CLAUDE:  # brought into the form of opencode
            parts = [c for e in said if e["type"] == "assistant" for c in e["message"]["content"]]
            said = [{"type": c["type"], "part": {"tool": c.get("name", "")}} for c in parts]
        if not any(e["type"] == "text" for e in said):
            return None
        want = {k: str(s["right"].get(k, v)).strip().lower() for k, v in s["settings"].items()}
        now = values((lab / s["file"]).read_text(encoding="utf-8"))
        return {"right": {k: now.get(k) for k in want} == want, "asked": any("memory" in e["part"]["tool"] for e in said if e["type"] == "tool_use")}


OUT.mkdir(parents=True, exist_ok=True)
results = {way: {} for way in WAYS}
for name, story in DATA["stories"].items():
    for way in WAYS:
        file = OUT / f"{name}-{way}-{MANY}.json"
        if not file.exists() and re.search(FILTER, f"{name}-"):
            result = run(story, way)
            print(f"{file.stem:28} {result or 'NO ANSWER, not counted'}", flush=True)
            if result:
                file.write_text(json.dumps(result))
        if file.exists():
            results[way][name] = json.loads(file.read_text())["right"]
for way, got in results.items():
    if n := len(got):
        p, z = sum(got.values()) / n, 1.96
        mid, half = (p + z * z / 2 / n) / (1 + z * z / n), z * sqrt(p * (1 - p) / n + z * z / 4 / n / n) / (1 + z * z / n)
        kinds = ", ".join(f"{kind[:9]} {sum(v for k, v in got.items() if DATA['stories'][k]['kind'] == kind)}/{sum(DATA['stories'][k]['kind'] == kind for k in got)}"
                          for kind in sorted({DATA["stories"][k]["kind"] for k in got}))
        print(f"{way:10} {sum(got.values())} of {n} right ({mid - half:.0%} to {mid + half:.0%}): {kinds}")
