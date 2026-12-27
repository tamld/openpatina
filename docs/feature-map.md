# Feature map

Status: **done** is tested, **next** is specified in `openspec/changes`, **later** is an idea in the [roadmap](roadmap.md).

| Need of an agent | Command | MCP tool | Status |
|---|---|---|---|
| Know what was decided, and whether it applies here | `ask` | `memory_ask` | done |
| Read the full record | `get` | `memory_get` | done |
| Know why, and what replaced it | `trace` | `memory_trace` | done |
| Record a choice with its context | `decide` | `decision_record` | done |
| Record a fact | `add` | `memory_add` | done |
| Prove that memory helps | `used` | `decision_used` | done |
| Limit an answer to a project, host or task | `--project` ... | same fields | done |
| Learn the tool without a README | `guide`, `--help` | instructions, tool texts | done |
| Install as a skill | `skill --install` | | done |
| Bring in existing notes | `import` | | done |
| Structured output | `--json` | | done |
| Find a note that uses other words | | | next: `add-meaning-search` |
| Ask about code: who calls this, what breaks | | | next: `add-code-graph` |
| Refuse secrets, sign releases | | | next: `harden-security` |
| Rank by links between records | | | later |
| Sort by age, mark overdue decisions | | | later |
| Look at the memory in a window | | | later |
