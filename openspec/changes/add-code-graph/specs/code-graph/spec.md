# Delta for Code Graph

## Purpose
Answer questions about the structure of source code without reading whole files.

## ADDED Requirements

### Requirement: Callers of a function
The system SHALL list the places that may call a function, with file and line.

#### Scenario: Name is not unique
- **WHEN** two functions share a name
- **THEN** each result is marked as possible, not as certain
