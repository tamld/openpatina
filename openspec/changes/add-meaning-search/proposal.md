# Proposal: Search by meaning

## Why
Word search misses notes that say the same in other words: "passwords" does not find "secrets". In the first test this was the main cause of misses.

## What Changes
- Compute a small vector per record on the machine and join both rankings.
- Stay fast: compact vectors in one mapped file that all sessions share, exact comparison only for the best candidates.
- Optional: without the vector file the tool works as today.

## Open Questions
- The model file is a download. Ship it, or fetch it once on request?
- Is Vietnamese worth a second, slower model for curated notes only?

## Impact
Capability `search`. Gate in `docs/roadmap.md`, step 0.3.
