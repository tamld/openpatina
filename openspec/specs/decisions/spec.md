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
- **AND** results that were reported as `worked` or `failed` are there too

### Requirement: Import takes nothing over
The system SHALL keep a stored record when an imported folder brings the same id from another place, and SHALL name each id it did not import.

#### Scenario: Strange repository with a known id
- **WHEN** a folder contains a decision whose id is already stored from another file that still exists, or from no file
- **THEN** the stored decision, its status and its results do not change
- **AND** a later import of that folder does not remove it

#### Scenario: Moved repository
- **WHEN** the earlier file no longer exists
- **THEN** the record follows the file in the imported folder

### Requirement: Results come back
The system SHALL show how a decision was used and how it turned out whenever the decision is found.

#### Scenario: It failed before
- **WHEN** an agent reported `failed` and another agent finds the decision later
- **THEN** the answer names the day, who reported it, and what happened

### Requirement: Conditions are to be measured
The system SHALL show every condition with its check, and MUST NOT run a check.

#### Scenario: Review date has passed
- **WHEN** a decision is found after its `review_by` date
- **THEN** the answer says so and tells the reader to measure the conditions first

### Requirement: No silent second truth
The system MUST refuse a decision while a similar one is active in the same project, unless the writer says what became of it.

#### Scenario: Old choice was not mentioned
- **WHEN** an agent stores a decision on the subject of an active one
- **THEN** nothing is stored and the error names the old one and the possible answers

#### Scenario: Old choice is replaced
- **WHEN** `supersedes` is given without `expired` or `was_wrong`
- **THEN** the decision is refused

### Requirement: One winner
The system MUST store exactly one of several equal decisions that arrive at the same time, and keep every result that is reported meanwhile.

#### Scenario: Eight agents at once
- **WHEN** eight agents store the same decision at the same moment
- **THEN** one succeeds, seven are told that it exists, and the stored text is that of the winner

### Requirement: A lost cause is shown
The system SHALL warn a reader of an active decision when a decision it rests on, directly or through others, was replaced.

#### Scenario: Cause was replaced
- **WHEN** a decision names another one in `because_of` and that one is replaced as `expired` or `was_wrong`
- **THEN** the answer names the cause, what replaced it and the reason
- **AND** the decision stays active

#### Scenario: All causes hold
- **WHEN** no decision further up was replaced
- **THEN** there is no warning

#### Scenario: Unknown or replaced cause
- **WHEN** `because_of` names an unknown record or a decision that was already replaced
- **THEN** the new decision is refused
