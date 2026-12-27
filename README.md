# agent-recall

Fast local memory for AI agents. One small program, `recall`: a command line tool, an MCP server, and a skill.

It keeps two things apart that agents tend to mix up:

- **Knowledge** holds until it is disproved.
- **A decision** was right only under its conditions. `recall` refuses to store one without its conditions, its trade-off, the reason, and the options that lost.

Searches need no model, no network, and no background service.

## Install

Ready-made files for macOS (Apple silicon), Linux and Windows are in the releases:

```sh
gh release download -R tamld/agent-recall -p '*aarch64-apple-darwin*'   # or x86_64-unknown-linux-musl, x86_64-pc-windows-msvc
shasum -a 256 -c *.sha256 && tar -xzf recall-*.tar.gz && mv recall-*/recall ~/.local/bin/
```

Or build it, with Rust 1.88 or newer:

```sh
./scripts/install.sh            # builds and copies `recall` to ~/.local/bin
recall skill --install ~/.claude/skills
recall mcp --config claude      # prints the setup line for a client: claude, codex, opencode
```

## Use

```sh
recall guide                    # when to use which command; written for agents
recall import ~/notes --project notes
recall ask proxy timeout --kind decision
recall decide --example > d.json && recall decide d.json
recall trace D-20261227-use-sqlite-for-the-job-queue --back
```

Every command has `--help` with examples and takes `--json`. Errors say how to fix them.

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

- Search matches words, not meaning. In our 42 English questions the right note was in the top five 81% of the time. Vietnamese questions about English notes: 4 of 10.
- Records are stored as plain text, and there is no check for secrets yet. See [docs/security.md](docs/security.md).
- One machine. There is no sync.

## More

[Philosophy](docs/philosophy.md) · [Architecture](docs/architecture.md) · [Feature map](docs/feature-map.md) · [Roadmap](docs/roadmap.md) · [Research](docs/research.md) · [Security](docs/security.md) · [Specs](openspec/)
