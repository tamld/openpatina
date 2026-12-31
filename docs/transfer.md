# Move a memory to another machine

A folder of decision files brings back the choices and their results. It leaves out uses such as `changed_plan` and facts added by hand. Copying just `records.sqlite` can miss recent writes still in the write-ahead log.

On the first machine run

```sh
recall export memory.jsonl
```

Keep the file private. **Secrets are not filtered.** It can contain paths, notes and the names of people. To replace an existing export add `--force`. To take only one project add `--project lab`. A link to a record outside the project stays in the file. The report names its source, relation and target. Check these too before sharing.

If the project has no records, export fails and leaves an existing file alone.

Copy the file. On the other machine run

```sh
recall import --jsonl memory.jsonl
```

Use only an export you trust. To check a transfer in an empty folder named `trial`, run

```sh
recall --home trial import --jsonl memory.jsonl
recall --home trial export again.jsonl
```

The two files should match byte for byte.

## What happens to records already here?

- The same id with the same fields and links counts as skipped. Missing uses are still added. Each occurrence counts, even two identical reports on the same day. If the same report arose independently on both machines, the larger count wins.
- A difference, even in `source`, stops the whole import with a failure code. Read the named records with `recall get` on each side. No local record is replaced or removed.
- The old path of a transferred decision stays in `source` for reference. Even when that file exists here, reporting a result or replacing the decision changes only the store. A later folder import cannot take ownership of it. An existing local decision that was skipped keeps its file.
- Bring the Markdown files separately if you need them. Never use an older program to write to the receiving store. It does not know which paths came from an export.

## File format 1

The first JSON line names OpenPatina and the version. Records follow in id order. Each has its links ordered by relation and target and its uses in reporting order, with day, effect, note and actor. A full export also carries histories left after `rm`, in id order. The removed records stay gone. These histories have no project and cannot be included by project. The last line gives both counts. Every line ends in a newline.

The reader checks the whole file before opening the destination, then reads it again inside the transaction. An unknown version, missing end, wrong totals or extra data fails the import. These checks cannot prove who wrote the file. Search indexes and local sequence numbers stay on each machine.

`add --jsonl` accepts facts and can replace a named fact. It cannot restore a decision or its history. Use `import --jsonl` for exports and `import FOLDER` to mirror Markdown.
