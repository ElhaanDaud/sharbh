# Neovim AI (`avante.nvim`, `codecompanion.nvim`)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [avante-corp/avante.nvim](https://github.com/avante-corp/avante.nvim) (formerly `yetone/avante.nvim`) | [olimorris/codecompanion.nvim](https://github.com/olimorris/codecompanion.nvim)
* **Access & License:** Open-source, **Apache-2.0** (both `avante.nvim` and `codecompanion.nvim`)
* **Language / Stack:** Lua (Neovim APIs, `nui.nvim`, Tree-sitter, LSP diagnostics), optional Rust/Python helper binaries in `avante.nvim`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Neovim AI (`avante.nvim`, `codecompanion.nvim`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `avante-corp/avante.nvim` | SPDX `Apache-2.0` | release `v0.5.0` | stars `18,225` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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
* **Project instruction file (`avante.md`):** Injects repository-root Markdown instructions into `avante.nvim` prompts alongside `MCP` tools.
* **Live `@lsp` context variables:** Pulls active diagnostics and symbol buffers into editable `codecompanion.nvim` chat splits.
* **ACP CLI bridges:** Connects external agents such as `OpenCode` via `opencode.nvim` through `ACP` adapters.
* **Optional Rust build helper:** Compiles a native `Rust` helper crate inside `avante.nvim` for prompt templates and fast diff application.
* **Zero-config `srx-editor` target:** Sharbh integrates modal editing, `Tree-sitter`, `LSP`, `srx-sandbox`, `Cedar`, and `Refinery` with zero `Lua` plugin assembly.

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

* **`avante-corp/avante.nvim` (formerly `yetone/avante.nvim`, `Apache-2.0`):** Matured Cursor-style sidebar hunk diffs, `avante.md` repo-root instructions, MCP tool integration, and an optional Rust prompt/diff helper crate.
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

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `Apache-2.0` (`avante.nvim` + `codecompanion.nvim`), lightweight terminal runtime (no Electron), inline hunk diffs, modal-editable chat buffers, `@lsp`, `avante.md`, and `ACP` adapters. |
| **Weaknesses** | No built-in OS sandbox, Lua plugin dependency churn, untrusted `avante.md` indirect prompt-injection risk, no persistent daemon, and no worktree isolation. |
| **Opportunities** | Build zero-config modal AI editing, hunk diffs, `Tree-sitter`/`LSP` injection, and daemon-backed sessions natively in pure-Rust `srx-editor` (`FF-EDT-001`). |
| **Threats** | Concurrent agents editing the primary checkout collide with buffers; breaking Neovim API updates and native Rust/Make builds disrupt developer setups. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Neovim AI` plugins** | `Apache-2.0` (`$0` OSS Lua plugins) | Terminal modal engineers assembling custom `avante.nvim` / `codecompanion.nvim` stacks. | Manual plugin maintenance and zero OS sandbox. |
| **`Sharbh srx-editor`** | `MIT` (`$0` core software) | Zero-config modal editing, Ratatui TUI + GPU `srx-ui`, `srxd`, CoW worktrees, `Cedar` (`FF-EDT-001`). | Replaces bespoke Lua config assembly with typed `.srx/` defaults. |
| **Electron AI IDEs** | Proprietary / mixed tiers (`Undisclosed` in dossier) | Visual desktop panels and bundled chat UIs. | Heavy Chromium RAM cost vs. terminal Neovim. |

* **Operational TCO:** Plugins are free (`Apache-2.0`), while maintenance time goes to Lua/Mason/LSP/MCP upgrades. Full-stack RSS, `<16 ms` keystroke latency parity, and diff accuracy remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Modal Terminal Developer Persona:** Highlights visual ranges for inline `avante.nvim` hunk diffs or edits prompts as Vim buffers with `@lsp` diagnostics.
* **Local-Model Tinkerer:** Swaps freely among `Anthropic`, `OpenAI`, `Ollama`, and `ACP` CLI agents with zero Electron overhead.
* **Zero-Config Team Lead:** Migrates fragile per-developer Lua plugin stacks to uniform `MIT` `srx-editor` with built-in `srx-sandbox` and `Refinery`.
* **Switching costs:** Low for modal editing habits and `avante.md` rules; moderate when migrating custom Lua adapter scripts and Mason/Telescope workflows.

---

## STRIDE Threat Model

| Threat | Mechanism in `Neovim AI` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Third-party `ACP` adapter or `MCP` plugin impersonates a trusted backend. | Authenticate `srxd` sockets and tag external `ACP` workers explicitly. |
| **Tampering** | Fuzzy hunk application corrupts unintended lines or concurrent agents overwrite buffers. | Use hash-anchored diffs inside isolated CoW worktrees (`ADR-0005`, `ADR-0006`). |
| **Repudiation** | In-place buffer edits leave no `ChangeId` provenance or approval record. | Bind mutations to `ChangeId` attestations and `Refinery` logs (`ADR-0008`). |
| **Information Disclosure** | Unsandboxed shell/file tools read host secrets with full user privileges. | Enforce default-deny `srx-sandbox` and `Cedar` policies (`ADR-0004`, `ADR-0007`). |
| **Denial of Service** | Closing Neovim kills active agent loops and loses live PTY state. | Host sessions and PTYs inside detached persistent `srxd` (`ADR-0003`). |
| **Elevation of Privilege** | Untrusted repo `avante.md` injects instructions treated as high-trust system prompts. | Tag repo instruction files with lower `TrustRank` than user commands. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Indirect prompt injection via `avante.md`** | High | Medium | `TrustRank` policy alert | Treat repo markdown as lower trust than user commands (`ADR-0007`). |
| **Concurrent edit collision in primary tree** | High | Medium | Dirty-buffer conflict | Isolate every agent edit inside CoW worktrees (`ADR-0004`). |
| **Breakage on Neovim / Lua plugin upgrade** | Medium | High | Plugin load traceback | Ship zero-config pure-Rust `srx-editor` (`FF-EDT-001`). |
| **Lost agent session on terminal disconnect** | Medium | Medium | Dropped SSH / process exit | Persist loops inside `srxd` across client switches (`ADR-0003`). |
| **Unsandboxed MCP tool mutates host files** | High | Medium | Manual audit catch | Gate all tool calls behind `srx-sandbox` and `Cedar`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal Neovim engineers and local-model tinkerers who want Cursor-style hunk diffs and editable AI chat splits without Electron RAM bloat. |
| **Positioning & Messaging** | Covers 2 `Apache-2.0` repos (`avante-corp/avante.nvim` `v0.5.0`, `18,225` stars; `olimorris/codecompanion.nvim`) pitched as lightweight Lua AI plugins with `@lsp` and `ACP`. |
| **Distribution & Acquisition Channels** | Distributes through GitHub, Neovim plugin managers (`Lazy.nvim`), `avante.md` project conventions, and `ACP` bridges like `opencode.nvim`. |
| **Pricing, Packaging & Monetization** | Ships `$0` `Apache-2.0` OSS plugins with BYO `Anthropic`, `OpenAI`, `Ollama`, or `ACP` CLIs; commercial monetization stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses DIY Neovim setup: install plugins via `Lazy.nvim`, configure `avante.md` or `@lsp` adapters, and accept/reject inline hunk diffs in terminal splits. |
| **Ecosystem, Partnerships & Moats** | Integrates directly with `Neovim` `Tree-sitter`, `LSP`, `nui.nvim`, `MCP` servers, and `ACP` adapters (`opencode.nvim`) with optional Rust helpers in `avante.nvim`. |
| **Retention, Expansion & Risks** | Retains modal tinkerers; `Lazy.nvim`/API upgrade churn, untrusted `avante.md` prompt injection, missing OS sandboxes, and buffer collisions limit team standardization. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target engineering leads tired of maintaining fragile per-developer `Lua`/`Mason`/`MCP` plugin stacks and teams hit by concurrent buffer collisions.
* **Migration & proof-of-value motion:** Import `avante.md` rules with `TrustRank` tags into zero-config pure-Rust `srx-editor` and `srx-ui` (`Ratatui` TUI plus `gpui` desktop, `FF-EDT-001`). Run `srxd`, `srx-mcp`, `srx-llm`, `srx-sandbox`, and `srx-verify` (`ADR-0001`–`ADR-0008`).
* **Counter-messaging:** Lua AI plugins break on editor upgrades and drop active loops on SSH disconnect. Sharbh builds modal hunk diffs, persistent `srxd` sessions, and CoW worktrees into one `MIT` binary.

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

* [avante-corp/avante.nvim Repository](https://github.com/avante-corp/avante.nvim)
* [olimorris/codecompanion.nvim Repository](https://github.com/olimorris/codecompanion.nvim)
* [Neovim Official Site](https://neovim.io)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Helix Dossier](../helix/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
