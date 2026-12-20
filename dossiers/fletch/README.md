# Fletch

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** `https://github.com/fwdai/fletch` (`fwdai/fletch`; public beta)
* **Access & License:** **Open Source (Copyleft, Public Beta)** (`AGPL-3.0`; free beta with no API markup; incompatible with Sharbh `MIT` core)
* **Language / Stack:** **Tauri** native **macOS 13+** IDE, **macOS Seatbelt**, **Linux micro-VMs**, vendored `codegraph` **MCP** server
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fwdai/fletch` | SPDX `AGPL-3.0` | release `v0.8.35` | stars `40` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop IDE workflow only; no standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal interface. |
| **Desktop GUI** | Native (macOS only) | Tauri desktop app requires macOS 13 or later. No Linux or Windows build. |
| **IDE** | Full (Beta) | Agentic workbench for parallel `Claude Code`, `Cursor`, and `Codex` sessions. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Shared-object Git clones:** Each agent receives a full repository clone backed by shared Git objects. This lowers disk overhead and keeps spawn cost small.
* **Dual sandbox engines:** Fletch seals agent filesystem and network access with macOS Seatbelt (`sandbox-exec`) or Linux micro-VMs.
* **Mirror symbol and call-graph index:** Fletch runs a vendored `codegraph` tool inside a throwaway mirror clone. A background watcher updates the index after edits.
* **Shared `MCP` context server:** Agents query one local `MCP` server for symbol definitions, references, and call-graphs instead of grep scans.

---

## Architectural Trade-offs and Limitations

* **Copyleft license and beta status:** `AGPL-3.0` blocks reuse in Sharbh's `MIT` core. Public beta status leaves APIs and upgrade paths unstable.
* **macOS-only lock-in:** Heavy reliance on macOS Seatbelt and macOS 13+ APIs excludes Linux, Windows, SSH TUI, Web, Mobile, Tablet, and TV.
* **Tauri WebView shell:** WebView UI layers carry higher memory and IPC overhead than pure-Rust native rendering.
* **Mirror clone overhead:** A throwaway mirror clone plus separate watcher process duplicates repository metadata beside agent clones.
* **Wrapped external CLIs:** Fletch manages `Claude Code`, `Cursor`, and `Codex` externally rather than a native Rust harness with `ChangeId` diffs.

---

## How Sharbh Surpasses or Uses This

### What Makes Fletch Effective Today

* Seals parallel agents under Seatbelt or Linux micro-VMs instead of raw host execution.
* Gives isolated clones a shared live symbol and call-graph `MCP` server to cut blind file searches.
* Cuts clone duplication cost via shared Git object stores.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Permissive `MIT` cross-platform stack:** Sharbh runs on macOS, Linux, Windows, Web, Mobile, Tablet, and TV without macOS-only locks.
* **Native `SCIP` and Tree-sitter index:** `srx-index` shares incremental symbol and call-graph queries without a throwaway mirror clone.
* **CoW worktrees with unified sandboxes:** APFS/Btrfs/ZFS CoW worktrees pair directly with Seatbelt, Landlock, `seccompiler`, `WASI 0.3`, and `Cedar` policies.
* **First-party agent and diff engine:** `srx-agent` and `ChangeId` stacked diffs eliminate third-party CLI wrapper fragility.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing that prevents permissive reuse inside `MIT` core crates.
* macOS-only desktop exclusivity with zero Linux, Windows, TUI, Web, Mobile, Tablet, or TV coverage.
* External throwaway mirror clones and beta-stage instability.

---

## Cross-References

* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [MCP Dossier](../mcp/README.md)
* [LSIF and Stack Graphs Dossier](../lsif-stack-graphs/README.md)
* [SCIP Dossier](../scip/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
