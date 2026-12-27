# Contributing

Bug reports and measurements help most, above all: **a case in which recall led an agent to a wrong result, or did not help although the answer was stored.** Leave out names, hosts and keys.

1. Read [docs/philosophy.md](docs/philosophy.md). It decides design arguments.
2. For something new, open an issue first. Behaviour is specified in [openspec/specs](openspec/specs); a change starts as a proposal in `openspec/changes/<name>`.
3. Before a pull request:

   ```sh
   cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
   ```

4. A change to search needs new numbers from `examples/load.rs` and `examples/accuracy.rs`. A claim in the docs needs a way to repeat it.
5. A bug fix comes with a test that fails without it.
6. Files stay under 200 lines. English only. [Conventional commits](https://www.conventionalcommits.org).

Agents that work here find the same rules in [AGENTS.md](AGENTS.md).

## Release

Set the version in `Cargo.toml`, write the entry in `CHANGELOG.md`, merge to `main`. `gh workflow run release.yml` builds and tries every file without publishing. Then push the tag: `git tag v0.2.1 && git push origin v0.2.1`. The workflow refuses a tag that is not on `main` or does not match the version.
