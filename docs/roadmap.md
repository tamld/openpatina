# Roadmap

Each step has a gate: a number that must be reached before the step is called done. No dates.

## 0.1 Usable tool (done)
CLI, MCP server, skill, import, decisions with context, load and accuracy programs.

## 0.2 The memory loop and the first public release (this version)
Record, reuse, change: results, reasons for a replacement, overdue conditions, similar decisions, project from the folder.
- **Gate for the code (passed by codex, Claude Code and kimi):** agents that know nothing of each other pass the five steps of [`evals/waf-story.py`](../evals/). See the results there.
- **Gate for the idea, still open:** ten reported uses from real work, at least one that changed a plan and one `failed` that a later agent met. 100 questions in the accuracy set, taken from real sessions and not written by the author.

## 0.3 Search by meaning (`openspec/changes/add-meaning-search`)
Small word vectors computed on the machine, joined with word search.
- **Gate:** at least 10 points more right notes in the top five, 95% of searches still under 10 ms at one million records, no network when searching.

## 0.4 Security (`openspec/changes/harden-security`)
The repository became public before this step; the open risks are named in [SECURITY.md](../SECURITY.md).
- **Gate:** every point in [security.md](security.md) is done or accepted in a decision record.

## 0.5 Code graph (`openspec/changes/add-code-graph`)
Tree-sitter reads the source; functions and their calls become records and links.
- **Gate:** on real questions ("who calls this", "what breaks"), as many right answers as a search through the files, with a fifth of the tokens or less.

## A judge for meaning, next to the core
Words cannot show that two decisions contradict each other. A small model can be asked when a decision is **stored**, as a separate program; `ask` stays without a model.
- **Gate:** at least 80% of real contradictions found, fewer than 10% false alarms, on cases that were collected before.

## Later, only with a measured need
- **Ranking by links** (personalized PageRank from the first hits). Test on questions that need two records to answer.
- **Several machines:** Git already carries the curated records. Raw records would need a server.
- **Window:** read-only view of decisions and their traces, on the same library.
- **Packages:** Homebrew, deb and rpm, and a name on crates.io.
