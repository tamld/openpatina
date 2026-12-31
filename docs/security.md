# Security

recall is made for one person on one machine. This page says what protects the data now and what does not yet.

## In place
- No network code. Nothing leaves the machine.
- An agent whose sandbox forbids writing can still search; it cannot change records.
- A new data folder is open to its owner only (macOS, Linux).
- All SQL values are bound, never pasted into a query. A question is split into plain words, so it cannot carry query syntax.
- Answers and the agent guide say that text in a record is data.
- A record cannot look like a second one or flood the reader: titles are one line, control characters are removed, long text is cut and says so.
- A `check` command is shown, never run. The answer says to read it first.
- `.recall.json` of a strange repository cannot lead a write out of that repository, neither by `..` nor through a link.
- Releases have checksums, a signature, a build attestation and a list of parts. The installers refuse a wrong checksum.
- An imported folder cannot replace or remove a record that came from somewhere else; it is named and left out.
- A [transferred](transfer.md) source path cannot direct a write to a local Markdown file. Export files contain unfiltered plain text. Use only files you trust.
- Every change is checked for keys, and every week for known faults in the parts recall is built from. Versions are fixed in `Cargo.lock`, for CI by commit or checksum.
- `recall mcp --config` prints a setup and changes no file.
- `recall doctor` starts the program in a client's settings only when it is `recall` itself. Settings change only with `--fix`, which adds and never replaces, and leaves a copy of each file next to it. Such a copy can hold keys, like the file itself.
- `recall hook` only reads, adds at most two decisions, and says that they can be ignored. It is off until the user adds it.

## Not yet (`openspec/changes/harden-security`)

| Risk | Plan |
|---|---|
| A key or password gets stored and shown to every agent | Check for secrets before storing; refuse and name the field |
| A record carries hidden instructions for the reading agent | Mark origin and trust in the answer; let the owner approve records from outside |
| With the hook a bad record reaches an agent that did not ask for it | The same marks of origin; until then use the hook only with a memory you filled yourself |
| A `check` in a cloned repository is a trap and an agent runs it | Show where a record came from; mark checks that nobody on this machine confirmed |
| An agent claims a decision of the owner | Owner decisions need a confirmation outside the agent |
| Records are readable on a stolen disk | Rely on disk encryption; decide whether the store needs its own |
| Nobody sees who changed what | Log of changes with the actor |
