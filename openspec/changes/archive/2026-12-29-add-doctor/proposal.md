# Proposal: Check and complete the setup of the agents

## Why
MCP and the reminder have to be in place for every client, each with its own files. Nobody sees when one is missing: the agent simply never asks. The program could only print the setup, and a user with three clients had six places to edit by hand.

## What Changes
- `recall doctor` looks at claude, codex and opencode: is the server in the settings, does it start and answer, does a file that the client reads carry the reminder, do all use one memory. It changes no settings.
- `recall doctor --fix` adds what is missing. The server goes in through the client's own command, the reminder at the end of the instruction file for all projects. Nothing is replaced or removed.
- Until now the program only printed settings. That stays so for `--config`; writing needs the word `--fix`.

## Measured before
- `codex mcp add` and `opencode mcp add` replace an entry of the same name without a word. So they are called only when there is none.
- `opencode mcp list --standalone` listed nothing although the settings were right. So `opencode debug config` is read.

- Codex starts a server with a fixed list of variables. `RECALL_HOME` is not among them, so an agent used another memory than the shell, and nothing said so. opencode passes on what it was started with, which for its background service is not the shell of today.
- codex and opencode both show the instructions of a server to the model, but only when the server has tools.

So the doctor starts the memory with the variables that the client passes on, and compares the folder with that of the shell. When it is not the usual one, `--fix` writes it into the settings.

## Differences between systems

| System | What differs | What is done |
|---|---|---|
| Windows | npm installs `.cmd` files; every program knows the user's PATH | Endings are tried; the settings get the name `recall`, which survives a move |
| macOS | Programs started from a window do not know the PATH of the shell | The settings get the full path |
| macOS, Linux | Homebrew and others put a link on PATH that points to a folder with the version in its name | The path of the link is used, not its target |
| Linux inside Windows (WSL) | PATH also has the clients of Windows, with settings of their own | They are left out; run `recall doctor` in Windows for them |
| All | Files with Windows line ends, or not in UTF-8 | The line ends are kept; other encodings are refused |

## Limits
Whether an agent asks is up to the model. The doctor does not measure it; `evals/` does.

## Impact
Capability `interface`. No change to the store.
