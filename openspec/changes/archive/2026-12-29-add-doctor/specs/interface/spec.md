# Changes to Interface

## ADDED Requirements

### Requirement: The setup of the agents can be checked
The system SHALL say for each installed client whether the memory is in its settings, starts and answers, and whether the client reads the reminder. It MUST NOT change settings unless told to, and MUST exit with a failure code when something is wrong.

#### Scenario: A client without the memory
- **WHEN** codex is installed and its settings do not name the memory
- **THEN** `recall doctor` names what is missing and how to add it, and changes no file

#### Scenario: The settings start something else
- **WHEN** the entry names another program or other words
- **THEN** it is named, and it is not started

#### Scenario: The client keeps a variable to itself
- **WHEN** `RECALL_HOME` is set in the shell and codex does not pass it on
- **THEN** the report says that the agent uses another memory

### Requirement: Missing parts are added, never replaced
With `--fix` the system SHALL add a missing entry through the client's own command and a missing reminder at the end of the instruction file, and MUST check the result. It MUST NOT change an entry that is there.

#### Scenario: Run twice
- **WHEN** `recall doctor --fix` runs a second time
- **THEN** no file changes

#### Scenario: The client does not do it
- **WHEN** the command of the client fails, or ends well without adding anything
- **THEN** the report says so and the exit code is a failure

#### Scenario: A new file would hide another one
- **WHEN** opencode has no `AGENTS.md` for all projects and reads `~/.claude/CLAUDE.md` instead
- **THEN** no `AGENTS.md` is made, and the report says why
