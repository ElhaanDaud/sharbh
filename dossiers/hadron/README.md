# Hadron

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/s0lda/hadron` (`s0lda/hadron`, ~35 GitHub stars; Rust workspace)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Rust** (`hadron` GPUI desktop app, `hadron-gluon` daemon, `hadron-forge-mcp` server), **Tree-sitter**, **blake3**, **Seatbelt**, **Landlock**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `s0lda/hadron` | SPDX `Apache-2.0` | release `v0.34.11` | stars `35` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs workspace daemon and MCP server binaries. No full standalone terminal multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal user interface. |
| **Desktop GUI** | Native (GPUI) | Rust GPUI app shows live agent logs and Merge Gate queues. |
| **IDE** | None | Coordinates agent runs only; no full code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **`hadron-gluon` daemon:** This daemon manages agent lifecycles, isolated Git worktrees, and the append-only `.hadron/field.jsonl` log.
* **AST edit-by-hash MCP (`hadron-forge-mcp`):** Agents edit Tree-sitter AST blocks addressed by `blake3` hashes instead of fragile line numbers. Stale hashes cause deterministic rejection and stop silent overwrites.
* **Fail-closed Merge Gate:** Before any branch merges into `main`, `hadron-gluon` rebases the branch and runs workspace tests. It rejects failed checks with structured diagnostics.
* **Static diff audits:** The Merge Gate invokes `RedTeamAuditor`, `InvariantLinter`, and optional `.hadron/rules.json` rules for secret and invariant checks.
* **OS sandbox enforcement:** Hadron applies macOS Seatbelt (`sandbox-exec`) and Linux Landlock rules directly in kernel space. Agents run without heavy virtual machines or Docker containers.

---

## Architectural Trade-offs and Limitations

* **Small ecosystem and maturity:** At roughly 35 stars, Hadron has limited community review and sparse production battle data.
* **Desktop-heavy surface:** Hadron ships a GPUI desktop app without TUI, Web, Mobile, Tablet, or TV surfaces.
* **Line-oriented Git base:** Isolated Git worktrees still rely on `git` CLI (`GPL-2.0`) rebase semantics and lack CoW filesystem snapshots.
* **No unified ADE layer:** Hadron omits a `ropey` editor, `ChangeId` stacked diffs, formal `srx-oracle` proofs, and P2P collaboration.
* **Rule-file trust gap:** Project-local `.hadron/rules.json` files need strict trust gates so untrusted repositories do not weaken enforcement.

---

## How Sharbh Surpasses or Uses This

### What Makes Hadron Effective Today

* Replaces fragile line-number edits with `blake3`-hashed Tree-sitter AST block edits inside `hadron-forge-mcp`.
* Enforces a fail-closed Merge Gate with automatic rebase, static secret audits, and workspace test runs.
* Uses native macOS Seatbelt and Linux Landlock sandboxes without container startup delays.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `MIT` pure-Rust stack:** Sharbh keeps core code under `MIT` across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.
* **Verified AST edits with CoW worktrees:** Sharbh combines content-hashed Tree-sitter edits with APFS/Btrfs/ZFS CoW worktrees and `ChangeId` stacked diffs.
* **Fail-closed policy engine:** `Cedar` policies govern every tool call and MCP server, and untrusted repository configs cannot relax rules.
* **Blinded verification gate:** `srx-oracle` executes hidden tests and formal checks before merge, beyond local diff linters.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-surface GPUI desktop focus with zero TUI, Web, Mobile, Tablet, or TV access.
* Unverified repository rule files that risk policy relaxation on untrusted checkouts.
* Small single-maintainer surface without signed supply-chain attestations or crash-isolated PTY persistence.

---

## Cross-References

* [Claude Squad Dossier](../claude-squad/README.md)
* [dmux Dossier](../dmux/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
