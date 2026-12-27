---
id: D-20261227-follow-a-decision-when-a-condition-cannot-be
status: active
date: 2026-12-27
title: Follow a decision when a condition cannot be measured
choice: 'The answer says: a condition fails, decide again; one cannot be measured, follow the decision and name what was not checked.'
reason: The older text only said to measure every condition before following. codex then threw away 4 of 4 right decisions and answered 'unknown'. With the new text 4 of 4 were right.
trade_off: An agent may follow a decision whose unmeasured condition has ended. It has to say so, and the reader can object.
applies_when:
- Decisions carry conditions in plain words, and not all of them can be checked by a command
rejected:
- option: Refuse conditions without a check
  why_not: Many real conditions, such as 'the owner accepts it', have none
- option: Leave it open
  why_not: Agents then differ, and careful ones drop the memory
evidence:
- file:evals/outcome.py
decided_by: agent
tags:
- conditions
- answer
- wording
project: agent-recall
review_by: 2027-02-28
surprise: The careful wording itself made the memory useless.
---

# Follow a decision when a condition cannot be measured
