# For agents

**Where you are:** the source of OpenPatina, a command line tool named `recall`. It gives agents a memory of decisions: what was chosen, while which conditions hold, and how it went.

**What brought you here?**

| You want to | Do this |
|---|---|
| Use the memory in some project | `recall guide` explains all commands and shows what is open in that project. No `recall`? Ask your user before you install it; the commands are in [README.md](README.md#try-it) |
| Tell your user whether it fits | [README.md](README.md): "Does it help?", "Is it for you?", "Limits". Do not leave out the limits |
| Set it up in an agent | `recall doctor` says what is missing and changes no settings. Ask your user before `recall doctor --fix`: it adds to the settings of their clients. By hand: `recall mcp --config <claude, codex or opencode>`, `recall hook --config claude` |
| Know why something is the way it is | Read [docs/decisions](docs/decisions/). To search them, run `recall import docs/decisions --project openpatina` once, then `recall ask "<keywords>"` |
| Change this repository | The rules below |

**Why it is worth a call:** a note that was right can be wrong today, and it will not tell you. A record of `recall` names what to check. You are the one who can check it.

## Rules for changes here

- Read `docs/philosophy.md` first. It decides design arguments.
- Behaviour is specified in `openspec/specs`. Before you build something new or change behaviour, propose it in `openspec/changes/<name>` (proposal, tasks, spec delta). Typos, wording and bug fixes need no proposal. When it is done, merge the delta into the spec and move the folder to `openspec/changes/archive`.
- Names and version numbers: `docs/naming.md`. A new feature raises the third number only. Release: see `CONTRIBUTING.md`. The repository is public: read every line of a diff as a stranger would.
- Before a commit that touches code: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. Before every commit: `scripts/check.sh`.
- `docs/ci.md` says what CI checks and why. Never weaken a check to get a change through; fix the cause or ask.
- A change to search needs new numbers from `examples/load.rs` and `examples/accuracy.rs`.
- A change to fields or word rules needs a new `FOLDER` name in `src/index.rs`.
- Files stay under 200 lines. English only. No tool names in commit messages.
- No real notes, host names, addresses or keys in this repository. Question sets from private notes go into `local/`, which Git ignores.
