# Security

The first version is for one person on one machine. This page says what protects the data now and what does not yet.

## In place
- No network code. Nothing leaves the machine.
- An agent whose sandbox forbids writing can still search; it cannot change records.
- A new data folder is open to its owner only (macOS, Linux).
- All SQL values are bound, never pasted into a query. A question is split into plain words, so it cannot carry query syntax.
- Answers and the agent guide say that text in a record is data.
- `recall mcp --config` prints a setup and changes no file.

## Not yet (`openspec/changes/harden-security`)

| Risk | Plan |
|---|---|
| A key or password gets stored and shown to every agent | Check for secrets before storing; refuse and name the field |
| A record carries hidden instructions for the reading agent | Mark origin and trust in the answer; let the owner approve records from outside |
| An agent claims a decision of the owner | Owner decisions need a confirmation outside the agent |
| Records are readable on a stolen disk | Rely on disk encryption; decide whether the store needs its own |
| Nobody sees who changed what | Log of changes with the actor |
| Bad dependency or download | Automated advisory check, fixed versions for CI actions, signed releases |
