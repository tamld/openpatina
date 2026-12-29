# What CI checks, and why

One check is required to merge: **CI Gate**. It is green only when every job it needs passed, or was not needed for this change. More checks can be added later without touching the settings of the repository.

| Workflow | When | What it protects |
|---|---|---|
| `ci` | Pull request, push to `main` | The code works on Linux, Windows and macOS, and the rules of the repository hold |
| `security` | Pull request, push to `main`, weekly | Known faults in our parts (cargo-deny), risky code and workflows (CodeQL). Not required: news about one part must not block the fix for another |
| `weekly` | Monday, or by hand | What breaks without a change or takes long: 1,000,000 records with 32 sessions, all release files, installing the published release |
| `release` | Tag `vX.Y.Z`; by hand as a trial | Builds, signs, publishes, then checks what was published |
| `build`, `verify` | Called by the others | One way to build a release, one way to check it |

## Inside `ci`

| Job | Runs | Contents |
|---|---|---|
| `scope` | always | Reads the list of changed files. Only text: no tests. Scripts, versions or release workflows: also `build`. Unknown files count as code |
| `check` | always | `scripts/check.sh`: length of files, English, links, pictures, versions, names, shell, workflows, keys in the whole history, licenses, specs |
| `test` | for code | Format, clippy, tests, the oldest supported Rust, our own decisions through `recall`, and a load test in which half of the sessions are killed |
| `build` | for release files | Packs for five systems, unpacks, installs, and tries to install broken files. The file for macOS is used on an Intel Mac here, on Apple silicon after a release |

Measured 2026-12-28 for one pull request with everything: 12 minutes, of which Windows takes the longest. A change of text only skips `test` and `build`.

## Rules

- **The same command here and there.** CI calls `scripts/`, so a failure can be repeated on your machine.
- **Least rights.** Workflows may read. Only the job that publishes may write, and only for a tag.
- **Nothing floats.** Actions are fixed by commit, programs by checksum in `scripts/tool.sh`. Dependabot proposes new versions once a week, a week after they appear. The Rust toolchain is the newest stable one on purpose.
- **A check that cannot run is a failure,** not a pass.
- **A failure of the weekly run** has no pull request to show it. GitHub sends a mail to the owner. GitHub also stops timed runs after 60 days without a commit.

## A release

`tag` on `main` with the right version -> `ci` and `build` -> SBOM, checksums, signature, attestation -> draft -> download the draft and compare -> public -> install on three systems, check signature and origin.

The approach comes from [g8s](https://github.com/tamld/g8s), which has more checks and several required gates. Here one gate is enough: the program is small, and one person looks after it.
