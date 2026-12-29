# Names and version numbers

`scripts/names.py` checks what is marked with *; `scripts/check.sh` and CI run it.

## Version numbers

The number says how far the project is, not how much was written. A step of the [roadmap](roadmap.md) is far; a new command is not.

| Number | Changes when | Example |
|---|---|---|
| Third, `0.2.x` | **Always, unless a row below applies.** Fixes, docs, new commands, options and fields | `0.2.2` -> `0.2.3` |
| Second, `0.x.0` | The current step of the roadmap has reached its gate and the next one has begun | `0.2.9` -> `0.3.0` |
| First, `1.0.0` | The owner says that commands, fields and files stay as they are | |

- * Numbers go up by one and leave nothing out. After `0.2.9` comes `0.2.10`.
- * The second number is the step that the roadmap calls "(this version)", and every step before it is "(done)". Only the owner marks a step as done, with the numbers that its gate asks for.
- A change that breaks callers waits for the next step. When it cannot wait, for example because of a security hole, it gets the third number and a paragraph "Changed for callers" in the changelog.
- Not every pull request is a release. Collect changes, and release when users need them.
- A trial build gets no number and no tag. What was published is never changed or used again.

## Names

| What | Form | Example |
|---|---|---|
| Commit * | `<type>: <what changes>`, small first letter, no full stop | `fix: show Windows paths as people write them` |
| Pull request | Same as a commit | |
| Branch * | `<type>/<words-with-hyphens>` | `fix/hook-says-trouble` |
| Release commit | `chore: release <version>` | `chore: release 0.2.3` |
| Tag and title of a release | `v<version>`; the workflow compares it with `Cargo.toml` | `v0.2.3` |
| File of a release | `openpatina_<version>_<system>_<processor>` | `openpatina_0.2.3_linux_amd64.tar.gz` |
| Proposal | `openspec/changes/<verb>-<thing>`; with its date in front when archived | `add-causes` |
| Decision | `recall decide` makes the name | |

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`. A scope is allowed: `build(deps): ...`. A change that breaks callers has a `!`: `feat!: ...`.

Commits up to `v0.2.2`, branches of Dependabot and branches in forks are not checked.
