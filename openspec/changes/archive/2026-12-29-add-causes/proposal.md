# Proposal: Link decisions by cause

## Why
A decision often rests on an earlier one. When the earlier one is replaced, the later one still looks sound: `ask` shows it as active and says nothing. The agent repeats a choice whose reason is gone.

## What Changes
- An optional list `because_of` names one or more earlier decisions.
- When one of them, directly or further up, was replaced, every reader of the later one gets a `!` line that names the cause, what replaced it and why.
- The later decision stays active. Only a reader who measures its conditions can say whether it still holds.

## Open Questions
- A decision that was checked and still holds keeps the warning until it is replaced by one that names the new cause. Is that too much work?

## Impact
Capability `decisions`. Stores and files of earlier versions stay valid; 0.2.1 ignores the field in files.
