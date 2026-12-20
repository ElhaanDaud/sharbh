# Raijin

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/raijin-hq/raijin`
* **Access & License:** **Unverified / NOASSERTION** (license terms undetermined upstream; zero code reuse permitted)
* **Language / Stack:** **Rust** (Edition 2024, Cargo resolver 3, `1.94+`) with custom **Inazuma** GPU UI framework
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `raijin-hq/raijin` | stars `4` | pushed `2026-04-22` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Terminal-first launcher and `~/.config/raijin/config.toml` configuration. |
| **TUI** | None | Renders custom GPU block grids instead of a terminal-based SSH client. |
| **Desktop GUI** | Native | Custom **Inazuma** GPU-accelerated desktop terminal ADE. |
| **IDE** | None | Focuses on structured command blocks rather than a full code editor or LSP workspace. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Per-command GPU block grids:** Raijin renders each command and its output as an independent GPU-accelerated block inside the terminal canvas.
* **Custom Inazuma UI engine:** A first-party Rust GPU UI framework replaces DOM or CPU-bound terminal render paths.
* **Structured Nushell output:** Native support parses and displays Nushell structured tables and records without flat text loss.
* **TUI-aware block mode:** Interactive full-screen TUI apps execute inside structured blocks and preserve scrollback history.
* **Compiled-in completions and chips:** Ships 97 context chips and 715 CLI completions inside the binary to avoid external plugin overhead.

---

## Architectural Trade-offs and Limitations

* **Unverified license (`NOASSERTION`):** Missing explicit permissive license terms block code reuse, forks, and Cargo dependency intake under Sharbh policy.
* **Custom UI maintenance burden:** The bespoke **Inazuma** GPU toolkit increases platform and accessibility cost compared with shared standards.
* **Desktop-only reach:** Lacks SSH TUI, Web (`wasm32`), Mobile, Tablet, and TV clients.
* **Static completion maintenance:** Embedded definitions for 715 CLIs create release churn as upstream CLI flags evolve.
* **No ADE orchestration plane:** Lacks CoW worktrees, `ChangeId` stacked diffs, Task DAG IR, `Cedar` sandbox policies, and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Raijin Effective Today

* Targets the current Rust baseline (Edition 2024, Cargo resolver 3) for low-latency GPU terminal output.
* Combines per-command block grids, Nushell structured tables, and TUI-aware block containment.
* Eliminates plugin startup lag because context chips and CLI completions compile into the binary.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Clear `MIT` license boundary:** Sharbh ships auditable `MIT` Rust code with verified transitive Cargo licenses (`cargo-deny`).
* **Six-surface structured blocks:** `srx-ui` exposes structured command blocks and table views across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **Dynamic spec-driven completions:** Sharbh loads versioned completion schemas outside core binary releases so updates never require full recompiles.
* **Full ADE workflow:** `srxd` couples command blocks with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` policies, and `srx-oracle` proofs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unclear or `NOASSERTION` upstream licensing that blocks safe adoption and auditability.
* Single-surface GPU rendering with zero TUI, Web, Mobile, Tablet, or TV support.
* Hard-coded completion catalogs tied strictly to binary release cycles.
* Clean-room boundary: Sharbh copies zero source code, shaders, completions, or templates from Raijin.

---

## Cross-References

* [Warp Dossier](../warp/README.md)
* [WezTerm Dossier](../wezterm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
