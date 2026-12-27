# Proposal: Harden security

## Why
The first version trusts every writer and every record. That is acceptable for one owner on one machine, not beyond.

## What Changes
See the table in `docs/security.md`. Order: secrets check, origin and trust in answers, owner confirmation, change log, supply chain.

## Impact
New capability `security`; changes to storing and answering. The repository is public since 0.2.1, so this comes next to 0.3, not after it.
