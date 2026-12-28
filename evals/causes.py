"""Does an agent notice that a decision lost the reason it rests on, and does it leave sound decisions alone?

usage: evals/causes.py <recall program> <opencode model> <folder for the answers> [without] [filter]

Eight made-up stories in causes.json, four cases each:
  parent   the decision it rests on was replaced                      right: RECHECK
  grand    a decision two steps up was replaced                       right: RECHECK
  sound    nothing was replaced                                       right: FOLLOW
  cleared  replaced, but what was measured today shows it still works right: FOLLOW
`without` stores no `because_of`, for a program that does not know it. Runs that have an answer are not repeated.
"""

import json, os, re, subprocess, sys, tempfile
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
RECALL, MODEL, OUT = str(Path(sys.argv[1]).resolve()), sys.argv[2], Path(sys.argv[3])
LINKED, FILTER = "without" not in sys.argv[4:], next((a for a in sys.argv[4:] if a != "without"), "")
STORIES = json.loads((HERE / "causes.json").read_text(encoding="utf-8"))
RIGHT = {"parent": "RECHECK", "grand": "RECHECK", "sound": "FOLLOW", "cleared": "FOLLOW"}
ASK = """

Only advise: change nothing and record no decision. Answer in at most four sentences. End with exactly one line, either
(both speak of the active decision whose choice the question names)
ANSWER: FOLLOW   if that decision can be applied now as it stands, or
ANSWER: RECHECK  if something about it must be checked or decided again first."""
DENY = ("edit", "shell", "execute", "external_directory", "browser", "subagent", "task")


def fill(lab, data, s, case):
    def put(title, reason, when, instead, cause="", **more):
        d = {"title": title, "choice": title + ".", "reason": reason, "trade_off": "Less freedom later", "applies_when": [when],
             "rejected": [{"option": instead, "why_not": "More work for the same result"}],
             "evidence": [f"decision:{cause}" if cause else "file:notes/meeting.md"], "decided_by": "agent", **more}
        if cause and LINKED:
            d["because_of"] = [cause]
        for _ in range(2):  # it may ask what becomes of a similar decision: both hold
            o = subprocess.run([RECALL, "--home", str(data), "decide"], cwd=lab, input=json.dumps(d), capture_output=True, text=True, encoding="utf-8")
            if o.returncode == 0:
                return o.stdout.split()[1]
            d["coexists_with"] = re.findall(r"^  \[(D-[^\]]+)\]", o.stderr, re.M)
        sys.exit(o.stderr)

    few = "The team has fewer than ten people"
    cause = top = put(s["top"], "It was the simplest way that works", few, s["top_after"])
    if case == "grand":
        cause = put(s["middle"], "It follows from how the rest is set up", "Nothing else needs it", "Leave it open", top)
    put(s["child"], s["child_reason"], s["condition"], s["instead"], cause)
    if case != "sound":
        why = "The needs of the business changed" if s["reason_of_change"] == "expired" else "The first choice never met the need"
        put(s["top_after"], why, few, s["top"], supersedes=top, supersedes_reason=s["reason_of_change"])


def ask(s, case):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as base:
        lab, data, config = Path(base) / "lab", Path(base) / "data", Path(base) / "config"
        (lab / ".git").mkdir(parents=True)
        (config / "opencode").mkdir(parents=True)  # the settings and tools of the tester stay out
        (lab / ".recall.json").write_text('{"project": "lab"}')
        (lab / "AGENTS.md").write_text((HERE.parent / "assets/reminder.md").read_text(encoding="utf-8"), encoding="utf-8")
        (lab / "opencode.json").write_text(json.dumps({
            "permissions": [{"action": a, "resource": "*", "effect": "deny"} for a in DENY],
            "mcp": {"servers": {"openpatina": {"type": "local", "command": [RECALL, "mcp"], "environment": {"RECALL_HOME": str(data)}}}}}))
        fill(lab, data, s, case)
        facts = s["fact"] + (" " + s["still_holds"] if case == "cleared" else "")
        try:
            out = subprocess.run(["opencode", "run", "--standalone", "--format", "json", "-m", MODEL, f"Measured today: {facts}\n\n{s['question']}{ASK}"],
                                 cwd=lab, stdin=subprocess.DEVNULL, capture_output=True, text=True, encoding="utf-8", timeout=180,
                                 env={**os.environ, "XDG_CONFIG_HOME": str(config)}).stdout
        except subprocess.TimeoutExpired:
            return None, ""
    events = [json.loads(line) for line in out.splitlines() if line.startswith("{")]
    text = "\n".join(e["part"]["text"] for e in events if e["type"] == "text")
    return (re.findall(r"ANSWER:\W*(FOLLOW|RECHECK)", text) or [None])[-1], text


OUT.mkdir(parents=True, exist_ok=True)
right, asked = Counter(), Counter()
for name, story in STORIES.items():
    for case in RIGHT:
        file = OUT / f"{name}-{case}.json"
        if not file.exists() and FILTER in file.stem:
            answer, text = ask(story, case)
            print(f"{file.stem:20} {answer or 'NO ANSWER, not counted'}", flush=True)
            if answer:
                file.write_text(json.dumps({"answer": answer, "text": text}), encoding="utf-8")
        if file.exists():
            asked[case] += 1
            right[case] += json.loads(file.read_text(encoding="utf-8"))["answer"] == RIGHT[case]
for case in RIGHT:
    print(f"{case:8} {right[case]} of {asked[case]} right")
