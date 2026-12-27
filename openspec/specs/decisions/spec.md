# Decisions Specification

## Purpose
Remember choices together with the context that made them right.

## Requirements

### Requirement: Context is required
The system MUST refuse a decision that lacks a title, choice, reason, trade-off, conditions, rejected options, evidence, or who decided.

#### Scenario: Several parts are missing
- **WHEN** an agent records a decision without conditions and without rejected options
- **THEN** nothing is stored and the error names every missing part

### Requirement: Owner decisions carry the words of the owner
The system MUST refuse a decision marked as made by the owner without an evidence entry that starts with `owner:`.

#### Scenario: Agent claims an owner decision
- **WHEN** `decided_by` is `owner` and no such entry exists
- **THEN** the decision is refused

### Requirement: Replaced decisions stay visible
The system SHALL mark a replaced decision as superseded and link the new one to it.

#### Scenario: Old decision is found
- **WHEN** a search returns a superseded decision
- **THEN** the answer says not to follow it and how to find the newer one

### Requirement: Files give the same memory
The system SHALL give the same decision, status and links when its Markdown file is imported into an empty store.

#### Scenario: New machine
- **WHEN** a folder of decision files is imported into an empty store
- **THEN** active and superseded decisions are the same as before
