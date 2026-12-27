# Roadmap

Each step has a gate: a number that must be reached before the step is called done. No dates.

## 0.1 Usable tool (this version)
CLI, MCP server, skill, import, decisions with context, load and accuracy programs.

## 0.2 Real use
- Use it in daily sessions; replace the Python runtime where it is at least as good.
- Say in an answer when `review_by` has passed.
- **Gate:** ten reported uses from real work, at least one that changed a plan. 100 questions in the accuracy set, taken from real sessions.

## 0.3 Search by meaning (`openspec/changes/add-meaning-search`)
Small word vectors computed on the machine, joined with word search.
- **Gate:** at least 10 points more right notes in the top five, 95% of searches still under 10 ms at one million records, no network when searching.

## 0.4 Security (`openspec/changes/harden-security`)
Before anyone else uses the tool or the repository becomes public.
- **Gate:** every point in [security.md](security.md) is done or accepted in a decision record.

## 0.5 Code graph (`openspec/changes/add-code-graph`)
Tree-sitter reads the source; functions and their calls become records and links.
- **Gate:** on real questions ("who calls this", "what breaks"), as many right answers as a search through the files, with a fifth of the tokens or less.

## Later, only with a measured need
- **Ranking by links** (personalized PageRank from the first hits). Test on questions that need two records to answer.
- **Several machines:** Git already carries the curated records. Raw records would need a server.
- **Window:** read-only view of decisions and their traces, on the same library.
- **Packages:** Homebrew and signed downloads, once the repository is public.
