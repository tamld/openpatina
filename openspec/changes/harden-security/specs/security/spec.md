# Delta for Security

## Purpose
Keep secrets out of the memory and keep records from steering the agents that read them.

## ADDED Requirements

### Requirement: Secrets are refused
The system MUST refuse a record that contains a key, token or password in a known format, and MUST NOT repeat the secret in the error.

#### Scenario: Token in a body
- **WHEN** an agent stores a text with an access token
- **THEN** nothing is stored and the error names the field, not the token
