---
id: D-20261227-reserve-two-places-in-an-answer-for-decisions
status: active
date: 2026-12-27
title: Reserve two places in an answer for decisions of the current project
choice: When no project is given, ask puts up to two matching decisions of the project of the current folder first, and fills the rest from everywhere.
reason: In a memory with 2,000 notes an agent asked five general words and got only notes of other projects, although its own project had decided the matter.
trade_off: A weak match of the own project can take the place of a better note from elsewhere.
applies_when:
- One memory holds many projects
- The project can be read from the folder
rejected:
- option: Search only the current project
  why_not: Knowledge from other projects would stay hidden
- option: Leave the scope to the agent
  why_not: Agents did not set it
evidence:
- file:tests/memory_loop.rs
decided_by: agent
tags:
- ranking
- scope
project: agent-recall
review_by: 2027-02-28
surprise: The missing note was not a problem of search by meaning, but of the crowd.
---

# Reserve two places in an answer for decisions of the current project
