# Proposal: Harden security

## Why
The first version trusts every writer and every record. That is acceptable for one owner on one machine, not beyond.

## What Changes
See the table in `docs/security.md`. Order: secrets check, origin and trust in answers, owner confirmation, change log, supply chain.

## Impact
New capability `security`; changes to storing and answering. Required before the repository becomes public.
