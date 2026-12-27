---
id: D-20261227-stay-a-command-line-tool-that-agents-use
status: active
date: 2026-12-27
title: Stay a command line tool that agents use on purpose
choice: recall acts only when it is called, does one step and ends. The MCP server is the same tool and lives and dies with the session. There is no service that watches or records by itself.
reason: The agent knows when it is about to choose and is the only one that can measure the conditions. A service that records everything produces a log without reasons, and it can die unseen.
trade_off: An agent that does not ask gets nothing. In a pilot with 4 questions an agent asked in 1 of 4 with the server alone, and in 8 of 8 runs with one line in its instruction file.
applies_when:
- All agents run on one machine and can start a program or an MCP server
- Agents ask before they choose once the reminder line is in their instruction file
rejected:
- option: A service that watches sessions and records by itself
  why_not: It cannot know why something was chosen, and needs a model and supervision
- option: Hooks that push memory into every prompt
  why_not: Costs context in every turn and differs for each client; may come later as an option
evidence:
- file:docs/philosophy.md
decided_by: agent
tags:
- cli
- mcp
- service
- daemon
project: agent-recall
review_by: 2027-02-28
---

# Stay a command line tool that agents use on purpose
