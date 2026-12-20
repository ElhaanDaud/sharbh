# Codewhale

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** `https://github.com/codewhale-hq/Codewhale` (`codewhale-hq/codewhale`, ~41,289 GitHub stars; crates.io `codewhale-cli`, npm launcher `codewhale`)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Rust** workspace (`crates/cli`, `crates/tui`, `crates/engine`, `crates/sandbox`), **Ratatui**, **Seatbelt**, **Bubblewrap**, **Landlock**, **MCP**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `codewhale-hq/Codewhale` | SPDX `MIT` | release `v0.10.5` | stars `41,289` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive CLI plus headless `codewhale exec` mode for automation. |
| **TUI** | Full | Rich full-screen Ratatui terminal interface with sub-fleet views. |
| **Desktop GUI** | Native | Signed macOS (Apple Silicon and Intel) and Linux (AppImage and `apt`) desktop apps. |
| **IDE** | None | Coding agent workspace only; no full LSP code editor or symbol debugger. |
| **Web** | Partial | Workspace ships web interface components for remote browser views. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Multi-provider Rust agent:** Codewhale (formerly `deepseek-tui`) supports `OpenAI`, `Anthropic`, `DeepSeek`, `Ollama`, and custom endpoints from one Rust core.
* **OS sandbox crate (`crates/sandbox`):** macOS runs `seatbelt.rs` (`sandbox-exec`) automatically. Linux uses `bwrap.rs` (opt-in `prefer_bwrap`) plus `landlock.rs` and `process_hardening.rs`.
* **Credential path guard:** Inside sandbox mode, commands cannot read `~/.ssh`, `~/.aws`, or local `.env` files.
* **Session receipts:** Codewhale logs modified files, shell commands, exit codes, web requests, `MCP` calls, sub-agent actions, approvals, and token costs.
* **Undo and rollback:** Structured session snapshots let operators inspect past turns and roll back failed workspace edits.
* **Sub-agent fleets and `MCP`:** A coordinator spawns parallel sub-agents and connects external tools through `MCP` plugins.

---

## Architectural Trade-offs and Limitations

* **No Windows OS sandbox:** Windows lacks a native sandbox backend in `crates/sandbox` and falls back to prompt-based approvals.
* **Missing IDE and VCS stack:** Codewhale omits a native `ropey` editor, `ChangeId` stacked diffs, and CoW worktree DAGs.
* **No crash-isolated multiplexer:** Agent sessions do not run inside a multi-surface persistent PTY daemon with SSH/Web/Mobile handoff.
* **Approval-heavy policy layer:** Binary Full Access vs sandbox modes lack fine-grained, argument-scoped `Cedar` ABAC policies.
* **Unblinded verification:** Session receipts audit past actions accurately, yet Codewhale lacks a blinded `srx-oracle` gate for independent proof runs.

---

## How Sharbh Surpasses or Uses This

### What Makes Codewhale Effective Today

* Ships high-signal **session receipts** with full file, command, `MCP`, approval, and cost traces plus fast rollback.
* Enforces real kernel sandboxes (`Seatbelt`, `Bubblewrap`, `Landlock`) that block `~/.ssh`, `~/.aws`, and `.env` reads.
* Reaches terminal, web, and signed macOS/Linux desktop users under a clean `MIT` Rust workspace.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Signed immutable receipts plus `srx-oracle`:** Sharbh extends session receipts with `blake3` Merkle chains and blinded verification tests before merge.
* **Cross-platform sandbox parity:** Sharbh enforces `Cedar` policies and `WASI 0.3` / AppContainer / Seatbelt / Landlock isolation across macOS, Linux, and Windows.
* **Full ADE unification:** `srx-ui` fuses terminal agents with `srx-editor`, `srx-pty`, CoW worktrees, `ChangeId` stacked diffs, and `iroh` P2P collaboration.
* **Mobile, Tablet, and TV reach:** One `srxd` daemon exposes live receipts and approval cards on all six device surfaces.

### Structural Weaknesses Sharbh Refuses to Inherit

* Windows sandbox gaps that degrade to manual prompt fatigue.
* Coarse Full Access toggles instead of default-deny `Cedar` capability policies.
* Standalone agent scope separated from an integrated editor, multiplexer daemon, and stacked-diff VCS.

---

## Cross-References

* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
