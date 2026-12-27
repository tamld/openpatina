---
id: D-20261227-publish-the-repository-before-the-security-step-is
status: active
date: 2026-12-27
title: Publish the repository before the security step is done
choice: The repository is public under MIT with 0.2.1. The open risks stand in SECURITY.md, and the security step moves next to 0.3.
reason: The owner wants it open source, with checksums, for all systems, and as a native command line program first. The tool has no network code and stores only on the user's own machine, so the open risks concern what a user or an agent writes into their own memory.
trade_off: Strangers may store keys or import notes with planted instructions before a check for them exists.
applies_when:
- The memory stays on one machine and is filled by its owner
- SECURITY.md names the open risks
rejected:
- option: Finish the security step first, as the roadmap said
  why_not: The owner decided to open it now
evidence:
- 'owner: 2026-12-27, public, with hash, open source, MIT, cross platform, native command line first'
- file:SECURITY.md
decided_by: owner
tags:
- public
- release
- license
- security
project: agent-recall
review_by: 2027-02-28
---

# Publish the repository before the security step is done
