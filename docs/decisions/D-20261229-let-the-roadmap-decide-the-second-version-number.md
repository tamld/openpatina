---
id: D-20261229-let-the-roadmap-decide-the-second-version-number
status: active
date: 2026-12-29
title: Let the roadmap decide the second version number
choice: A release raises the third number. The second number rises only when a step of the roadmap has reached its gate and the next one has begun. scripts/names.py checks this.
reason: A new command was about to become 0.3.0 one day after 0.2.2, although 0.3 is the search by meaning and the gate of 0.2 is still open. A number that rises with every feature says nothing about how far the project is.
trade_off: The number alone does not show that a release has new commands or, in rare cases, breaks callers; the changelog has to say so.
applies_when:
- The version is below 1.0
- when: The roadmap has steps with gates
  check: grep -n Gate docs/roadmap.md
rejected:
- option: Raise the second number for every new feature, as semantic versioning does from 1.0 on
  why_not: The owner finds it too fast, and the steps of the roadmap would lose their numbers
- option: Only write the rule down
  why_not: The mistake was made by an agent that had the roadmap at hand; a check stops it
evidence:
- 'owner: 2026-12-29, a rule for names and release numbers, 0.3 is too early'
- file:docs/naming.md
decided_by: owner
tags:
- release
- version
- naming
project: openpatina
---

# Let the roadmap decide the second version number
