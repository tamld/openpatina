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
