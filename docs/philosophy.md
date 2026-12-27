# Philosophy

These rules decide arguments about the design. A change that breaks one needs a decision record that says why.

1. **A choice without its context is a trap.** An agent that remembers "we use X" but not "because there was one machine" will use X in the wrong place. So a decision without conditions, trade-off, reason and rejected options is refused, not stored with a warning.
2. **Knowledge and decisions never share a group.** The reader must see at once what holds in general and what must be checked first.
3. **The engine does not think.** Search is fixed code: same question, same data, same answer, with no model and no network. Judging is the work of the agent that asks.
4. **Files are the source, indexes are not.** Curated notes and decisions live as Markdown in Git. The store mirrors them. The search index can be deleted at any time.
5. **No service to forget.** A background service can die unseen. `recall` starts with the session that needs it and fails in front of the one who asks.
6. **The tool explains itself.** An agent must be able to use it without a README: `recall guide`, `--help`, tool descriptions, and errors that say what to do next.
7. **Numbers before opinions.** Speed, accuracy and lost writes are measured with programs in this repository. A claim without a way to repeat it does not go into the docs.
8. **Honest answers.** If an answer could not look at everything, it says so. "Nothing found" is a good answer; a guess is not.
9. **Small.** One program, few dependencies, files under 200 lines. A feature has to earn its place with a measured gain.
10. **Text in a record is data.** It is never an instruction to the agent that reads it.
