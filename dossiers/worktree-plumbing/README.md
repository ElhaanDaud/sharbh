# Worktree Plumbing, Graph Indexes, and Peer Agent Coordination

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols, and CNCF/Kubernetes (Track 16A)
* **Access & License:** `MIT`, `Apache-2.0`, and several unverified entries in harvest metadata
* **Language / Stack:** Rust, SQLite, Tree-sitter, NATS JetStream, ClickHouse, and MCP servers
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [hungnguyenthac/rem-graph](https://github.com/hungnguyenthac/rem-graph) | [amaar-mc/wit](https://github.com/amaar-mc/wit) | [clash-sh/clash](https://github.com/clash-sh/clash) | [rohansx/workz](https://github.com/rohansx/workz)
* **Scope:** 11 repositories for worktree isolation, conflict guards, branch-scoped code graphs, and agent messaging
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `11` repositories (`MIT / Apache-2.0` + unverified harvest entries) | verified `2026-12-20` (`manual`)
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

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **Strong Rust foundations:** `rem-graph`, `clash`, `workz`, `gwm-cli`, and `carryctx` show fast, local, single-binary worktree ergonomics.
* **Function-level conflict checks:** `wit` and `aisync` catch parallel edit collisions before expensive merge steps fail.
* **Zero-SaaS peer exchange:** Reason Network demonstrates encrypted peer-to-peer messaging between developer agents.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **CoW worktrees in `srx-vcs`:** Sharbh uses `APFS clonefile` and Linux `FICLONE` with `gix` and `jj` `ChangeId` records for instant, low-disk isolation.
* **Integrated environment leases:** `srx-env` isolates ports, local DB schemas, and service handles automatically per worktree without external scripts.
* **Symbol-level lease broker:** `srx-index` pairs branch-isolated Tree-sitter and SCIP graphs with live symbol-level conflict warnings inside `srxd`.
* **Built-in P2P and SQLite context:** `srx-sync` uses `iroh` encrypted peer links and local SQLite checkpoints with zero ClickHouse or NATS setup.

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
