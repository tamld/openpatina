---
id: D-20261228-recommend-the-mcp-server-before-the-hook
status: active
date: 2026-12-28
title: Recommend the MCP server before the hook
choice: README and guide tell new users to connect MCP first and to add the hook when their model does not ask by itself
reason: When the request only points to a ticket, the hook has no words to compare and stayed silent in 24 of 24 runs, while agents with MCP were right in 46 of 48
trade_off: A model that never asks gets nothing until the user adds the hook
applies_when:
- The model asks the memory by itself when the MCP server is connected
- The hook compares the words of the request only
rejected:
- option: Show the titles of all decisions at the start of a session as well
  why_not: 142 instead of 137 of 144 right results is not a proven gain, and without MCP the titles alone fell to 10 of 24 with 205 decisions
- option: Let a small hosted model pick the decisions
  why_not: 40 of 48, and it would send the request to another service
evidence:
- file:evals/README.md
decided_by: agent
project: openpatina
because_of:
- D-20261227-offer-a-hook-that-adds-fitting-decisions-to
---

# Recommend the MCP server before the hook
