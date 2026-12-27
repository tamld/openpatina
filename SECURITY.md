# Security policy

## Report a vulnerability

Please do not open a public issue. Use "Report a vulnerability" on the [Security page](https://github.com/tamld/agent-recall/security) of this repository. Say which version it is, how to repeat it, and what an attacker gains. Only the latest release gets fixes.

## Know this before you use it

`recall` trusts everyone who can write to your memory. In this version:

- Records are plain text in your user folder. Nothing checks whether you or an agent stored a **password or key**. Do not store any.
- A record can carry **instructions for the agent that reads it**. Answers say that text in a record is data, but a model may still follow it. Import only notes you trust.
- A decision from a cloned repository can contain a harmful `check` command. `recall` never runs it and says "read it first"; your agent might not.
- With `recall hook` a record reaches the agent without being asked for. Use it with a memory you filled yourself.

What protects the data today and what is planned: [docs/security.md](docs/security.md).

## Check a release

Each release has `checksums.txt`, a Sigstore signature of it, a build attestation, and a list of all parts (SBOM).

```sh
gh attestation verify agent-recall_*_linux_amd64.tar.gz -R tamld/agent-recall
```
