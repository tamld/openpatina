# Feature map

Status: **done** is tested, **next** is specified in `openspec/changes`, **later** is an idea in the [roadmap](roadmap.md).

| Need of an agent | Command | MCP tool | Status |
|---|---|---|---|
| Know what was decided, and whether it applies here | `ask` | `memory_ask` | done |
| Read the full record | `get` | `memory_get` | done |
| Know why, and what replaced it | `trace` | `memory_trace` | done |
| Record a choice with its context | `decide` | `decision_record` | done |
| Record a fact | `add` | `memory_add` | done |
| Know what must be measured, and how | `check` in `ask` | same | done |
| Learn what went wrong last time | `ask` | same | done |
| Report the effect now and the result later | `used` | `decision_used` | done |
| Not create a second truth | `decide` asks | `decision_record` asks | done |
| See what is open when a session starts | `guide` | instructions | done |
| Tell a wrong project name from "never decided" | `ask` | same | done |
| Limit an answer to a project, host or task | `--project` ... | same fields | done |
| Meet a decision without asking | `hook` | | done for Claude Code |
| The same in codex | `hook --config codex` | | built, not yet tried inside codex |
| The same in opencode | | | next |
| Learn the tool without a README | `guide`, `--help` | instructions, tool texts | done |
| Be connected to every client, and know when it is not | `doctor`, `doctor --fix` | | done |
| Install as a skill | `skill --install` | | done |
| Bring in existing notes | `import` | | done |
| [Move a memory](transfer.md) with its uses | `export`, `import --jsonl` | | done |
| Structured output | `--json` | | done |
| Find a note that uses other words | | | next: `add-meaning-search` |
| Ask about code: who calls this, what breaks | | | next: `add-code-graph` |
| Refuse secrets, sign releases | | | next: `harden-security` |
| Rank by links between records | | | later |
| Check meaning: contradictions, vague conditions | | | later, outside of the core |
| Look at the memory in a window | | | later |
