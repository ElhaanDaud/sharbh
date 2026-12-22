# Worktree Plumbing, Graph Indexes, and Peer Agent Coordination

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols, and CNCF/Kubernetes (Track 16A)
* **Access & License:** `MIT`, `Apache-2.0`, and several unverified entries in harvest metadata
* **Language / Stack:** Rust, SQLite, Tree-sitter, NATS JetStream, ClickHouse, and MCP servers
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [hungnguyenthac/rem-graph](https://github.com/hungnguyenthac/rem-graph) | [amaar-mc/wit](https://github.com/amaar-mc/wit) | [clash-sh/clash](https://github.com/clash-sh/clash) | [rohansx/workz](https://github.com/rohansx/workz)
* **Scope:** 11 repositories for worktree isolation, conflict guards, branch-scoped code graphs, and agent messaging
<!-- srx:research:start -->
* **Verified Snapshot:** repo `HungNguyenThac/rem-graph` | SPDX `MIT` | release `v1.1.0` | stars `47` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Most tools run as local Rust or helper CLIs for worktrees, locks, and context. |
| **TUI** | Partial | `gwm-cli` ships a native Rust terminal UI for worktrees and active agents. |
| **Desktop GUI** | None | No entry ships a full desktop ADE workspace. |
| **IDE** | Partial | MCP servers (`rem-graph`, `AIDrive`, `Loom`) plug into external editors and CLIs. |
| **Web** | None | No entry ships a browser IDE; ClickHouse Loom exposes a backend API. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Worktree lifecycle wrappers:** CLIs such as `wit`, `workz`, and `gwm-cli` wrap `git worktree add/remove` with symlinked caches, `.env` copying, and auto-cleanup hooks.
* **Proactive merge-conflict detection:** Tools like `clash` run periodic dry-run merge checks across active worktrees to alert parallel agents before conflicting edits grow.
* **Branch-scoped AST/symbol graphs:** `rem-graph` indexes Tree-sitter definitions per branch inside SQLite so parallel agents never clobber one shared index.
* **Message bus adapters:** Peer coordination utilities pair local SQLite queues or external `NATS JetStream` / `ClickHouse` brokers with MCP tools.

---

## Core Concepts and Technical Mechanisms

This group tracks eleven worktree utilities, function-level lock guards, branch-isolated code graphs, and peer messaging backends. Sharbh unifies these capabilities inside its native Rust workspace daemon.

```mermaid
flowchart LR
    Repo["Primary Git Repository"] --> Wt["Worktree Wrappers (wit / workz / gwm-cli)"]
    Wt --> Guard["Conflict Guard (clash dry-run merge)"]
    Wt --> Graph["Branch-Scoped Graph (rem-graph + Tree-sitter)"]
    Wt --> Bus["Peer Coordination (MCP / NATS JetStream)"]
    Guard --> Merge["Human or Queue Merge"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **rem-graph** | `hungnguyenthac/rem-graph` | `MIT` | Rust, MCP | Builds a local branch-isolated code graph with shared terms and verified flows for 15+ agents. | `topic-git-worktree-agent.json` (41 stars) |
| **wit** | `amaar-mc/wit` | Unverified (not in harvest) | Tree-sitter | Locks individual functions rather than whole files to warn agents before edit conflicts. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **clash** | `clash-sh/clash` | `MIT` | Rust | Detects and prevents merge conflicts across parallel Git worktrees for coding agents. | `topic-git-worktree-agent.json` (66 stars) |
| **workz** | `rohansx/workz` | `MIT` | Rust | Syncs dependencies and isolates ports, databases, and compose stacks per agent worktree. | `topic-git-worktree-agent.json` (96 stars) |
| **gwm-cli** | `kbrdn1/gwm-cli` | `Apache-2.0` | Rust | Manages worktrees, setup hooks, issue links, and agent status in one binary without Git CLI. | `topic-git-worktree-agent.json` (158 stars) |
| **aisync** | `MaxonT/aisync` | Unverified (not in harvest) | CLI | Shares one rules file and hash-chained journal; exits with code 3 on duplicate file claims. | `awesome-agent-orchestrators.md` |
| **AIDrive** | `icedracon/AIDrive` | Unverified (not in harvest) | MCP | Shares a local versioned workspace with source-linked decisions and reviewable handoffs. | `awesome-agent-orchestrators.md` |
| **Reason Network** | `reason-machines/reason-network` | Unverified (not in harvest) | P2P Daemon | Connects teammate agents over end-to-end encrypted peer messaging across seven CLIs. | `awesome-agent-orchestrators.md` |
| **carryctx** | `xuepoo/carryctx` | `MIT` | Rust, SQLite | Stores offline tasks, checkpoints, worktrees, and read-only team context in local SQLite. | `topic-git-worktree-agent.json` (28 stars) |
| **Cotal** | `cotal-ai/cotal` | Unverified (not in harvest) | NATS JetStream | Runs pub/sub presence, channels, durable direct messages, and role anycast across agents. | `awesome-agent-orchestrators.md` |
| **Loom** | `clickhouse/loom` | Unverified (not in harvest) | ClickHouse, MCP | Hosts shared agent memory, document search, and code indexes on a ClickHouse backend. | `awesome-agent-orchestrators.md` |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Worktree wrapper CLIs (`workz`, `gwm-cli`)** | Added single-binary Rust setup hooks, cache links, and port isolation per worktree. | Reduced manual `git worktree` friction for parallel agents. |
| **Conflict & symbol locks (`clash`, `wit`, `aisync`)** | Added dry-run merge guards, function-level locks, and exit-code `3` duplicate-claim checks. | Caught colliding parallel edits before merge time. |
| **Branch-scoped graphs & buses (`rem-graph`, `Cotal`, `Loom`)** | Paired per-branch `Tree-sitter` SQLite graphs with `NATS`/`ClickHouse` messaging backends. | Separated parallel branch context at high external-backend cost. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Primitive | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| Worktree setup hooks | Repo-local | Symlinks caches, copies `.env`, and allocates per-worktree ports (`workz`, `gwm-cli`). |
| Branch-scoped SQLite path | Per-branch | Isolates `Tree-sitter` symbol graphs per branch (`rem-graph`, `carryctx`). |
| Exit code `3` claim guard | CLI protocol | Signals duplicate file claim conflicts across workers (`aisync`). |
| External broker endpoints | Optional infra | Configures `NATS JetStream` (`Cotal`) or `ClickHouse` (`Loom`) servers. |

---

## Developer Workflow Analysis

1. **Provision worktree:** Developer runs `workz` or `gwm-cli` to add a worktree, copy `.env`, and assign isolated ports.
2. **Acquire symbol/file lock:** Parallel agents register claims via `wit`, `aisync`, or `rem-graph` MCP calls.
3. **Check dry-run merges:** `clash` runs periodic merge-tree checks across active branches to flag conflicts early.
4. **Exchange peer context:** Agents publish status or decisions over SQLite, P2P, `NATS`, or `ClickHouse` backends.
5. **Reconcile manually:** Team cleans orphaned `.git/worktrees` locks and `.env` copies after crashes.

---

## Empirical Metrics and Benchmarks

* **Worktree provisioning speed:** Full `git worktree add` without OS copy-on-write reflinks (`APFS` clonefile / `Btrfs` / `XFS`) duplicates build artifacts and slows spin-up (`Unmeasured` against `srx-vcs` CoW leases).
* **Dry-run conflict detection overhead:** Periodic `git merge-tree` polling scales with active branch pairs (`O(N^2)`) without incremental `ChangeId` dependency tracking (`Unmeasured`).
* **External broker RAM overhead:** Standalone `NATS` or `ClickHouse` servers exceed solo laptop budgets versus single-writer SQLite in `srxd`.

---

## Security Posture, CVEs, and User Pain Points

* **Ignored-file secret leakage:** Naive `.env` copying helpers duplicate sensitive credentials across dozens of temporary worktrees without automatic cleanup.
* **Stale lock files:** Crashed CLI wrappers leave orphaned `.git/worktrees` admin metadata and stale function locks.
* **Unverified licensing:** Several entries omit explicit SPDX headers, barring direct crate reuse inside Sharbh's `MIT` workspace.
* **Missing OS sandboxing:** Worktree isolation alone stops accidental file collisions, not malicious shell commands or network exfiltration.

---

## Architectural Trade-offs and Limitations

* **Stitched point solutions:** Teams must assemble separate binaries for worktrees, port isolation, function locks, code graphs, and team chat.
* **Heavy external backends:** NATS JetStream and ClickHouse clusters add heavy operations cost for solo developers and offline laptops.
* **Advisory lock races:** Function locks and exit-code file claims cannot stop out-of-band shell edits unless enforced by the workspace broker.
* **Inconsistent VCS abstraction:** Raw Git worktree wrappers duplicate object directories on disk and skip copy-on-write (`APFS clonefile`, `FICLONE`) savings.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Fast single-binary Rust worktree tools (`rem-graph`, `clash`, `workz`, `gwm-cli`, `carryctx`); function-level conflict checks (`wit`); E2EE peer idea (`Reason Network`). |
| **Weaknesses** | Fragmented 11-tool stitching; `.env` secret duplication across worktrees; `O(N^2)` merge-tree polling; heavy `NATS`/`ClickHouse` backends; unverified licenses; no OS sandbox. |
| **Opportunities** | Unifying CoW worktrees, port/DB leases, symbol locks, and `iroh` P2P inside `srxd` removes five separate CLI tools. |
| **Threats** | Integrated pure-Rust kernels (`srx-vcs` + `srx-env` + `srx-index` + `srx-sync`) replace stitched point utilities completely. |

### Strategic Takeaways

* Combine CoW worktrees (`APFS clonefile`/`FICLONE`), automatic port/DB leases (`srx-env`), and symbol-level locks (`srx-index`) inside one `srxd` daemon.
* Eliminate external `NATS` and `ClickHouse` servers in favor of single-writer SQLite and `iroh` P2P.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Stitched plumbing (`11` repos)** | `MIT`, `Apache-2.0`, unverified entries | Multiple Rust CLIs + optional `NATS`/`ClickHouse` (`Unmeasured` RSS) | High ops & integration cost; non-CoW disk duplication |
| **Raw `git worktree` scripts** | `GPL-2.0` CLI + shell scripts | Slow disk copies; zero symbol locks or port leases | Manual `.env` leak and stale-lock toil |
| **Sharbh (`srx-vcs` + `srx-env` + `srx-index`)** | Pure-Rust **`MIT`** unified kernel | CoW reflinks + single SQLite + `iroh`; full `Airgap-Local` | Zero license cost; zero external broker ops |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Parallel agent operator** | Run many agents without port clashes, DB clashes, or duplicate file edits. | Low switching cost: replace `workz`+`clash`+`wit` with `srx-vcs` + `srx-env`. |
| **Monorepo systems dev** | Keep branch-isolated code graphs fresh without clobbering one index. | Easy migration to `srx-index` immutable `base_tree_oid` + delta graphs. |
| **Offline / solo engineer** | Coordinate agents and checkpoints without deploying `NATS` or `ClickHouse`. | Strong pull to embedded SQLite + `iroh` inside `srxd`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Plumbing Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated local message buses allow forged peer messages. | Authenticate peers via `SO_PEERCRED` sockets and `iroh` Ed25519 IDs. |
| **Tampering** | Advisory function locks cannot stop out-of-band shell edits. | Enforce brokered claims and CoW worktrees inside `srx-sandbox`. |
| **Repudiation** | Stale or crashed lock logs lose who edited conflicting spans. | Key edits and claims on immutable `ChangeId` in `srx-audit.db`. |
| **Information Disclosure** | `.env` copy helpers duplicate secrets across temporary worktrees. | Never copy `.env` secrets; inject via `srx-sandbox` egress proxy. |
| **Denial of Service** | `O(N^2)` merge-tree polling and non-CoW copies fill CPU and disk. | Use CoW reflinks and incremental `ChangeId` conflict checks. |
| **Elevation of Privilege** | Worktree isolation alone allows malicious commands to hit host OS. | Pair every worktree with `Cedar` + `Landlock`/`seccomp`/Seatbelt. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Temporary worktree retains `.env` secrets** | High | High | Worktree cleanup audit | Inject secrets via host egress proxy; zero `.env` copying. |
| **Crash leaves orphaned lock / worktree** | Medium | High | Lease expiry check | Use transactional WAL leases inside `srx-kernel.db`. |
| **Advisory lock bypassed by shell edit** | High | Medium | Conflict check | Enforce sandboxed writes + `Refinery` merge gate. |
| **Unverified-license daemon enters core** | Critical | Low | `cargo-deny` / audit | Study concepts clean-room; keep core 100% allowlisted `MIT`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Parallel agent operators, monorepo systems developers, and CLI toolsmiths automating multi-worktree isolation, port allocation, and merge-conflict checks. |
| **Positioning & Messaging** | Positions `11` repos (`gwm-cli` `158` stars, `workz` `96`, `clash` `66`, `rem-graph` `47`, `carryctx` `28`) as modular Rust, SQLite, and MCP worktree plumbing. |
| **Distribution & Acquisition Channels** | Distributes via `crates.io`, GitHub (`rem-graph` `v1.1.0`, `clash`, `workz`, `gwm-cli`), standalone `MCP` servers (`AIDrive`, `Loom`), and `NATS JetStream` or `ClickHouse` adapters. |
| **Pricing, Packaging & Monetization** | Open-source tools (`MIT`, `Apache-2.0`, plus unverified SPDX entries in harvest) with `$0` license cost; external `NATS` or `ClickHouse` clusters add infra cost (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Lands via single-purpose CLI installs (`workz` `.env`/port setup, `clash` dry-run merges, `wit` function locks), then layers external graph/message buses (`rem-graph`, `Cotal`, `Loom`). |
| **Ecosystem, Partnerships & Moats** | Connects via `MCP` tools, branch-scoped `Tree-sitter` SQLite graphs (`rem-graph`), exit-code `3` file-claim protocols (`aisync`), and E2EE P2P messaging (`Reason Network`). |
| **Retention, Expansion & Risks** | Risks include stitching `11` fragmented tools, `.env` secret copies across worktrees, orphaned `.git/worktrees` locks, `O(N^2)` merge polling, heavy `NATS`/`ClickHouse` ops, and advisory-only locks. |

### Sharbh Counter-GTM Playbook

* Target teams exhausted by assembling separate CLIs (`workz` + `clash` + `wit` + `rem-graph` + `carryctx`), cleaning orphaned `.git/worktrees` locks, or running `NATS`/`ClickHouse` on solo laptops.
* Consolidate CoW `APFS clonefile`/`FICLONE` worktrees in `srx-vcs` (`gix` + `jj` `ChangeId`, `FF-VCS-001`, `ADR-0003`) and port/DB leases in `srx-env` (`ADR-0002`, `ADR-0004`). Add branch-isolated Tree-sitter + SCIP locks in `srx-index` (`ADR-0001`, `ADR-0005`) and SQLite + `iroh` P2P in `srx-sync` (`ADR-0006`, `ADR-0008`).
* Replace advisory function locks, `.env` secret duplication, and `O(N^2)` merge polling with enforced `srxd` WAL leases and egress-proxy secret injection. Enforce `Cedar` + OS sandboxes (`ADR-0007`) and `Refinery` merge queues inside pure `MIT` Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **Strong Rust foundations:** `rem-graph`, `clash`, `workz`, `gwm-cli`, and `carryctx` show fast, local, single-binary worktree ergonomics.
* **Function-level conflict checks:** `wit` and `aisync` catch parallel edit collisions before expensive merge steps fail.
* **Zero-SaaS peer exchange:** Reason Network demonstrates encrypted peer-to-peer messaging between developer agents.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **CoW worktrees in `srx-vcs`:** Sharbh uses `APFS clonefile` and Linux `FICLONE` with `gix` and `jj` `ChangeId` records for instant, low-disk isolation (`ADR-0003`, `FF-VCS-001`).
* **Integrated environment leases:** `srx-env` isolates ports, local DB schemas, and service handles automatically per worktree without external scripts (`ADR-0002`, `ADR-0004`).
* **Symbol-level lease broker:** `srx-index` pairs branch-isolated Tree-sitter and SCIP graphs with live symbol-level conflict warnings inside `srxd` (`ADR-0001`, `ADR-0005`).
* **Built-in P2P and SQLite context:** `srx-sync` uses `iroh` encrypted peer links and local SQLite checkpoints with zero ClickHouse or NATS setup (`ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero requirement to run ClickHouse or NATS JetStream servers for solo local memory or messaging.
* Zero fragmented CLI chain where five separate tools track inconsistent worktree registries.
* Zero advisory-only file claims that lack enforcement across sandboxed agent tool calls.
* Zero reliance on unverified-license daemons inside core Sharbh collaboration paths.

---

## Primary Sources

* [hungnguyenthac/rem-graph](https://github.com/hungnguyenthac/rem-graph)
* [amaar-mc/wit](https://github.com/amaar-mc/wit)
* [clash-sh/clash](https://github.com/clash-sh/clash)
* [rohansx/workz](https://github.com/rohansx/workz)
* [kbrdn1/gwm-cli](https://github.com/kbrdn1/gwm-cli)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Jujutsu Dossier](../jujutsu/README.md)
* [Git 3.0 Dossier](../git-3-0/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [Iroh Dossier](../iroh/README.md)
* [MCP Dossier](../mcp/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
