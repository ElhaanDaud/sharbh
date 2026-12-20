# Foremerge

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** `https://github.com/naw103/foremerge` (single Rust binary; `foremerge setup all`)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Rust** (`tokio`, `clap`, bundled `rusqlite`), **SQLite** in `.git/common-dir`, **MCP** over `stdio`
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `naw103/foremerge` | SPDX `Apache-2.0` | release `v1.0.0` | stars `411` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Setup, intent query, lease inspection, and verification gate commands. |
| **TUI** | None | No live terminal dashboard of active intent claims. |
| **Desktop GUI** | None | No native desktop conflict graph. |
| **IDE** | Partial | Connects to Cursor, Claude Code, and Codex through MCP `stdio` tools. |
| **Web** | None | No browser interface. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Pre-write intent collision protocol:** Foremerge detects logical contradictions between parallel agents before code writes or merges occur. For example, `symbol:PaymentService=replace` collides with `symbol:PaymentService=extend` even across separate files.
* **Shared SQLite ledger:** State lives inside a single local SQLite file under Git common metadata (`.git/common-dir`). Worktrees share coordination data without a separate network daemon.
* **Deterministic, model-free rules:** Fixed semantic rules classify collisions such as `destructive_vs_additive` without LLM calls. Results remain reproducible, explainable, and instant.
* **Advisory leases:** Claims expire automatically and never hold hard locks. A crashed worker cannot stall other active agents in the fleet.
* **MCP server lifecycle:** An `stdio` MCP server exposes roughly 17 to 18 tools for intent registration, overlap checks, and completion.
* **Fingerprint verification gate:** Foremerge executes trusted checks such as `cargo test` against the exact candidate code fingerprint before acceptance.

---

## Architectural Trade-offs and Limitations

* **Single-host SQLite boundary:** Coordination in `.git/common-dir` works locally only and does not span distributed peers or remote workers.
* **Honor-system declarations:** Agents must declare accurate symbol intents upfront. Misdeclared or skipped intents bypass deterministic overlap checks.
* **No AST ground-truth check:** Foremerge verifies declared scope strings rather than actual `tree-sitter` or `SCIP` symbol mutations during edits.
* **SQLite contention under burst load:** Many concurrent worktrees compete for single-writer transactions inside `.git/common-dir`.
* **No visual collision graph:** Operators inspect conflicts via text/MCP payloads without a GUI or TUI timeline.

---

## How Sharbh Surpasses or Uses This

### What Makes Foremerge Effective Today

* Catches logical multi-agent collisions (`replace` vs `extend`) before expensive merge failures occur.
* Uses fast, deterministic, model-free rules plus non-blocking advisory leases.
* Pairs a single Rust binary with MCP tools and fingerprint-bound verification gates.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Daemon-native intent DAG:** `srx-orchestrator` tracks live intent claims in memory with durable event logs inside `srxd` and zero SQLite lock contention.
* **AST-verified scope enforcement:** `srx-index` (`SCIP` and `tree-sitter`) compares actual edited symbols against declared leases to catch undeclared drift.
* **Peer-to-peer sync:** Optional `iroh` and `loro` CRDT replication shares intent leases across remote machines without central servers.
* **Blind `srx-oracle` proofs:** Verification gates run inside isolated `srx-sandbox` containers with cryptographic patch fingerprints.
* **Visual conflict surface:** `srx-ui` graphs active leases, overlap warnings, and merge queues across CLI, TUI, Desktop GUI, Web, Mobile, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-machine `.git/common-dir` SQLite files that cannot coordinate remote or P2P teams.
* Honor-system intent strings with no AST or `SCIP` check against real file edits.
* Headless advisory checks with no visual overlap graph or sandboxed oracle gate.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
