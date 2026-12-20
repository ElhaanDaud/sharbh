# jcode

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** `https://github.com/1jehuang/jcode` (`1jehuang/jcode`, ~22,818 GitHub stars)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Rust** single daemon, **Ratatui** TUI, `crates/jcode-harness-api` (NDJSON socket API), companion `agentgrep`
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `1jehuang/jcode` | SPDX `MIT` | release `v1.11.7` | stars `22,829` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Fast ~14 ms boot CLI and NDJSON socket control surface. |
| **TUI** | Full | Lightweight Ratatui TUI attached to the shared background daemon. |
| **Desktop GUI** | None | No native graphical desktop client. |
| **IDE** | None | No integrated code editor, LSP panel, or visual diff workbench. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Low-RSS single-daemon harness:** One Rust daemon owns multiple live agent sessions at roughly 10–30 MB RSS each. Dozens of agents run concurrently on one laptop.
* **Sub-50 ms startup:** Native Rust cold boot reaches about 14 ms, which removes sequential startup friction in swarm workflows.
* **Shared-repo conflict alerts:** The daemon tracks files read or edited across concurrent agents and warns when parallel edits risk stale diffs.
* **Compact retrieval (`agentgrep`):** Companion `agentgrep` pairs lexical search with structural function context. It trims output adaptively without a background vector daemon.
* **Self-modification and hot reload:** `jcode` can edit, build, test, and hot-reload its own binary across attached sessions.
* **Programmatic NDJSON API:** `crates/jcode-harness-api` exposes socket-based NDJSON control for external scripts and SDKs.

---

## Architectural Trade-offs and Limitations

* **Terminal-only footprint:** `jcode` omits Desktop GUI, IDE, Web, Mobile, Tablet, and TV surfaces.
* **Self-modification risk:** Unbounded self-rebuild and hot-reload workflows increase supply-chain and stability risk without strict `Cedar` gates and signed rollbacks.
* **No default CoW worktree isolation:** Conflict alerts catch collisions after access. Agents do not start in separate CoW worktrees.
* **No native kernel sandbox enforcement:** Parallel local swarms require explicit OS confinement (Seatbelt, Landlock, `seccompiler`) and `srx-oracle` checks.
* **Missing VCS and collaboration layer:** `jcode` omits `ChangeId` stacked diffs, `SCIP` cross-repo indexing, and E2E-encrypted P2P review.

---

## How Sharbh Surpasses or Uses This

### What Makes jcode Effective Today

* Proves that one shared Rust daemon holds dozens of parallel coding agents at ~10–30 MB RSS and ~14 ms boot.
* Tracks concurrent file touches inside the daemon to catch stale edits early.
* Pairs compact lexical-plus-structural retrieval (`agentgrep`) with a clean NDJSON socket API.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Hardened `srxd` daemon:** `srxd` keeps `<15 MB` base RSS. Each agent runs in a disposable worker with Seatbelt, Landlock, and `Cedar` policies.
* **CoW worktrees over conflict warnings:** Parallel agents edit separate APFS/Btrfs/ZFS CoW worktrees with `ChangeId` stacked diffs instead of one shared checkout.
* **Immutable signed binaries:** Sharbh rejects live daemon self-edits and ships reproducible signed builds with automatic rollback.
* **Full six-surface ADE:** `srx-editor`, `srx-ui`, and `iroh` P2P extend daemon-backed swarms across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Live daemon self-edits without reproducible signature gates.
* Shared working-tree collision detection in place of isolated CoW worktrees and OS sandboxes.
* Terminal-only scope with zero graphical editor, Web, Mobile, Tablet, or TV clients.

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [Pi Dossier](../pi/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
