# Changelog

## 0.2.4 - 2027-01-01
Move a memory to another machine with `recall export memory.jsonl` and `recall import --jsonl memory.jsonl`.

- The file keeps links and every reported use. With `--project`, export names links that point outside the file. Secrets are not filtered.
- A conflict stops the whole import. Taking over the same file again adds nothing twice. Transferred paths stay as references and cannot direct writes to local decision files.

## 0.2.3 - 2026-12-29
The agents on a machine can be checked and connected with one command.

- `recall doctor` checks for Claude Code, codex and opencode whether the memory is in their settings, starts and answers, and whether they are told to ask it. `recall doctor --fix` adds what is missing through the clients' own commands. It replaces nothing.
- Codex does not pass `RECALL_HOME` on, so its agents could use another memory than your shell. `recall doctor` finds that; with `--fix` a new entry names the folder.

## 0.2.2 - 2026-12-29
A decision can name what it rests on, and the advice how to connect an agent has changed.

**Connect MCP first.** When a request only points to a ticket, agents with the MCP server gave 46 right results of 48, and with the hook on the request 14 of 24, as many as one can expect without a memory. In Claude Code, agents with MCP read the right decision in 69 of 72 runs. The hook stays useful for models that do not ask by themselves. Models, limits and what did not work: [evidence](https://github.com/tamld/openpatina/blob/main/evals/README.md#a-request-that-only-points-to-a-ticket-deliverypy).

- `because_of` names the earlier decisions that a decision rests on. When one of them, or one further up, was replaced, `ask`, the hook and `guide` say so. The decision stays active: the reader checks it.
- The hook leaves the user's own folder out of the comparison. A decision that named the user used to fit every request with a path in it.
- When the hook cannot read the memory, it says so to the user. Until now it wrote to standard error, which clients do not show.
- On Windows, `decide` and `used` print the path of a file as `D:\...`, no longer as `\\?\D:\...`.

## 0.2.1 - 2026-12-28
First public release, under a new name: agent-recall is now OpenPatina, because several other projects use the old name. The command stays `recall`.

**When you come from an earlier version:** the data folder, the skill and the MCP server are now called `openpatina`. Rename the folder `agent-recall` in your data folder, or set `RECALL_HOME` to it.

- Files for macOS (one for Apple silicon and Intel), Linux and Windows (x86-64 and ARM64 each). Nothing has to be installed first.
- `checksums.txt` for all files, signed; build attestation and list of parts (SBOM).
- Installers for a shell and for PowerShell that refuse a wrong checksum. A failed update leaves the working program in place.

**Fixed,** most of it found by letting other models attack the code before the release:

- `import` of another repository could replace or remove a decision with the same id. The stored one now stays, and the output names what was not imported. Facts that only name a file as their source are no longer removed either.
- `add` could replace a decision, or a fact of the same day with the same title.
- Two files with the same id in one folder replaced each other at every import. The second one is now named.
- Building from source needs Rust 1.90, not 1.89.
- A decision whose header was written by hand could come back as active after it was replaced.
- `import` lost `coexists_with` links and the second of two equal results.
- `guide` says when a project has decision files that are not in the memory yet, for example after a clone.
- A review date in a prepared file could put control characters and false lines into an answer.
- The MCP server ended at a line that was not valid text.
- The printed setup was unsafe when the path of the program contained `$` or a backtick.
- A read-only data folder given as a relative path was not found. A record could be read with the links of its next version.

## 0.2.0 - 2026-12-27
The memory loop: record, reuse, change.

- `used` takes `worked` and `failed`. `ask` shows results; before, they were stored and never shown. Results also go into the Markdown file of the decision and come back with `import`.
- A condition can carry a `check` that a later agent reads and runs. `ask` says when `review_by` has passed.
- `supersedes` needs `supersedes_reason`: `expired` or `was_wrong`. A decision can be replaced only once.
- `decide` refuses a second active decision on the same subject until the writer says what became of the first (`supersedes` or `coexists_with`).
- The project comes from the Git folder. `.recall.json` sets a name and a folder for decision files. `guide` and the MCP instructions show what is open there.
- Replaced decisions come after active ones. An unknown project is named as such. An answer stays near 4 KB, also with `--json`.
- The reminder for instruction files also covers advice and results. One model asked the memory in 10 of 12 requests for advice, before in 3 of 11; another one still ignores it. Codex then attached good and bad news to the decision in 12 of 12 runs, before in 3 of 12.
- `recall hook`: Claude Code can put fitting decisions in front of a request. Off until the user adds it. The setup for codex is printed too, but was not tried inside codex.
- An answer says what to do when a condition cannot be measured: follow the decision and name it. Before, codex dropped such decisions.
- One lock for steps that look first and write later. It closes three races that could lose a decision or a result.
- Titles with several lines, floods and links out of a repository are refused.

**Changed for callers:** `ask --json` has `status`, `decisions`, `knowledge`, `next`. With `--json`, errors are JSON on standard output, with a `code`. `supersedes` alone is refused.

## 0.1.2 - 2026-12-27
First version with ready-made files for macOS (Apple silicon), Linux and Windows. Every argument and every MCP field has a description. 0.1.0 and 0.1.1 were tagged but not published.

## 0.1.0 - 2026-12-27
First usable version: `ask`, `get`, `trace`, `decide`, `used`, `add`, `rm`, `import`, `status`, `reindex`, `guide`, `skill`, `mcp`. Load and accuracy programs. Searching also works where the data folder may only be read, for example in an agent sandbox.
