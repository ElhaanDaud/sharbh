# Neovim AI (`avante.nvim`, `codecompanion.nvim`)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [yetone/avante.nvim](https://github.com/yetone/avante.nvim) | [olimorris/codecompanion.nvim](https://github.com/olimorris/codecompanion.nvim)
* **Access & License:** Open-source, **Apache-2.0** (both `avante.nvim` and `codecompanion.nvim`)
* **Language / Stack:** Lua (Neovim APIs, `nui.nvim`, Tree-sitter, LSP diagnostics), optional Rust/Python helper binaries in `avante.nvim`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Neovim AI (`avante.nvim`, `codecompanion.nvim`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repos `yetone/avante.nvim` + `olimorris/codecompanion.nvim` | SPDX `Apache-2.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs inside terminal Neovim invocations; headless automation requires custom Lua scripts. |
| **TUI** | Full | Primary surface: sidebar diff panels (`avante.nvim`) and native chat split buffers (`codecompanion.nvim`). |
| **Desktop GUI** | Indirect | Inherits graphical wrappers such as Neovide without native GPU diff/DAG canvases. |
| **IDE** | Partial | Delivers IDE-like AI editing atop Neovim's LSP, Tree-sitter, and picker plugins. |
| **Web** | None | No browser runtime ships. |
| **Mobile** | None | Terminal emulator access only (for example Termux). |
| **Tablet** | None | Terminal emulator access only. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Repository instruction file (`avante.md`):** `avante.nvim` injects project-scoped markdown instructions from the repo root into agent prompts alongside MCP tools.
* **LSP context variables (`codecompanion.nvim`):** Injects live diagnostics and symbol buffers via `@lsp` variables inside plain editable Neovim chat buffers.
* **ACP adapter support (`codecompanion.nvim`):** Bridges external CLI coding agents (such as `OpenCode` via `opencode.nvim`) into Neovim workflows through Agent Client Protocol adapters.
* **Native Rust build helper (`avante.nvim`):** Compiles an optional Rust template/token helper crate for prompt processing and fast diff application.

---

## Core Concepts and Technical Mechanisms

* **Cursor-style hunk diff sidebar (`avante.nvim`):** Selects visual ranges, prompts an LLM, and renders inline accept/reject hunk diffs inside Neovim splits.
* **Buffer-native chat and inline actions (`codecompanion.nvim`):** Treats prompts as standard modal-editable Vim buffers wired to adapters for Anthropic, OpenAI, Ollama, and ACP.
* **Lightweight terminal footprint:** Avoids Chromium and Electron completely by building directly atop Neovim's Lua runtime and LSP/Tree-sitter ecosystem.
* **Zero-vendor lock-in:** Swaps freely across cloud APIs, local Ollama weights, and external ACP agents.

```mermaid
flowchart LR
    Buf["Neovim Buffer + LSP Diagnostics"] --> Avante["avante.nvim (Sidebar Hunk Diff)"]
    Buf --> CC["codecompanion.nvim (Chat Buffer + @lsp)"]
    Avante --> Mcp["avante.md + MCP Tools"]
    CC --> Acp["Multi-Adapter / ACP Bridge"]
    Mcp --> Model["Cloud API / Local Ollama"]
    Acp --> Model
```

---

## Release Notes and Feature Evolution

* **`yetone/avante.nvim` (`Apache-2.0`):** Matured Cursor-style sidebar hunk diffs, `avante.md` repo-root instructions, MCP tool integration, and an optional Rust prompt/diff helper crate.
* **`olimorris/codecompanion.nvim` (`Apache-2.0`):** Added buffer-native chat splits, `@lsp` diagnostics/symbol context variables, and ACP adapters (such as `opencode.nvim`) connecting external CLI agents.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Variable / Stack | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Repo instructions** | `avante.md` | Project-scoped Markdown instructions injected into prompts | `TrustRank`-tagged `.agents/rules/` |
| **`avante.nvim` setup** | Lua plugin config (`nui.nvim`) | Optional Rust helper crate + MCP server wiring | Native `srx-editor` + `srx-mcp` |
| **`codecompanion.nvim` adapters** | Anthropic, OpenAI, Ollama, ACP | Swaps cloud APIs, local weights, and external ACP CLIs | `srx-llm` + optional `ACP` |
| **Context variables** | `@lsp` | Injects active LSP diagnostics and symbol context into chat buffers | Built-in `srx-index` LSP context |

---

## Developer Workflow Analysis

1. **Buffer and LSP load:** Developer opens code in terminal Neovim with active LSP diagnostics and Tree-sitter highlights.
2. **Hunk diff edit (`avante.nvim`):** Developer highlights a visual range, submits a prompt guided by `avante.md`, and accepts or rejects inline sidebar hunks.
3. **Editable chat buffer (`codecompanion.nvim`):** Developer opens a modal-editable chat split referencing `@lsp`, switches between Ollama and cloud adapters, or bridges an ACP CLI agent.
4. **In-place iteration:** Developer stays inside Neovim with zero Electron/Chromium window overhead.

---

## Empirical Metrics and Benchmarks

* **Startup and memory profile:** Exact RSS with full plugin stacks (Lazy.nvim, Telescope, Tree-sitter, Mason, LSP, AI plugins) remains `Unmeasured` inside Sharbh harnesses.
* **Keystroke latency:** Depends on Neovim core and Lua callback latency on large buffers (`Unmeasured` against Sharbh's `<16 ms` target).
* **Diff application accuracy:** Comparative hunk-repair success rates versus hash-anchored edits remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified in core Lua plugins:** Third-party plugin ecosystems and MCP tool hooks expand host execution exposure.
* **No built-in OS sandbox:** Shell and file tools invoked by AI plugins run with full user host privileges unless wrapped externally.
* **Plugin configuration churn:** Coordinating breaking Neovim API updates, Lua dependencies, `avante.nvim` Rust/Make builds, and MCP servers creates maintenance fragility.
* **Untrusted `avante.md` risk:** Automatically reading repository-local instruction files without `TrustRank` tagging exposes indirect prompt-injection paths.
* **Missing worktree isolation:** In-place buffer editing can collide with concurrent terminal agents editing the same checkout.

---

## Architectural Trade-offs and Limitations

* **TUI-bound layout:** Cannot render GPU-accelerated Task DAG graphs, live DOM visual previews, or rich voice/collab canvases natively.
* **No persistent daemon:** Closing the Neovim process interrupts active agent loops and loses live PTY handover.
* **No verification or merge-queue kernel:** Lacks `VerificationEnvelope` holdouts, `ChangeId` provenance, and sequential Refinery integration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves lightweight modal editing, inline hunk diffs, and `@lsp` context injection work cleanly without Electron.
* Treats chat prompts as first-class editable buffers and connects cleanly to ACP agents and local models.

### How Sharbh Outperforms or Uses It

* **Zero-config pure-Rust editor (`srx-editor`):** Ships modal selection editing, hunk diffs, Tree-sitter AST context, and LSP injection built into both Ratatui TUI and GPU desktop `srx-ui` with zero Lua plugin assembly (`ADR-0001`, `ADR-0002`, `FF-EDT-001`).
* **Daemon-backed persistent sessions (`srxd`):** Keeps agent loops, PTYs, and ACP workers running across SSH disconnects and client switches (`ADR-0003`).
* **Sandboxed worktrees + `TrustRank`:** Isolates every agent edit inside CoW worktrees confined by `srx-sandbox` and `Cedar` policies, tagging repo instruction files as lower trust than user commands (`ADR-0004`, `ADR-0007`).
* **Hash-anchored diffs + Refinery:** Prevents fuzzy patch corruption and gates merges sequentially through `srx-verify` (`ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never push OS sandboxing, permissions, or plugin dependency wrangling onto end-user Lua configs.
* Never auto-trust repository markdown instruction files without provenance rank checks.
* Never run concurrent AI edits directly in the user's primary dirty working tree by default.

---

## Primary Sources

* [yetone/avante.nvim Repository](https://github.com/yetone/avante.nvim)
* [olimorris/codecompanion.nvim Repository](https://github.com/olimorris/codecompanion.nvim)
* [Neovim Official Site](https://neovim.io)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Helix Dossier](../helix/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
