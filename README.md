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

It is a command line tool that an agent uses on purpose, not a service that watches. One small program, `recall`: command line, MCP server and skill. No model, no network, nothing in the background.

## Install

Ready-made files for macOS (Apple silicon), Linux and Windows are in the releases:

```sh
gh release download -R tamld/agent-recall -p '*aarch64-apple-darwin*'   # or x86_64-unknown-linux-musl, x86_64-pc-windows-msvc
shasum -a 256 -c *.sha256 && tar -xzf recall-*.tar.gz && mv recall-*/recall ~/.local/bin/
```

Or build it, with Rust 1.89 or newer:

```sh
./scripts/install.sh            # builds and copies `recall` to ~/.local/bin
recall skill --install ~/.claude/skills
recall mcp --config claude      # prints the setup line for a client: claude, codex, opencode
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

## Measured

One million records, Apple M4 with 10 cores, each agent session its own process, 10% writes:

| Load | Search, median | Search, 95% under | Lost writes |
|---|---|---|---|
| 32 sessions, about 1,300 operations per second | 1.6 to 3.3 ms | 5.8 ms | 0 |
| 100 sessions, about 1,000 operations per second | 1.7 to 3.5 ms | 6.1 ms | 0 |
| 32 sessions with no pause, all cores busy | 2.8 to 6.7 ms | 41 ms | 0 |
| 32 sessions, 16 of them killed on the way | 1.5 to 3.3 ms | 5.7 ms | 0 |

The program is 8 MB and one command uses about 7 MB of memory. How to repeat it: [docs/architecture.md](docs/architecture.md#measurements).

## Limits today

- `recall` cannot know that the world changed. It says what must be measured; the agent measures.
- It compares words when it looks for an older choice on the same subject. On 20 pairs that were not used to write the rule it found 8 of 10 and asked once without need ([evals](evals/)).
- It only helps an agent that asks. Put the line that `recall mcp --config` prints into the instruction file of the agent.
- Search matches words, not meaning. In our 42 English questions the right note was in the top five 81% of the time. Vietnamese questions about English notes: 4 of 10.
- Records are stored as plain text, and there is no check for secrets yet. See [docs/security.md](docs/security.md).
- One machine. There is no sync.

## More

[Evidence](evals/) · [Philosophy](docs/philosophy.md) · [Architecture](docs/architecture.md) · [Feature map](docs/feature-map.md) · [Roadmap](docs/roadmap.md) · [Research](docs/research.md) · [Security](docs/security.md) · [Specs](openspec/)
