# Delta for Search

## ADDED Requirements

### Requirement: Same meaning in other words
The system SHALL also find records that share the meaning of the question but not its words, when the vector file is installed.

#### Scenario: Synonym
- **WHEN** a question says "password" and the only fitting record says "credential"
- **THEN** that record is in the results

#### Scenario: Vector file is missing
- **WHEN** no vector file is installed
- **THEN** word search works as before
