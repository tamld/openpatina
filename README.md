<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/banner-dark.svg">
  <img src="docs/images/banner-light.svg" alt="OpenPatina. Old decisions rust. Yours can grow a patina. Decision memory for AI coding agents, written in Rust.">
</picture>

[![ci](https://github.com/tamld/openpatina/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tamld/openpatina/actions/workflows/ci.yml)
[![release](https://github.com/tamld/openpatina/actions/workflows/release.yml/badge.svg?event=push)](https://github.com/tamld/openpatina/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Your coding agent finds a note: "Keep the job queue in SQLite." It was right when it was written. Is it still?

OpenPatina gives agents a memory that can answer. Each decision is stored with the conditions it depends on, what it gives up, and how it turned out. The next agent, in any tool on the same machine, checks the conditions before it repeats the decision. The command is `recall`.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/why-dark.svg">
  <img src="docs/images/why-light.svg" alt="Left: a plain note says keep the job queue in SQLite. Later there are two servers, the next agent repeats the note, and jobs are lost. Right: the same decision with the condition that the app runs on one server. The next agent checks, finds two servers, decides again, and the old decision is marked expired.">
</picture>

**Where do you want to go?** [Try it](#try-it) · [See if it helps](#does-it-help) · [Know its limits](#limits) · [You are an agent](AGENTS.md)

## What it looks like

This is real output, shortened. An agent is asked to work on the queue and looks first:

```
$ recall ask job queue
[D-20261227-keep-the-job-queue-in-sqlite] Keep the job queue in SQLite (active)
  trade_off: Only programs on the same server can write to the queue.
  applies_when:
  - when: The app runs on one server
    check: cat deploy/hosts
```

It reads `deploy/hosts`, finds two servers, and chooses Redis. `recall` does not let the old decision stand next to the new one unnoticed:

```
$ recall decide redis.json
recall: nothing stored: an active decision may be about the same thing
  [D-20261227-keep-the-job-queue-in-sqlite] Keep the job queue in SQLite
Read it, then send yours again with one of these:
  "supersedes_reason": "expired"     it was right, its conditions ended
  "supersedes_reason": "was_wrong"   it was never right
  "coexists_with": [...]             both hold, each under its own conditions
```

Here the agent answers `expired`, and Redis becomes the active decision. Whoever sees later how it went reports it with `recall used`. When the topic comes up again, that result stands at the top of the decision:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/loop-dark.svg">
  <img src="docs/images/loop-light.svg" alt="The loop: 1 ask before a choice, 2 the agent measures whether the conditions still hold, 3 act and note the effect, 4 decide, 5 report whether it worked or failed. The next agent sees the result first.">
</picture>

## Try it

**1. Install.** One program, nothing else needed.

```sh
# macOS and Linux
curl -fsSL https://raw.githubusercontent.com/tamld/openpatina/main/scripts/install.sh | sh
```

```powershell
# Windows
irm https://raw.githubusercontent.com/tamld/openpatina/main/scripts/install.ps1 | iex
```

**2. Store a first decision and find it again.** Run this inside a project. There is one memory per user and machine; it keeps projects apart.

```sh
recall decide --example > decision.json    # change it to a real choice of yours
recall decide decision.json
recall ask queue
```

**3. Connect your agents.** `doctor` looks at Claude Code, codex and opencode: is the memory in their settings, does it answer, are they told to ask it? With `--fix` it adds what is missing and leaves the rest alone.

```sh
recall doctor                     # changes no settings
recall doctor --fix               # adds the MCP server and a line in the instruction file for all your projects
```

By hand: the first two print the setup, the third writes one file, `openpatina/SKILL.md`, into the folder you name.

```sh
recall mcp --config claude         # tools for claude, codex or opencode, and a line for your AGENTS.md
recall hook --config claude        # puts a matching decision in front of a request, at most two
recall skill --install ~/.claude/skills
```

Start with MCP. An agent that asks chooses the search words itself, so it finds a decision also when the request only says "do this ticket", or is written in another language. The hook sees nothing but the words of the request. Add it when your model does not ask by itself; smaller ones often do not. For codex the hook is printed too, but it has not been tried there yet. For opencode there is none so far.

<details>
<summary>Other ways to install, and how to check a download</summary>

- **By hand:** take a file from the [releases](https://github.com/tamld/openpatina/releases) and compare it with `checksums.txt`. The installers above do this and install nothing when it is wrong.
- **Where it was built:** `gh attestation verify <file> -R tamld/openpatina`
- **From source,** with Rust 1.90 or newer: `cargo install --locked --git https://github.com/tamld/openpatina`
- **Certificates:** the programs carry none from Apple or Microsoft, so the system may question a file that a browser downloaded.

</details>

## Does it help?

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/outcome-dark.svg">
  <img src="docs/images/outcome-light.svg" alt="Right answers of four models together: no memory 16 of 39, folder of decision files 34 of 40, recall over MCP 33 of 39, recall as a hook 39 of 40.">
</picture>

- **A plain folder of decision files already does a lot.** Over MCP, `recall` was no better than that.
- **The hook does better than the folder** because it does not wait for the agent to look. Smaller models often do not look.
- **That holds only when the request names the subject.** When it just points to a ticket, the hook stayed silent and gave 14 right results of 24, and MCP gave 46 of 48 (DeepSeek). In Claude Code, agents with MCP read the right decision before their first change in 69 of 72 runs, and followed it in 50.
- **We wrote the questions ourselves.** They show that the idea can work, not that it will in your project. Models, method and failures: [evals](evals/).

## Is it for you?

| Yes, if | Rather not, if |
|---|---|
| Several agents or many sessions work on the same projects | You want every conversation recorded and searchable |
| Choices keep being reopened, or repeated after they stopped being true | A few decision files in one repository are enough |
| You want it local: no account, no model, no network, no service | You need a memory shared by a team; there is no sync |

## Limits

- **It cannot know that the world changed.** It says what to check. The agent checks.
- **It compares words, not meaning.** It found the older decision on the same subject in 8 of 10 test pairs, with 1 false alarm in 10. The right note was in the top five for 34 of 42 English questions, and for 4 of 10 Vietnamese questions about English notes. An agent that asks over MCP chooses English words itself, and was right on 10 of 12 Vietnamese tickets.
- **It does not look for secrets yet.** Records are plain text, and every agent that asks can read them. Read [SECURITY.md](SECURITY.md) first.

Speed, measured by us on one machine (Apple M4), with one million records and 100 sessions at once: 95% of searches took under 6 ms. [Repeat it yourself](docs/architecture.md#measurements).

## Find your way

| Question | Page |
|---|---|
| Why does it work this way? | [Philosophy](docs/philosophy.md) |
| How is it built, and how fast is it? | [Architecture](docs/architecture.md) |
| How do I move my memory to another machine? | [Export and import](docs/transfer.md) |
| What can it do today? What comes next? | [Feature map](docs/feature-map.md), [roadmap](docs/roadmap.md) |
| How was it tested? | [Evidence](evals/) |
| What did we decide, and under which conditions? | [Our own decisions](docs/decisions/), kept with `recall` |
| How can I help? | [Contributing](CONTRIBUTING.md) |

**The name.** Rust flakes off and lets the iron below go on rusting. Patina, the green layer on old copper, protects the metal under it. Age does one or the other to a decision too. It depends on what you keep with it.

MIT license.
