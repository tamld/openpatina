# Architecture

```
 agents ── CLI ─┐
 agents ── MCP ─┼─> engine ──> store   records.sqlite   every record, links, results
 scripts ─ JSON ┘      │
                       └─────> index   index-1/         search only, can be rebuilt
 Markdown notes ── import ──> store
```

| Module | Task |
|---|---|
| `record` | The one data type: text, scope (project, host, task), links |
| `store` | SQLite in WAL mode. Each write gets a growing number, `seq` |
| `index` | Tantivy. Saves the last indexed `seq` inside its own commit |
| `folder` | The index folder: read-only use, and patience with Windows, which refuses to replace open files |
| `tail` | Scores records that are newer than the index |
| `engine` | Joins the three: `put`, `ask`, `refresh` |
| `decision`, `facts` | Rules for what may be stored |
| `decide`, `rivals` | Store a decision, retire the old one, ask about a similar one |
| `uses` | Results of a decision, in the store and in its file |
| `project`, `brief` | Which project the caller is in, and what is open there |
| `hook` | Before a request: at most two decisions whose subject fits, or silence. Never fails a request |
| `view` | What an answer contains and how long it may be; the same for text, JSON and MCP |
| `read_only` | Opens the memory where writing is not allowed, for example in an agent sandbox |
| `trace`, `lists` | Follow links in both directions; plain lists from the store |
| `import` | Mirrors a folder of Markdown |
| `transfer` | [Move a memory](transfer.md) in one SQLite snapshot, restore it in one transaction |
| `cli`, `mcp`, `answer` | The ways in, and how an answer looks |

## How a write and a search work

1. A write is one SQLite transaction. When it returns, the record survives a crash and a power cut.
2. A search asks the index, then looks through the records that are newer than the index, and ranks both with the same formula (BM25). So a record is found as soon as it is written, and a reader never waits for the index.
3. When more than 256 records wait, the next writer updates the index. Only one process can do this at a time; the others go on.
4. During a bulk load a search looks at the newest 4,096 waiting records at most and says that the answer is incomplete.

## When several agents change the same thing

| Danger | What prevents it | Test |
|---|---|---|
| Two writes at once | SQLite orders them; a waiting writer tries again | `parallel_processes_lose_nothing` |
| Two agents both see "no such decision" and both store one | One lock from the check to the write; the second is told | `of_many_agents_with_the_same_decision_exactly_one_wins` |
| A result is reported while the decision file is rewritten | The same lock; the file is replaced in one step | `results_reported_while_a_decision_is_replaced_all_survive` |
| An import takes a brand new decision for a deleted file | The same lock around the whole import | `an_import_never_removes_a_decision_that_is_being_written` |
| A process dies with the lock | The system frees it | kill run in `examples/load` |
| A process hangs with the lock | Searches never need it; writers give up after 20 seconds and say so | `searching_goes_on_while_a_hanging_process_holds_the_lock` |

Every test of the lock was also run with the lock taken out, and failed then. What the lock cannot prevent: two agents that act on the same old answer in the outside world. The answer of `decide` to the second one is the first sign of it.

## Decisions

| Choice | Lost to it | Why | Holds while |
|---|---|---|---|
| Rust with Tantivy | Go with Bleve; SQLite FTS5 from Go or Rust | At one million records and 32 parallel sessions, searches for common words per second: 6,294, 303, and 48 | Hundreds of thousands of records or more, many sessions at once |
| No background service | A daemon that owns all writes | SQLite already orders the writes; nothing to start, watch or forget | All agents run on one machine |
| Search the newest records directly | Update the index before each search | The first version did that: median 63 to 87 ms under load at 100,000 records, against 3 to 4.4 ms | Fewer than some hundred waiting records |
| One text field, title three times, tags twice | Three fields with weights | Right note in the top five for 34 of 42 questions instead of 30, and faster | The question set still says so |
| Own MCP loop, about 100 lines | The `rmcp` library | Six tools over standard input need no async runtime | Only standard input and output |

## Measurements

Date 2026-12-27, Apple M4, 10 cores, macOS. Synthetic text, 67 words per record. Other programs were running (load average 8 to 10).

```sh
cargo build --release --examples
target/release/examples/load seed /tmp/r 1000000
target/release/examples/load run /tmp/r 32 6 10 20         # sessions, seconds, write %, pause ms
target/release/examples/load run /tmp/r 32 6 10 20 kill    # kills half of the sessions
target/release/examples/accuracy <data folder> questions.tsv
```

One million records, each session its own process, 10% writes:

| Load | Search, median | Search, 95% under | Lost writes |
|---|---|---|---|
| 32 sessions, about 1,400 operations per second | 1.6 to 3.4 ms | 6.0 ms | 0 |
| 100 sessions, about 1,100 operations per second | 1.6 to 3.4 ms | 5.8 ms | 0 |
| 32 sessions with no pause, all cores busy | 3.2 to 7.5 ms | 48 ms | 0 |
| 32 sessions, 16 of them killed on the way | 1.6 to 3.2 ms | 5.7 ms | 0 |

- The program is 8 MB and one command uses about 7 MB of memory.
- Load of one million records: 5.0 s to store, 4.7 s to index. On disk: 679 MB of records, 115 MB of index.
- 3,149 writes in four runs; each was found at once by its writer, none was missing afterwards.
- These runs search once. `ask` from inside a project searches a second time for decisions of that project: about 2.4 ms more in the median.
- Accuracy, right note in the top five, 2,010 notes: 34 of 42 English questions; the Python tool it replaces: 31. Vietnamese questions about mostly English notes: 4 of 10 for both. The set is small and one person wrote it, so read it as a hint.
