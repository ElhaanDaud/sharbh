# Copyleft and License-Quarantined Audit Tools

* **Category:** Section 6. Security, Vulnerability, and Code-Review Agentic Harnesses
* **Access & License:** Quarantined copyleft (`AGPL-3.0`, `AGPL-3.0-only`, `CC-BY-SA-4.0`), custom source-available, `CC-BY-4.0` non-code, and archived `MIT` repositories
* **Language / Stack:** Rust, Python, TypeScript, JavaScript, and Vue across desktop wrappers, MCP servers, design canvases, and reference guides
* **Sharbh Verdict:** **Disqualified**
* **Scope:** 11 repositories held under strict clean-room license quarantine

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Several tools expose local index, MCP stdio, or workflow commands. |
| **TUI** | Partial | Empryo and Orbi include terminal views. Most entries omit a headless TUI. |
| **Desktop GUI** | Partial | Agent Console ships a Tauri desktop app. Vestige adds a 3D dashboard. |
| **IDE** | None | None of these tools replaces a full code editor with native LSP. |
| **Web** | Partial | Doop and SuperDesign target browser canvases. Vuesion ships a Nuxt 3 web template. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

---

## Core Concepts and Technical Mechanisms

This group records eleven repositories that Sharbh excludes from code reuse, runtime integration, and prompt reuse. Every entry fails the Sharbh allowlist because of copyleft terms, custom source-available terms, non-code licenses, or archived status.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent Console** | `cyl-castillo/agent-console` | `AGPL-3.0` (changed from `MIT` at `<= v0.75.0`) | Tauri, Rust, Web | Wraps agent CLIs in PTYs with per-turn snapshots, diff rewind, and a hash-chained proof ledger. | `awesome-agent-orchestrators.md` |
| **zerostack** | `gi-dellav/zerostack` | `GPL-3.0` | Rust | Targets low memory cost in Rust; moved from `rust-cli-agents` for strict verdict homogeneity. | `topic-agentic-coding.json`, `topic-coding-agent.json` |
| **DESIGN:OS Studio** | `jangtrinh/design-os-studio` | `PolyForm Shield` (source-available) | Rust, MCP | Ships a GPU desktop canvas with built-in MCP server; moved from `ai-design-tools`. | `awesome-ai-design.md` |
| **DESIGN:OS Bridge** | `jangtrinh/design-os-figma-plugin` | `PolyForm Shield` (source-available) | CLI, WebSocket, Plugin | Lets shell agents read and edit open Figma files; moved from `design-bridges`. | `awesome-ai-design.md` |
| **Repowise** | `repowise-dev/repowise` | `AGPL-3.0` | Python | Builds a code index with caller graphs, tests, history, performance data, and production errors. | `topic-agentic-coding.json` (8,649 stars) |
| **Vestige** | `samvallad33/vestige` | `AGPL-3.0-only` | Rust, SQLite | Runs a local cognitive memory MCP server with FSRS-6 retention, hybrid search, and provenance tools. | `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Doop** | `doop-design/doop` | `AGPL-3.0` | TypeScript | Provides a multiplayer web design canvas with built-in MCP access for humans and agents. | `topic-ai-design.json` (2,857 stars) |
| **SuperDesign** | `superdesigndev/superdesign` | `AGPL-3.0` + Commercial | TypeScript | Runs an AI product design agent for interface mockups and layout workflows. | `topic-ai-design.json` (7,726 stars) |
| **Orbi** | `orbi-build/orbi` | `AGPL-3.0` | Python | Claims GitHub issues labeled `ai-ready`, uses isolated worktrees, runs review sessions, and merges reviewed heads. | `awesome-agent-orchestrators.md`, `awesome-ai-coding-agents.md`, `awesome-cli-coding-agents.md`, `topic-ai-coding-agent.json` (272 stars) |
| **Empryo** | `proxysoul/empryo` | Custom SoulForge source-available | TypeScript | Maps repositories with Tree-sitter symbols, import graphs, and co-change history before LSP and AST edits. | `awesome-cli-coding-agents.md`, `topic-ai-coding-agent.json`, `topic-coding-agent.json` (1,691 stars) |
| **SDL-MCP** | `glitterkill/sdl-mcp` | Custom source-available | TypeScript | Applies a policy-centered context budget layer with symbol graphs and compact delta tools over MCP. | `topic-agentic-coding.json` (508 stars) |
| **Unslop** | `heydamir/unslop` | `CC-BY-4.0` (disallowed for code and prompts) | JavaScript | Audits generated UI layouts for generic gradients, glows, and uneven gaps, then suggests pass-by-pass fixes. | `awesome-ai-design.md`, `topic-ai-design.json` (32,038 stars) |
| **Claude Code Ultimate Guide** | `florianbruniaux/claude-code-ultimate-guide` | `CC-BY-SA-4.0` | Python, Markdown | Collects workflows, hooks, skills, MCP setups, quizzes, and templates across 430,000+ lines. | `topic-agentic-coding.json` (7,740 stars) |
| **Vuesion** | `vuesion/vuesion` | `MIT` (archived) | Vue, Nuxt 3 | Ships an unmaintained Nuxt 3 starter kit with design system, Storybook, Figma kit, auth, and tests. | `topic-ai-design.json` (2,869 stars) |

---

## Architectural Trade-offs and Limitations

* **Copyleft viral risk:** Six tools use `AGPL-3.0` or `AGPL-3.0-only`. Network services that reuse such code trigger source disclosure obligations incompatible with Sharbh `MIT` core terms.
* **Custom source-available restrictions:** Empryo and SDL-MCP ship custom licenses outside the Sharbh Cargo allowlist. Teams cannot redistribute or embed their code inside an `MIT` workspace.
* **Content license mismatch:** Unslop uses `CC-BY-4.0`, which Sharbh restricts to external specs and model weights. Claude Code Ultimate Guide uses `CC-BY-SA-4.0` share-alike terms.
* **Abandoned upstream maintenance:** Vuesion 5 stopped maintenance and moved active work to a commercial Nuxt 4 edition.
* **License drift hazard:** Agent Console changed from `MIT` (at `v0.75.0` or earlier) to `AGPL-3.0`. Automated dependency updates can cross license boundaries without strict policy gates.

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Notable Today

* **Public concept value:** Hash-chained session ledgers, FSRS-6 memory decay, symbol-delta budgets, and issue-to-worktree review loops illustrate strong product patterns.
* **Cross-surface coverage:** These projects span code graphs, memory MCP servers, multiplayer design canvases, and UI quality audits.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Clean-room `MIT` Rust implementations:** Sharbh rebuilds equivalent capabilities from public specs and observable behavior inside `srx-index`, `srx-memory`, `srx-ledger`, and `srx-verify`.
* **Automated license quarantine:** `srx-supply` blocks `AGPL`, share-alike, custom source-available, and unmaintained crates before Cargo resolution or MCP installation.
* **Zero-drift proof packets:** `srx-ledger` binds prompts, approvals, and tool outputs into signed local records without WebView wrapper overhead.
* **Local UI critique:** `srx-design` applies deterministic layout, contrast, and token checks without prompt packs under incompatible licenses.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero copied source code, prompt text, templates, or schemas from any quarantined repository.
* Zero runtime dependency on `AGPL-3.0`, `CC-BY-SA-4.0`, or custom source-available binaries.
* Zero unpinned upstream dependencies that can shift licenses across minor tags.
* Zero archived starter templates inside core Sharbh workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6 and Section 17)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Closed PR Review Bots Dossier](../closed-pr-review-bots/README.md)
* [Design Directory Index](../INDEX.md)
