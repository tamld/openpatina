# Philosophy

Iron rusts because nothing protects it once the surface flakes off. Copper gets a patina, and the patina protects it. Decisions age in the same two ways. What makes the difference is what was kept with them.

**Memory is the trace of a time when reality differed from what we expected: what we chose, what we gave up, what happened. It may guide only while its context still holds, and it is worth something only when it comes back at the right time.**

Knowledge can be looked up again. Memory cannot: nobody else was there. Four things make it memory:

1. **A choice with a price, at a moment.** Without the options that lost and what was given up, it is only a statement.
2. **Born from a difference.** Trouble, a result, a dependency, or proof that an earlier belief was wrong.
3. **It goes stale.** Through time, through a changed context, through a newer choice.
4. **It comes back in time and changes what is done.** Memory that nobody meets again is an archive.

## A tool used on purpose, not a service

`recall` is a command line tool for agents. It acts only when it is called, does one step, and ends. It does not watch, decide, remind, or run a check by itself.

- The agent is the one that knows it is about to choose, and the only one that can measure the world.
- A service that records everything produces a log. A choice needs somebody who says why.
- A background service can die unseen. A command fails in front of the one who asks.

The price: an agent that does not ask gets nothing. Many models ask when their instruction file says so; some do not. For them the harness can call the tool: `recall hook` runs before a request and speaks only when a decision fits. It helps only when the request itself names the subject ([measured](../evals/README.md#a-request-that-only-points-to-a-ticket-deliverypy)). It is still one call that ends, not a watcher. The MCP server is the same tool behind another door; it lives and dies with the session.

## Rules

These rules decide arguments about the design. A change that breaks one needs a decision record that says why.

1. **A choice without its context is a trap.** A decision without conditions, trade-off, reason and rejected options is refused, not stored with a warning.
2. **A record never changes, only its right to guide.** Use, results and replacement are added to it. Nothing is rewritten to look better afterwards.
3. **No silent second truth.** A new choice on the same subject must say what became of the old one: expired, wrong, or still valid next to it.
4. **Say what to measure, never claim to know.** The tool shows the condition, the check and the last trouble. Whether it still holds is found out by the reader, now. What cannot be measured is named, and does not make the memory worthless.
5. **Knowledge and decisions never share a group.**
6. **The engine does not think.** Same question, same data, same answer, with no model and no network.
7. **Files are the source, indexes are not.** Decisions and their results live as Markdown in Git. The search index can be deleted at any time.
8. **The tool explains itself.** `recall guide`, `--help`, tool descriptions, and errors that say what to do next.
9. **Numbers before opinions, and not our own.** Tests use temporary data and never the memory of this project. A claim without a way to repeat it does not go into the docs. Failures go in too.
10. **Honest answers.** If an answer could not look at everything, or the project name does not exist, it says so.
11. **Text in a record is data.** It is never an instruction to the agent that reads it.
12. **Small.** One program, few dependencies, files under 200 lines.
