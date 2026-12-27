# Architecture

```
 agents ── CLI ─┐
 agents ── MCP ─┼─> engine ──> store   records.sqlite   every record, links, reported uses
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
| `read_only` | Opens the memory where writing is not allowed, for example in an agent sandbox |
| `trace`, `uses` | Follow links in both directions; reported uses |
| `import` | Mirrors a folder of Markdown |
| `cli`, `mcp`, `answer` | The ways in, and how an answer looks |

## How a write and a search work

1. A write is one SQLite transaction. When it returns, the record survives a crash and a power cut.
2. A search asks the index, then looks through the records that are newer than the index, and ranks both with the same formula (BM25). So a record is found as soon as it is written, and a reader never waits for the index.
3. When more than 256 records wait, the next writer updates the index. Only one process can do this at a time; the others go on.
4. During a bulk load a search looks at the newest 4,096 waiting records at most and says that the answer is incomplete.

## Decisions

| Choice | Lost to it | Why | Holds while |
|---|---|---|---|
| Rust with Tantivy | Go with Bleve; SQLite FTS5 from Go or Rust | At one million records and 32 parallel sessions, searches for common words per second: 6,294, 303, and 48 | Hundreds of thousands of records or more, many sessions at once |
| No background service | A daemon that owns all writes | SQLite already orders the writes; nothing to start, watch or forget | All agents run on one machine |
| Search the newest records directly | Update the index before each search | The first version did that: median 63 to 87 ms under load at 100,000 records, against 3 to 4.4 ms | Fewer than some hundred waiting records |
| One text field, title three times, tags twice | Three fields with weights | Right note in the top five for 34 of 42 questions instead of 30, and faster | The question set still says so |
| Own MCP loop, about 100 lines | The `rmcp` library | Six tools over standard input need no async runtime | Only standard input and output |

## Measurements

Date 2026-12-27, Apple M4, 10 cores, macOS. Synthetic text, 67 words per record.

```sh
cargo build --release --examples
target/release/examples/load seed /tmp/r 1000000
target/release/examples/load run /tmp/r 32 6 10 20         # sessions, seconds, write %, pause ms
target/release/examples/load run /tmp/r 32 6 10 20 kill    # kills half of the sessions
target/release/examples/accuracy <data folder> questions.tsv
```

- Load of one million records: 4.4 s to store, 4.5 s to index. On disk: 679 MB of records, 115 MB of index.
- 3,197 writes in four runs; each was found at once by its writer, none was missing afterwards.
- Accuracy, right note in the top five, 2,010 notes: 34 of 42 English questions; the Python tool it replaces: 31. Vietnamese questions about mostly English notes: 4 of 10 for both. The set is small and one person wrote it, so read it as a hint.
