# Delta for Interface

## ADDED Requirements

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
