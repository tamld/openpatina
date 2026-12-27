---
id: D-20261227-name-the-project-openpatina-and-keep-the-command
status: active
date: 2026-12-27
title: Name the project OpenPatina and keep the command recall
choice: The repository, package, skill, MCP server and data folder are called openpatina. The command stays recall.
reason: 'Rust eats iron, patina protects copper: decisions age in the same two ways. The name has a character of its own, stands for open source, and hints at the language without using its trademark.'
trade_off: The name does not say what the tool does, so the first lines of the README must. Earlier users must rename their data folder.
applies_when:
- No other project for agents or developers is called OpenPatina
- when: The name is free on crates.io, PyPI and npm or belongs to us
  check: curl -s -o /dev/null -w '%{http_code}' https://registry.npmjs.org/openpatina
rejected:
- option: agent-recall
  why_not: Used by at least five other projects and taken on crates.io, PyPI and npm
- option: scrubjay
  why_not: A tool for coding agents already uses this name and the same picture
- option: rustproof
  why_not: The Rust Foundation does not allow Rust in product names, and a Rust project has that name
- option: recall-when
  why_not: Describes the function but has no character
evidence:
- 'owner: 2026-12-28, approved OpenPatina; the name must not change the command or the design'
- file:README.md
decided_by: owner
tags:
- name
- brand
- trademark
- public
project: openpatina
review_by: 2027-06-30
---

# Name the project OpenPatina and keep the command recall
