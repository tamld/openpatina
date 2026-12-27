---
id: D-20261227-require-one-ci-gate-and-let-it-collect
status: active
date: 2026-12-27
title: Require one CI gate and let it collect all checks
choice: One required check, CI Gate, that collects scope, repository rules, tests on three systems and release files; security and weekly runs are separate and not required
reason: One name in the settings of the repository stays right while jobs change. A gate that reads the results can tell a job that was not needed from one that could not run.
trade_off: A red security run does not stop a merge; the owner has to look at it. The gate itself must be right, because nothing stands behind it.
applies_when:
- when: One person looks after the repository
  check: git shortlog -sn HEAD
- when: All checks of a change take less than half an hour
  check: gh run list --workflow ci.yml --limit 5
rejected:
- option: Several required gates as in g8s
  why_not: Each new or renamed job needs a change of the settings, and a job that is skipped blocks the merge or passes unseen
- option: Run everything for every change
  why_not: Five systems are built for a typing error in the README
evidence:
- 'g8s: .github/workflows and branch protection, read 2026-12-28'
- docs/ci.md
- 'owner request 2026-12-28: standardise CI/CD, learn from g8s'
decided_by: agent
tags:
- ci
- release
- github
project: openpatina
---

# Require one CI gate and let it collect all checks
