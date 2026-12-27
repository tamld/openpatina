---
id: D-20261227-guard-look-then-write-steps-with-one-file
status: active
date: 2026-12-27
title: Guard look-then-write steps with one file lock
choice: decide, used and import hold one file lock from the first look to the last write. Searches never take it. A writer gives up after 20 seconds with the code busy.
reason: 'SQLite orders single writes but not a check that is followed by a write, nor changes of Markdown files. Without the lock three tests fail: two agents both win, a result is lost, an import removes a new decision.'
trade_off: Decisions and imports are stored one after the other, so a long import makes other writers wait.
applies_when:
- when: All writers run on one machine with a local disk
  check: df ~/.local/share/agent-recall
- Decisions are rare compared to searches
rejected:
- option: Only SQLite transactions
  why_not: They do not cover the Markdown files
- option: A daemon that owns all writes
  why_not: One more thing to start, watch and forget
evidence:
- file:tests/races.rs
- cmd:cargo test --test races, also run with the lock taken out
decided_by: agent
tags:
- lock
- race
- concurrency
project: agent-recall
review_by: 2027-06-30
---

# Guard look-then-write steps with one file lock
