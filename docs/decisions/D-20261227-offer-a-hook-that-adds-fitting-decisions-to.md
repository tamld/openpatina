---
id: D-20261227-offer-a-hook-that-adds-fitting-decisions-to
status: active
date: 2026-12-27
title: Offer a hook that adds fitting decisions to a request
choice: '`recall hook` runs before each request in clients that support it, and adds at most two decisions, only when their subject fits the request. The user turns it on; the command line and MCP stay as they are.'
reason: 'The goal is the right outcome with every model, and some models do not think of asking: nemotron-3.5-super-vl-120b asked in 1 of 24 runs although its instruction file told it to, while qwen4-35b asked in 10 of 12. With the hook the decision is there without a tool call. On real requests of one user it spoke in 5 of 67, about 4 of them on the subject, in 5 ms.'
trade_off: Costs context when it is wrong. It compares words, so a request in another language than the notes is often missed. opencode is not covered yet.
applies_when:
- The client can run a program before a request (Claude Code and codex can)
- when: It stays quiet on requests that no decision fits
  check: cargo test --test hook
rejected:
- option: Only a line in the instruction file
  why_not: Depends on the model, and nobody can say beforehand on which
- option: Put the full answer of ask into every request
  why_not: About 1,000 tokens each time, mostly unrelated
evidence:
- file:evals/README.md
- 'owner: 2026-12-27, if it is good, recall should be part of the harness: skills, hooks, a must-have among the tool calls'
decided_by: owner
tags:
- hook
- harness
- prompt
- context
project: agent-recall
review_by: 2027-02-28
surprise: 'A line in the instruction file, which had worked in 8 of 8 runs with codex, did almost nothing with another model. The size of the model does not tell: the larger one ignored it.'
coexists_with:
- D-20261227-stay-a-command-line-tool-that-agents-use
---

# Offer a hook that adds fitting decisions to a request
