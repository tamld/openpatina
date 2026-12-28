# Delta for Decisions

## ADDED Requirements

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
