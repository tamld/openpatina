# Interface Specification

## Purpose
Let an agent use the tool correctly on first contact, from a shell, a skill, or MCP.

## Requirements

### Requirement: The tool explains itself
The system SHALL explain when to use each command without a README.

#### Scenario: First contact
- **WHEN** an agent runs `recall guide`
- **THEN** it learns which command fits which need, how to read an answer, and what not to store
- **AND** no data folder is created

### Requirement: Nothing is left unexplained
The system MUST describe every command, every argument and every MCP field in its own help or schema.

#### Scenario: New argument
- **WHEN** an argument without a description is added
- **THEN** a test fails

### Requirement: Errors say what to do
The system SHALL exit with a failure code and name the next step when a command cannot be done.

#### Scenario: Broken line in a batch
- **WHEN** line 2 of a batch is not valid
- **THEN** the error names line 2 and nothing of the batch is stored

### Requirement: Decisions and knowledge are separate
The system MUST show decisions with their conditions in one group and knowledge in another.

#### Scenario: Both match
- **WHEN** a question matches a decision and a note
- **THEN** they are shown under different headings

### Requirement: Same abilities everywhere
The system SHALL offer asking, reading, tracing, adding, deciding and reporting use as MCP tools and as commands.

#### Scenario: Agent without a shell
- **WHEN** an agent can only use MCP
- **THEN** it can do all six

### Requirement: Reading works in a sandbox
The system SHALL answer searches when the data folder can be read but not changed, and MUST refuse writes there with a hint.

#### Scenario: Agent sandbox
- **WHEN** an agent may read the data folder but not write to it
- **THEN** `recall ask` answers from the index and the newest records
- **AND** `recall add` fails and names the MCP tools as the way to write

### Requirement: The project is known
The system SHALL take the project from the folder in which it is started, and MUST NOT write outside of that folder because of a settings file in it.

#### Scenario: Settings lead outside
- **WHEN** `.recall.json` names a folder outside of the project, by its text or through a link
- **THEN** the command fails and nothing is written

### Requirement: Nothing found is explained
The system SHALL tell a name that does not exist from a question without a match.

#### Scenario: Misspelled project
- **WHEN** a search names a project that has no records
- **THEN** the answer says that it does not exist and lists known ones

### Requirement: Answers stay short
The system SHALL keep an answer near 4 KB in every format, and MUST say when a record was shortened.

#### Scenario: Huge record
- **WHEN** a found decision has thousands of lines
- **THEN** the answer shows the choice and the first conditions, and says how many lines are missing

### Requirement: Decisions can arrive without a question
The system SHALL offer a hook that adds fitting decisions to a request, and MUST stay silent when none fits. It MUST NOT stop a request.

#### Scenario: A decision fits
- **WHEN** a request shares its subject with a stored decision
- **THEN** at most two decisions are added, with their conditions and warnings

#### Scenario: The memory does not exist
- **WHEN** nothing was stored yet
- **THEN** the hook ends without output, and creates nothing

#### Scenario: The memory is broken
- **WHEN** the store or the event of the client cannot be read
- **THEN** the request goes on, and the user is told that no decision was looked up

#### Scenario: Paths of the user
- **WHEN** a request contains a path through the user's own folder, and a decision names the user
- **THEN** the name in the path does not count as a shared subject

### Requirement: Conditions that cannot be measured
The answer SHALL say that such a decision is followed and that the unchecked condition is named.

#### Scenario: Condition in plain words
- **WHEN** a decision holds while "the old router is in use" and nothing shows whether it is
- **THEN** the reader is told to follow the decision and to say what was not checked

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

### Requirement: Move a memory
The system SHALL export one consistent, versioned plain text snapshot and take it over atomically.

#### Scenario: Another writer is active
- **WHEN** an export runs during writes
- **THEN** the records, links and dated uses come from one SQLite snapshot
- **AND** a transfer into an empty store gives the same bytes on export, including repeated uses

#### Scenario: One project
- **WHEN** the caller names a project
- **THEN** only its records and uses are exported and outward links are kept and named
- **AND** if the project has no records the command fails without replacing a backup

#### Scenario: Export to a file
- **WHEN** export writes a file
- **THEN** it warns that secrets are not filtered and replaces a file only with `--force`

#### Scenario: Transfer again
- **WHEN** a record matches one here
- **THEN** it is counted as skipped and only missing occurrences of uses are added

#### Scenario: Conflict or broken input
- **WHEN** an id has different content, a write fails, the version is unknown or the file is incomplete
- **THEN** the command fails, names the problem and leaves the memory unchanged

#### Scenario: The old path exists here
- **WHEN** a record has a source path from an export
- **THEN** the path survives as data and gives no permission to write to the local file
