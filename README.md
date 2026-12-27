# agent-recall

[![ci](https://github.com/tamld/agent-recall/actions/workflows/ci.yml/badge.svg)](https://github.com/tamld/agent-recall/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/tamld/agent-recall)](https://github.com/tamld/agent-recall/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**Your agents record why something was decided and when it stops being true. The next agent checks that before it repeats the decision.**

Most memory tools hand an agent what was said earlier. That goes wrong when the world has changed since: the note still sounds right. `recall` stores a decision together with the conditions it depends on, its trade-off, and how it turned out.

## Example

An agent decides to keep the job queue in SQLite, because the app runs on one server. Later another agent, in another tool, is asked to work on the queue (output shortened):

```
$ recall ask job queue
[D-20261227-keep-the-job-queue-in-sqlite] Keep the job queue in SQLite (active)
  trade_off: Only programs on the same server can write to the queue.
  applies_when:
  - when: The app runs on one server
    check: cat deploy/hosts
```

The agent looks at `deploy/hosts` and finds two servers. The old decision no longer holds. It tries to store a new one:

```
$ recall decide redis.json
recall: nothing stored: an active decision may be about the same thing
  [D-20261227-keep-the-job-queue-in-sqlite] Keep the job queue in SQLite
Read it, then send yours again with one of these:
  "supersedes_reason": "expired"     it was right, its conditions ended
  "supersedes_reason": "was_wrong"   it was never right
  "coexists_with": [...]             both hold, each under its own conditions
```

`recall` finds such an older decision by comparing words: 8 of 10 in our test, with one false alarm in 10. When a decision goes wrong, `recall used <id> failed "why"` puts that in front of the next agent.

Does this change what agents do? In a test with four models, 16 of 39 answers were right without a memory and 39 of 40 with the `recall` hook. A plain folder of decision files got 34 of 40. [Details and limits](#does-it-help)

## How it works

- **One program, no service.** Each command opens a database file in your user folder, answers in milliseconds ([measured](#measured)), and ends. Agents on the same machine share the memory because they open the same file.
- **No model, no network, no account.** `recall` compares words and checks that the fields are filled in. It does not judge whether a decision is good, and it never runs a `check`: the agent does.
- **For every agent that can run a command.** There is also an MCP server, a skill, and a hook. Tried with Claude Code, codex and opencode; each needs a one-time setup, see below.

## Install

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/tamld/agent-recall/main/scripts/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/tamld/agent-recall/main/scripts/install.ps1 | iex
```

Both compare the SHA-256 checksum and install nothing when it is wrong. By hand: take a file from the [releases](https://github.com/tamld/agent-recall/releases) and check it with `checksums.txt`. With `gh attestation verify <file> -R tamld/agent-recall` you see that it was built from this source. The programs carry no Apple or Microsoft certificate, so a file downloaded with a browser may be questioned by the system.

From source, with Rust 1.89 or newer: `cargo install --locked --git https://github.com/tamld/agent-recall`

## Connect your agents

```sh
recall skill --install ~/.claude/skills   # or ~/.codex/skills
recall mcp --config claude                # prints the setup for a client: claude, codex, opencode
recall hook --config claude               # optional: adds a matching decision to your request, at most two
```

`--config` only prints; you decide what goes into your settings. Also copy the reminder that `recall mcp --config` prints into your `AGENTS.md` or `CLAUDE.md`: without it most agents do not ask.

The hook was tried inside Claude Code. It also prints a setup for codex, which runs a new hook only after you have trusted it there; that has not been tried yet.

## Use

```sh
recall guide                    # when to use which command, and what is open in this project
recall import ~/notes --project notes
recall ask proxy timeout --kind decision
recall decide --example > d.json && recall decide d.json
recall used D-20261227-use-sqlite-for-the-job-queue failed "the queue file was locked under load"
recall trace D-20261227-use-sqlite-for-the-job-queue --back
```

Every command has `--help` with examples and takes `--json`. Errors say how to fix them.

A project is the nearest folder with a Git repository. An optional `.recall.json` there sets its name and where decisions are kept as Markdown, so that Git carries them to other machines:

```json
{"project": "homelab", "decisions": "docs/decisions"}
```

## Does it help?

The claim: **an agent reaches the right outcome more often with recall than without, whichever model it is.** Same questions, only the final answer counts, right answers of 10 per cell:

| Model | No memory | Decision files | recall over MCP | recall as a hook |
|---|---|---|---|---|
| codex (gpt-6.1-terra) | 4 | 10 | 10 | 10 |
| Claude Haiku 5.5 | 4 | 10 | 10 | 10 |
| nemotron-3.5-super-vl-120b | 5 of 9 | 9 | 8 | 10 |
| nemotron-3.5-lightning-30b | 3 | 5 | 5 of 9 | 9 |
| **All** | **16 of 39** | **34 of 40** | **33 of 39** | **39 of 40** |

The hook makes the difference: weaker models do not open a memory that they are only told about. Over MCP, recall did no better than a folder of decision files with a line that points to it. All cases are made up and few. Details and failures: [evals](evals/).

## Measured

One million records, Apple M4 with 10 cores, each agent session its own process, 10% writes:

| Load | Search, median | Search, 95% under | Lost writes |
|---|---|---|---|
| 32 sessions, about 1,400 operations per second | 1.6 to 3.4 ms | 6.0 ms | 0 |
| 100 sessions, about 1,100 operations per second | 1.6 to 3.4 ms | 5.8 ms | 0 |
| 32 sessions with no pause, all cores busy | 3.2 to 7.5 ms | 48 ms | 0 |
| 32 sessions, 16 of them killed on the way | 1.6 to 3.2 ms | 5.7 ms | 0 |

The program is 8 MB and one command uses about 7 MB of memory. How to repeat it: [docs/architecture.md](docs/architecture.md#measurements).

## Limits today

- `recall` cannot know that the world changed. It says what must be measured; the agent measures.
- It compares words when it looks for an older choice on the same subject. On 20 pairs that were not used to write the rule it found 8 of 10 and asked once without need ([evals](evals/)).
- Some models do not ask even when told to, and their size does not tell which. The hook helps there. For the others put the lines that `recall mcp --config <client>` prints into the instruction file of the agent.
- Search matches words, not meaning. In our 42 English questions the right note was in the top five 81% of the time. Vietnamese questions about English notes: 4 of 10.
- Records are stored as plain text, and there is no check for secrets yet. Anyone who can read your files can read them, and so can every agent that asks. See [SECURITY.md](SECURITY.md).
- One machine. There is no sync.

## More

[Evidence](evals/) · [Philosophy](docs/philosophy.md) · [Architecture](docs/architecture.md) · [Feature map](docs/feature-map.md) · [Roadmap](docs/roadmap.md) · [Research](docs/research.md) · [Security](docs/security.md) · [Specs](openspec/) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

MIT license.
