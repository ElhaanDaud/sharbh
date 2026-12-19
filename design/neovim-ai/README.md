# Neovim AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **Apache-2.0** (`yetone/avante.nvim` under `avante-corp` and `olimorris/codecompanion.nvim`)
* **Language / Stack:** Lua (Neovim APIs, `nui.nvim`, Tree-sitter, LSP diagnostics) + Rust/Python helpers in `avante.nvim`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Neovim AI (`avante.nvim`, `codecompanion.nvim`)**

---

## Core Concepts & Technical Mechanisms

These two `Apache-2.0` Neovim plugins pioneered lightweight terminal-native AI editing and clean protocol boundaries without Electron.

* **`avante.nvim`:** Delivers a sidebar (`:AvanteAsk`) and inline edit (`:AvanteEdit`) workflow with selective hunk-level unified diff apply/reject, `@`/`#` context mentions, `avante.md` repo rules, fast-apply edit models, and MCP tool calling. Uses mixed Lua plus Rust/Python helpers for parsing and token/tool work.
* **`codecompanion.nvim`:** Separates provider **Adapters** from **Interactions** and acts as a native **ACP (Agent Client Protocol)** client hosting external CLI agents (Claude Code via bridge, Codex, Gemini CLI, Goose, OpenCode) alongside native MCP support, slash-command context injection, and `CLAUDE.md` / `.cursor/rules` parsing.

---

## Architectural Trade-offs & Limitations

* **Bound to Neovim's buffer/split model:** Cannot provide GPU-rendered worktree DAGs, embedded audio/video collab rooms, Refinery queues, or live visual DOM previews.
* **Mixed-language packaging:** `avante.nvim` combines Lua, Rust, and Python helper builds, increasing local install fragility.
* **Missing kernel isolation:** Runs inside the editor's host user context without `ade-sandbox` OS confinement, `Cedar` policy authorization, or non-rewindable audit ledgers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Selective hunk-level diff apply/reject keeps human review fast and surgical right inside the buffer.
* `codecompanion.nvim`'s Adapter/Interaction split cleanly isolates external coding agents behind ACP and MCP boundaries.
* Lightweight terminal-first ergonomics avoid Electron/Chromium memory overhead.

### How Sharbh Outperforms or Uses It
* **Native Rust hunk-level diff UX:** `ade-editor-core` and `ade-ui` (GPU desktop + Ratatui TUI baseline) deliver hunk-level selective apply/reject, `@`/`#` symbol mentions backed by `ade-index-worker` (SCIP/LSP/FTS5), and `AGENTS.md` rules with zero Lua or Python glue.
* **Clean-room ACP/MCP ports:** Sharbh exposes `rmcp` MCP hosting inside `ade-agent-worker` and optional BYO-subscription `ACP` bridges strictly as out-of-process escape hatches—keeping all first-party editing and agent loops in pure Rust.
* **Hardened execution & undo:** Diff acceptance connects directly to `ade-vcs` (`ChangeId` provenance, `.ade/taste.md` learning from accepted/rejected hunks) and `HolisticCheckpoint` rollback behind `ade-sandbox`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling agent workflows to Neovim-only Lua APIs and split-buffer UI limits.
* Multi-language Lua/Rust/Python build toolchains per plugin install.
* Unsandboxed editor-child tool execution without `Cedar` deny-wins policies or `Airgap-Local` egress controls.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
