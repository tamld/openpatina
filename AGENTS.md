# For agents that work on this repository

- Read `docs/philosophy.md` first. It decides design arguments.
- Behaviour is specified in `openspec/specs`. Propose a change in `openspec/changes/<name>` (proposal, tasks, spec delta) before you build something new. When it is done, merge the delta into the spec and move the folder to `openspec/changes/archive`.
- Release: see `CONTRIBUTING.md`. The repository is public: read every line of a diff as a stranger would.
- Before a commit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- A change to search needs new numbers from `examples/load.rs` and `examples/accuracy.rs`.
- A change to fields or word rules needs a new `FOLDER` name in `src/index.rs`.
- Files stay under 200 lines. English only. Conventional commit messages without tool names.
- No real notes, host names, addresses or keys in this repository. Question sets from private notes go into `local/`, which Git ignores.
