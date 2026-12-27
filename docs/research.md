# Research

Read on 2026-12-27. "Ours" marks numbers measured here; the rest are claims of the source.

## Ways to write specs

| | [Spec Kit](https://github.com/github/spec-kit) 1.5.1 | [OpenSpec](https://github.com/Fission-AI/OpenSpec) 2.4.2 |
|---|---|---|
| Idea | Principles, then specify, plan, tasks, implement, converge | Specs of what is true now, plus folders of proposed changes |
| Strong at | A new product; user stories that can each be tested alone | Changing something that exists; small files, little ceremony |
| Weak for us | Many steps and files for a small tool | Says little about principles |

**Choice:** the folder layout of OpenSpec, by hand, without needing its program. From Spec Kit we take the principles page ([philosophy](philosophy.md)) and the rule that each story can be tested alone.

## Ways to search

| Technique | What it adds | Evidence | Verdict |
|---|---|---|---|
| Words (BM25) | Exact names, error codes, fast | Ours: 34 of 42 | In use |
| Small word vectors ([Model2Vec](https://github.com/MinishLab/model2vec-rs)) | Same meaning in other words | Ours, joined with an earlier word ranking that had 30 of 42: 36 of 42. Encoding took far below 1 ms per question. It did not help Vietnamese | Next |
| Sentence model (multilingual-e5-small) | Better meaning, also Vietnamese | Ours: alone 36 of 42, and 7 of 10 in Vietnamese. 22 s for 2,000 notes on the machine, so hours for a million | Only for a curated part, if Vietnamese matters |
| Code graph with [Tree-sitter](https://tree-sitter.github.io/) | Who calls what, across many languages, without a compiler | [Codebase-Memory](https://arxiv.org/abs/2603.27277): 83% answer quality against 92% for reading files, with a tenth of the tokens. As good or better for caller questions in 19 of 31 languages | Next but one. It saves tokens; it does not replace reading |
| Links as ranking (personalized PageRank) | Answers that need two or more records | [HippoRAG 2](https://arxiv.org/abs/2502.14802): better on linked questions. The same paper says earlier graph methods got worse at simple facts. It calls a model while searching | Later. Only the ranking, never a model in the search |
| Graph written by a model (GraphRAG style) | Themes over a whole collection | Costs model calls for each record | No: breaks rule 3 |

## Engines

One million records of about 60 words, 32 parallel sessions, Linux container, ours:

| | Common words: searches/s, median | Rare words: searches/s, median |
|---|---|---|
| Tantivy (Rust) | 6,294, 2 ms | 40,561, 0.17 ms |
| Bleve (Go) | 303, 94 ms | 2,098, 2.9 ms |
| SQLite FTS5, best case | 48, 544 ms | 828, 26 ms |
