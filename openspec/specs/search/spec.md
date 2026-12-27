# Search Specification

## Purpose
Find earlier decisions and knowledge fast, with many agent sessions at work on one machine.

## Requirements

### Requirement: Written records are found at once
The system SHALL return a stored record in any search that starts after the write returned.

#### Scenario: Search right after a write
- **WHEN** a session stores a record and another session searches for a word in it
- **THEN** the record is in the results, whether or not the index has it yet

### Requirement: Readers do not wait for the index
The system SHALL answer from the current index and the newest records while another process updates the index.

#### Scenario: Bulk load is running
- **WHEN** more records wait for the index than a search may look through
- **THEN** the answer says how many records it could not look at

### Requirement: No lost writes
The system SHALL keep every confirmed write when processes run in parallel or are killed.

#### Scenario: Half of the sessions are killed
- **WHEN** 16 of 32 writing sessions are killed without warning
- **THEN** every write that was confirmed is stored and can be found

### Requirement: Scope
The system SHALL limit results to the given project, host, task, kind and status.

#### Scenario: Two projects use the same words
- **WHEN** a search names one project
- **THEN** no record of the other project is returned

### Requirement: Search needs no model and no network
The system MUST give the same answer for the same question and data, without a model or a network.

#### Scenario: Offline
- **WHEN** the machine has no network
- **THEN** all commands work as before
