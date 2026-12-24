# `git-bug`

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [git-bug/git-bug](https://github.com/git-bug/git-bug)
* **Access & License:** Open-source **`GPL-3.0`** (copyleft — excluded from linking, bundling, or copying; clean-room concept reference only)
* **Language / Stack:** **Go** CLI, TUI (`termui`), embedded web UI, SQLite FTS5 cache (`v0.12.0`), and Git-ref CRDT object store
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`git-bug`** (`git-bug/git-bug`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `git-bug/git-bug` | SPDX `GPL-3.0` | release `v0.12.0` | stars `10,922` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`git-bug` embeds an offline-first distributed issue tracker directly inside Git objects and specialized references so teams track bugs, comments, and identities alongside code without a SaaS server.

* **Git-ref object storage:** Stores bugs, operation logs, comments, labels, and identities inside dedicated Git refs without touching the working tree.
* **CRDT-style remote sync:** Merges concurrent offline edits conflict-free over standard `git push` and `git pull` remotes (GitHub, GitLab, bare SSH).
* **v0.12.0 SQLite FTS5 cache:** Replaced legacy flat excerpt caches with an incremental **SQLite FTS5** full-text index that updates only modified entities.
* **Lock-free concurrent access:** Removed the blocking repository-wide lock in `v0.12.0` so the TUI, web UI, and CLI scripts run simultaneously safely.
* **Optional native Git transport:** Added `git config git-bug.git-transport git` in `v0.12.0` to delegate tricky auth/SSH pushes to the system `git` binary instead of `go-git`.
* **Spec-faithful `gitconfig` parser:** Uses a dedicated Go `gitconfig` library honoring `include` and `includeIf` directives like native Git.
* **Three built-in interfaces:** Exposes CLI (`git bug add`, `git bug ls`, `git bug show`), interactive TUI (`git bug termui`), and local embedded web UI.
* **External tracker bridges:** Provides import/export bridges for GitHub Issues, GitLab, Jira, and mailing-list patch workflows (such as `b4`).
* **Offline identity objects:** Models contributor identities as signed/versioned Git entities independent of any single hosted forge account.
* **Zero working-tree pollution:** Keeps `.git/` as the sole persistence layer so builds, diffs, and branch checkouts remain clean.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `git bug` subcommand suite (`add`, `ls`, `show`, `push`, `pull`, `bridge`). |
| TUI | Primary | Full interactive terminal UI launched via `git bug termui`. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Not shipped | No first-party editor extension or LSP integration. |
| Web | Embedded local UI | Built-in local web interface launched from the CLI over localhost. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Git config toggle:** `git config git-bug.git-transport git` swaps `go-git` for the system `git` executable on complex SSH/credential setups (`v0.12.0`).
* **Bridge configuration:** Subcommand `git bug bridge` manages credentials and sync cursors for GitHub, GitLab, and Jira.
* **Community wrappers:** Integrates with Linux-style email workflows via `b4` and shell scripts consuming `--format json`.

---

## Architecture

```mermaid
flowchart LR
    CLI["CLI (git bug)"] --> Cache["SQLite FTS5 Incremental Cache (v0.12.0)"]
    TUI["TUI (termui)"] --> Cache
    Web["Embedded Local Web UI"] --> Cache
    Cache --> Refs["Git Refs & Operation DAG Objects"]
    Refs --> Transport["go-git or Native git Transport"]
    Transport --> Remote["Git Remotes & GitHub/GitLab/Jira Bridges"]
```

---

## Release Notes and Feature Evolution

* **`v0.12.0` (`pushed 2026-12-19`, `10,921` stars, `GPL-3.0`):** Replaced legacy excerpt caches with an incremental SQLite FTS5 index, removed blocking repository-wide locks so CLI/TUI/web run concurrently, and added `git config git-bug.git-transport git` to delegate complex SSH/auth pushes to system `git`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Config Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Core CLI** | `git bug add`, `ls`, `show`, `push`, `pull` | Manages Git-ref CRDT issues offline | `srx issue` over `refs/sharbh/issues/*` |
| **Interactive TUI** | `git bug termui` | Terminal dashboard over SQLite FTS5 | Unified `Ratatui` + `srx-ui` boards |
| **Git transport** | `git config git-bug.git-transport git` | Swaps `go-git` for native system `git` | Native `gix` + optional `git` `Interop` |
| **Tracker bridges** | `git bug bridge` | Syncs GitHub, GitLab, Jira, `b4` | Optional `ForgeProvider` adapters |
| **Script output** | `--format json` | Emits structured issue records | Typed `srx-proto` / YAML views |

---

## Developer Workflow Analysis

1. **Create offline issue:** Contributor runs `git bug add` or opens `git bug termui` writing operation logs into dedicated Git refs.
2. **Concurrent local reads:** TUI, embedded web UI, and `--format json` scripts query the lock-free SQLite FTS5 cache simultaneously.
3. **Bridge external trackers:** Operator runs `git bug bridge` to sync GitHub, GitLab, Jira, or mailing-list `b4` threads.
4. **Push CRDT refs:** Team runs `git bug push` (using `git-transport git` when custom SSH auth applies) to merge cleanly without SaaS.

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `v0.12.0` carries `10,921` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** `v0.12.0` notes faster incremental indexing via SQLite FTS5 and concurrent multi-process access, though no numeric p95 query-latency or RSS tables are published (`unmeasured` at >50,000 issues).
* **Concurrency milestone:** `0` repository-wide blocking locks remain in `v0.12.0` compared to exclusive single-process locks in earlier releases.

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0` copyleft barrier:** Strictly prevents linking, embedding, or copying Go source code into Sharbh's `Apache-2.0` core workspace.
* **No Task DAG or agent binding:** Tracks human bug records only—missing links to `ChangeId` checkpoints, `srx-kernel` worktree leases, or `srx-oracle` verification envelopes.
* **Separate Go binary & duplicated SQLite cache:** Adds an extra runtime, web server, and cache database disconnected from `srxd` and `srx-index.db`.
* **`go-git` auth/edge friction:** Historical reliance on `go-git` required adding the optional native `git` transport escape hatch in `v0.12.0`.
* **Limited project-planning primitives:** Focuses on issues and comments rather than epics, sprint boards, dependency DAGs, or automated verification gates.

---

## SWOT Analysis

* **Strengths**
  * Offline-first CRDT issues stored directly in Git refs with zero working-tree pollution (`10,921` stars).
  * `v0.12.0` adds incremental SQLite FTS5 caching and removes blocking repo-wide locks.
  * Ships CLI, interactive `termui` TUI, embedded web UI, and GitHub/GitLab/Jira/`b4` bridges.
* **Weaknesses**
  * `GPL-3.0` copyleft strictly forbids linking, bundling, or copying Go code into `MIT` Sharbh.
  * Tracks human bugs only; lacks `ChangeId`, Task DAG, worktree lease, and blind oracle links.
  * Separate Go binary duplicates SQLite FTS5 caches and web servers outside `srxd`.
* **Opportunities**
  * Sharbh implements clean-room `MIT` CRDT issues, epics, sprints, and Kanban in `refs/sharbh/*`.
  * Materializes issues, docs, and code symbols inside one shared `srx-index.db` SQLite FTS5 plane.
* **Threats**
  * Historical `go-git` auth/SSH quirks force fallback to external system `git` subprocesses.
  * Fragmented tracker state drifts from agent `VerificationEnvelope` receipts and checkpoints.

---

## STRIDE Threat Model

| Category | Threat in `git-bug` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unsigned or spoofed identity ref claims maintainer | Fake triage notes or closed bugs | Signed CRDT identity refs inside `srx-collab` (`ADR-0002`) |
| **Tampering** | Malicious bridge payload injects hostile issue body | Indirect prompt injection into agents | `TrustRank` taint tags inside `srx-index.db` (`ADR-0003`) |
| **Repudiation** | Bug close lacks linked `ChangeId` or test receipt | Unverified issue resolution | Bind issues to `VerificationEnvelope` (`specs/kernel.md`) |
| **Information Disclosure** | Bridge tokens stored weakly on local disk | Leaked GitHub/GitLab/Jira creds | OS keyring custody; zero plaintext tokens |
| **Denial of Service** | Unindexed >50k-issue history slows startup rebuild | Blocked TUI and CLI queries | Incremental shared `srx-index.db` FTS5 updates |
| **Elevation of Privilege** | Issue body steers autonomous agent via CLI script | Unintended repo writes or pushes | `Cedar` gates separate issue data from tool auth |

---

## Competitive Positioning and TCO

| Dimension | `git-bug` (`v0.12.0`, Clean-Room Ref) | Sharbh (`refs/sharbh/*` + `srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `GPL-3.0` (copyleft; no code reuse) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free OSS; extra Go + bridge ops cost | Free unified binary; zero SaaS fee | Zero tracker rent |
| **Idle RSS / Footprint** | Go binary + separate SQLite/web (`Unmeasured`) | Shared `srxd` + `srx-index.db` | Single daemon |
| **Offline / Air-Gap** | 100% offline Git-ref CRDT store | 100% offline CRDT + Task DAG | `AirgapLocal` default |
| **Planning Scope** | Issues, comments, labels only | Issues, epics, sprints, Kanban, DAG | Full planning plane |
| **Agent Verification** | No `ChangeId` or oracle linkage | Linked to `VerificationEnvelope` | Verifiable closeout |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Offline-first engineer:** Tracks bugs in Git with zero SaaS dependency; switching to `refs/sharbh/issues/*` preserves offline speed with zero Go binary friction.
* **Open-source licensing team:** Avoids `GPL-3.0` copyleft inside permissive toolchains; clean-room `MIT` Rust removes legal review friction.
* **Multi-agent team:** Links issues directly to Task DAGs and `ChangeId` receipts; migration off siloed trackers eliminates status-sync friction.
* **Complex SSH operator:** Pushes refs cleanly without `go-git` auth failures; moving to `srx-vcs` avoids transport-override lock-in.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Copyleft license leak** | Copying `GPL-3.0` Go code into Sharbh | Forces copyleft relicensing risk | Critical | Clean-room `MIT` Rust implementation (`ADR-0002`) |
| **SSH/auth push failure** | `go-git` misses `includeIf` or agent quirk | Remote issue sync stalls | Medium | Native `gix` + optional `git` transport fallback |
| **Duplicate SQLite sprawl** | Separate `git-bug` FTS5 cache beside ADE DB | Wasted disk and stale reads | Low | Single shared `srx-index.db` FTS5 (`ADR-0003`) |
| **Unverified bug close** | Issue closed without linked test proof | Broken fixes ship silently | Medium | `VerificationEnvelope` bound to `ChangeId` |
| **Issue prompt injection** | Hostile GitHub bridge comment ingested | Agent follows attacker orders | High | `TrustRank` taint tags before agent reads |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Offline-first developers, decentralized open-source maintainers, and `b4` mailing-list teams who track issues directly inside Git without SaaS forge lock-in. |
| **Positioning & Messaging** | Markets `git-bug` (`git-bug/git-bug`, `GPL-3.0`, `v0.12.0`, `10,922` stars) as an offline-first CRDT issue tracker in Git refs with `termui`, web UI, and SQLite FTS5 cache. |
| **Distribution & Acquisition Channels** | Distributes via GitHub releases (`v0.12.0`, pushed `2026-12-20`), OS packages, `git bug` CLI subcommands, and `git bug bridge` connectors for GitHub, GitLab, Jira, and `b4`. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `GPL-3.0` open-source software that removes SaaS issue-tracker seat fees; commercial hosting or paid bridge support remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve repo adoption: run `git bug add` or `git bug termui`, query concurrent lock-free SQLite FTS5 views (`v0.12.0`), bridge external trackers, and sync via `git bug push`. |
| **Ecosystem, Partnerships & Moats** | `v0.12.0` incremental SQLite FTS5, spec-faithful `gitconfig`, and `git-transport git` fallback build a loyal niche moat across decentralized Git workflows. |
| **Retention, Expansion & Risks** | `GPL-3.0` copyleft blocks `MIT` IDE embedding, separate Go FTS5 caches duplicate ADE databases, and human-only issues lack Task DAG, `ChangeId`, or oracle proof links. |

### Sharbh Counter-GTM Playbook

* **License and single-daemon displacement wedge:** Target permissive `MIT` toolchains blocked from `GPL-3.0` Go code and engineering teams tired of duplicate `git-bug` FTS5 caches beside their ADE.
* **Unified CRDT and `srx-index.db` migration:** Replace siloed bug refs with clean-room pure-Rust `MIT` `srx issue` over append-only CRDT `refs/sharbh/issues/*` and `refs/sharbh/boards/*` (`srx-collab`, `ADR-0002`). Index issues alongside docs and code symbols in shared `srx-index.db` FTS5 (`ADR-0003`) with native `gix` transport in `srx-vcs`.
* **Agent-verified planning counter-messaging:** Extend offline issues into epics, sprints, Kanban boards, and `srx-kernel` Task DAGs (`specs/kernel.md`). Bind every work item to `VerificationEnvelope` receipts, `HolisticCheckpoint` snapshots, `TrustRank` taint tags, and `Cedar` gates across `Ratatui` and `srx-ui`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves engineering teams can replace SaaS issue trackers with offline-first, Git-ref-backed operation logs and an incremental SQLite FTS5 read cache.
* `v0.12.0` confirms that removing repo-wide locks enables simultaneous CLI, TUI, and web access over shared Git refs.

### How Sharbh Outperforms or Uses It

* **Clean-room pure-Rust engine (`Supersede`):** Sharbh implements append-only CRDT issues, epics, sprints, and Kanban boards in `refs/sharbh/issues/*` and `refs/sharbh/boards/*` under `MIT` with zero `GPL-3.0` code copied.
* **Unified `srx-index.db` query plane:** Materializes Git-ref issues, docs, backlinks, and code symbols into one shared SQLite FTS5 database powering CLI, desktop, web, and agents.
* **Native Task DAG + `ChangeId` provenance:** Every issue links directly to `srx-kernel` tasks, `VerificationEnvelope` receipts, and `HolisticCheckpoint` snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft dependencies inside core ADE crates.
* Siloed Go issue trackers duplicating SQLite caches and web servers outside `srxd`.

---

## Primary Sources

* [git-bug/git-bug GitHub repository](https://github.com/git-bug/git-bug)
* [git-bug v0.12.0 release notes](https://github.com/git-bug/git-bug/releases/tag/v0.12.0)
* [Linuxiac coverage of git-bug v0.12.0 SQLite FTS5 overhaul](https://linuxiac.com)

## Cross-References

* [ADR-0002: Local-First CRDT Collaboration](../../adr/0002-crdt.md)
* [ADR-0003: Search and Indexing Architecture](../../adr/0003-search.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [Radicle Dossier](../radicle/README.md)
* [Design Directory Index](../README.md)
