# Contributing

Bug reports and measurements help most, above all: **a case in which recall led an agent to a wrong result, or did not help although the answer was stored.** Leave out names, hosts and keys.

1. Read [docs/philosophy.md](docs/philosophy.md). It decides design arguments.
2. For something new, open an issue first. Behaviour is specified in [openspec/specs](openspec/specs); a change starts as a proposal in `openspec/changes/<name>`.
3. Before a pull request:

   ```sh
   cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
   scripts/check.sh    # links, pictures, versions, scripts, workflows, secrets, licenses
   ```

   A pull request needs one green check, `CI Gate`. What runs when: [docs/ci.md](docs/ci.md).

4. A change to search needs new numbers from `examples/load.rs` and `examples/accuracy.rs`. A claim in the docs needs a way to repeat it.
5. A bug fix comes with a test that fails without it.
6. Files stay under 200 lines. English only. Names of commits and branches: [docs/naming.md](docs/naming.md).

Agents that work here find the same rules in [AGENTS.md](AGENTS.md).

## How we write

- **The problem and a real example first,** features later. Output is copied from the program; if it is shortened, say so.
- **A number stands next to its limit,** and says how to repeat it. Bad results go in too.
- **Short sentences and plain words,** also for readers whose first language is not English. No superlatives, no emoji.
- **One place for each thing.** The README says why and how to start, `docs/` how it works, `evals/` what was tested.
- **OpenPatina** is the project, `recall` is the command.
- **Pictures** come from `scripts/images.py`, for light and dark pages. Never edit the SVG files by hand.
- Before a release let a model that does not know the project read the README. Ask what it did not understand and what it does not believe.

## Release

1. Choose the number by [docs/naming.md](docs/naming.md): nearly always the third one, plus one. Set it in `Cargo.toml` and write the entry in `CHANGELOG.md`; merge to `main`.
2. `gh workflow run release.yml` builds, installs and tries every file without publishing.
3. `git tag v0.2.1 && git push origin v0.2.1`. The workflow refuses a tag that is not on `main` or does not match the version.
4. It publishes only when all files are there, then installs the published files on three systems and checks signature and origin. By hand: `scripts/verify-release.sh v0.2.1`.

If it breaks before the release is public, run the failed jobs again; the draft is made anew. What is public never changes: a mistake there needs a new version.
