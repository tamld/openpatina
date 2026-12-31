# Proposal: Move a memory between machines

## Why
Markdown carries results but leaves three kinds of use behind. A copy of the main SQLite file can miss recent writes.

## What Changes
- Write a versioned JSON Lines file with `recall export FILE [--project NAME] [--force]`.
- Read it with `recall import --jsonl FILE`. Keep folder import separate. Adding facts cannot restore decisions or history.
- Keep source paths for reference. A path from another machine gives no permission to edit a file here.

## Impact
Capability `interface`. No change to search or the Markdown format. A transfer is a snapshot, with no ongoing sync.
