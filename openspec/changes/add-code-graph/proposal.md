# Proposal: Code graph

## Why
Agents spend many tokens on reading files to answer "who calls this" and "what breaks if I change it".

## What Changes
- `recall import --code <folder>`: Tree-sitter finds definitions and references; they become records of kind `symbol` with `calls` and `defined_in` links.
- `trace` then answers both questions with no new command.
- Start with Rust, Go, Python and TypeScript.

## Limits
Tree-sitter reads syntax, not types. Two functions with the same name cannot always be told apart, so answers must say "possible caller".

## Impact
New capability `code-graph`. Gate in `docs/roadmap.md`, step 0.5.
