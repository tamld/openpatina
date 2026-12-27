# agent-recall

Memory for AI agents: what was chosen, under which conditions, and how it went.

A note says "we run no web application firewall, the server lacks memory". A month later the server has more memory, and the next agent still repeats the note. `recall` keeps the condition with the choice, tells the next agent to measure it first, asks what became of the old choice when a new one is made, and shows what went wrong last time.

```
 before a choice        recall ask      -> earlier choices, their conditions, REPLACED / OVERDUE / FAILED
 the agent measures     (its own work)     recall shows the check, it never runs it
 after it acted         recall used     -> followed, changed_plan, not_applicable
 a new choice           recall decide   -> refused without context, or when an old choice is still open
 weeks later            recall used     -> worked, failed: the next agent sees it
```

It is a command line tool, not a service that watches. One small program, `recall`: command line, MCP server, skill, and a hook that puts fitting decisions in front of a request. No model, no network, nothing in the background.

## Install

Ready-made files for macOS (Apple silicon), Linux and Windows are in the releases:

```sh
gh release download -R tamld/agent-recall -p '*aarch64-apple-darwin*'   # or x86_64-unknown-linux-musl, x86_64-pc-windows-msvc
shasum -a 256 -c *.sha256 && tar -xzf recall-*.tar.gz && mv recall-*/recall ~/.local/bin/
```

The hook was tried inside Claude Code. It also prints a setup for codex, which runs a new hook only after you have trusted it there; that has not been tried yet.

Or build it, with Rust 1.89 or newer:

```sh
./scripts/install.sh            # builds and copies `recall` to ~/.local/bin
recall skill --install ~/.claude/skills
recall mcp --config claude      # prints the setup line for a client: claude, codex, opencode
recall hook --config claude     # optional: decisions arrive without being asked for
```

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
- Records are stored as plain text, and there is no check for secrets yet. See [docs/security.md](docs/security.md).
- One machine. There is no sync.

## More

[Evidence](evals/) · [Philosophy](docs/philosophy.md) · [Architecture](docs/architecture.md) · [Feature map](docs/feature-map.md) · [Roadmap](docs/roadmap.md) · [Research](docs/research.md) · [Security](docs/security.md) · [Specs](openspec/)
