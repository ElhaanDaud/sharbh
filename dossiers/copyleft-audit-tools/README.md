# Copyleft and License-Quarantined Audit Tools

* **Category:** Section 6. Security, Vulnerability, and Code-Review Agentic Harnesses
* **Access & License:** Quarantined copyleft (`AGPL-3.0`, `AGPL-3.0-only`, `CC-BY-SA-4.0`), custom source-available, `CC-BY-4.0` non-code, and archived `MIT` repositories
* **Language / Stack:** Rust, Python, TypeScript, JavaScript, and Vue across desktop wrappers, MCP servers, design canvases, and reference guides
* **Sharbh Verdict:** **Disqualified**
* **Source / Distribution:** [cyl-castillo/agent-console](https://github.com/cyl-castillo/agent-console) | [jangtrinh/design-os-studio](https://github.com/jangtrinh/design-os-studio) | [repowise-dev/repowise](https://github.com/repowise-dev/repowise) | [samvallad33/vestige](https://github.com/samvallad33/vestige)
* **Scope:** 14 repositories held under strict clean-room license quarantine
<!-- srx:research:start -->
* **Verified Snapshot:** quarantined umbrella `14` repositories (`AGPL-3.0 / CC-BY-SA-4.0 / PolyForm Shield` + archived `MIT`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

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

### Hidden Flags, Environment Variables, and Wrappers

* **`PolyForm Shield` exclusions:** Moved `design-os-studio` and `design-os-figma-plugin` here because source-available non-compete clauses conflict with Sharbh's `MIT` product posture.
* **Copyleft and share-alike terms:** Quarantines `AGPL-3.0`, `AGPL-3.0-only`, and `CC-BY-SA-4.0` entries to block viral license contamination of source or docs.
* **Non-code & archived entries:** Tracks `CC-BY-4.0` non-code guides and archived `MIT` repositories unsuitable for active runtime linkage.
* **Clean-room gap ledger:** Preserves verified gap tables strictly as behavioral specifications with zero copied code or prompts.

---

## Core Concepts and Technical Mechanisms

This group records fourteen repositories that Sharbh excludes from code reuse, runtime integration, and prompt reuse. Every entry fails the Sharbh allowlist because of copyleft terms, custom source-available terms, non-code licenses, or archived status.

```mermaid
flowchart LR
    Set["14 Quarantined Audit & Tool Repos"] --> Gate{"Allowlist Failure"}
    Gate --> Agpl["AGPL-3.0 / CC-BY-SA-4.0"]
    Gate --> Poly["PolyForm Shield / Source-Available"]
    Gate --> Arch["CC-BY-4.0 Non-Code / Archived"]
    Agpl --> Deny["Excluded (Zero Code / Prompt Reuse)"]
    Poly --> Deny
    Arch --> Deny
```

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

## Empirical Metrics and Benchmarks

* **Quarantine scope:** `14` audit, memory, console, and design-bridge repositories explicitly isolated from `MIT` builds.
* **Code/prompt reuse ratio:** `0%` permitted across all listed entries.
* **Allowlist enforcement:** `cargo-deny` enforces excluded license rejection automatically during CI checks (`Unmeasured` false-negative rate across external npm/PyPI repos).

---

## Security Posture, CVEs, and User Pain Points

* **Hidden non-compete clauses:** `PolyForm Shield` and custom source-available licenses silently restrict commercial or competing open-source ADEs.
* **Share-alike documentation trap:** Copying `CC-BY-SA-4.0` templates contaminates Sharbh docs and prompts with incompatible terms.
* **Archived `MIT` maintenance drift:** Even permissive archived tools leave dependency CVEs unpatched and protocols stale.
* **Inadvertent LLM copying:** Explicit quarantine dossiers remind human reviewers and agents never to mimic internal schemas or templates from listed repos.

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

Sharbh studies public observable UX and unique capabilities across all 14 quarantined repositories for clean-room `MIT` pure-Rust implementation inside `srx`. Zero source code, prompts, templates, assets, or verbatim schemas are copied.

* **Per-turn PTY snapshots and diff rewind ledger:** Captures per-turn terminal and filesystem snapshots with rollback and a hash-chained proof ledger (observed in `Agent Console`; target: `srx-pty`, `srx-store`).
* **GPU desktop design canvas with built-in MCP server:** Exposes live vector/layout state directly to coding agents over MCP (observed in `DESIGN:OS Studio`; target: `srx-design`, `srx-mcp`).
* **Live Figma CLI and WebSocket bridge:** Lets shell agents inspect and mutate open external Figma documents optionally (observed in `DESIGN:OS Bridge`; target: `srx-design` `Interop`).
* **Unified caller-graph, test, performance, and error index:** Joins static call graphs with test results, timings, and production errors (observed in `Repowise`; target: `srx-index`, `srx-telemetry`).
* **Cognitive memory retention decay with provenance:** Applies spaced-repetition decay (`FSRS-6` style) and provenance links to stored agent memories (observed in `Vestige`; target: `srx-dream`, `srx-index`).
* **Multiplayer web design canvas with MCP access:** Enables humans and agents to edit shared interface mockups together (observed in `Doop`, `SuperDesign`; target: `srx-design`, `srx-collab`).
* **Issue-to-worktree-to-review-to-merge daemon:** Claims labeled issues, builds inside isolated worktrees, runs cold review, and merges verified heads (observed in `Orbi`; target: `srx-kernel`, `Refinery`, `srx-bots`).
* **Tree-sitter symbol, import-graph, and co-change map:** Ranks likely impacted files from AST symbols, imports, and Git co-change history before edits (observed in `Empryo`; target: `srx-index`).
* **Policy-centered MCP context budget and symbol-delta tools:** Caps prompt tokens and serves compact AST symbol diffs instead of full files (observed in `SDL-MCP`; target: `srx-mcp`, `srx-llm`).
* **Deterministic UI anti-slop quality critique:** Flags generic gradients, glows, weak contrast, and uneven spacing with pass-by-pass fixes (observed in `Unslop`; target: `srx-design`, `srx-verify`).

### Clean-Room Feature-to-Spec Gap Analysis

| Capability | Observed In (Public UX Only) | Sharbh Status | Owner Crate and Spec | Clean-Room Implementation Plan |
| :--- | :--- | :--- | :--- | :--- |
| Per-turn PTY snapshots, diff rewind, hash-chained ledger | `Agent Console` | **Partial** | `srx-pty`, `srx-store` ([specs/pty.md](../../specs/pty.md)) | Link `HolisticCheckpoint` turns to PTY markers and hash-chained `srx-audit.db` rows. |
| GPU desktop design canvas with built-in MCP server | `DESIGN:OS Studio` | **Partial** | `srx-design`, `srx-mcp` ([specs/surfaces.md](../../specs/surfaces.md)) | Expose `v0.2.0` `srx-design` canvas scenes through typed read/write `srx-mcp` tools. |
| Live Figma CLI and WebSocket bridge | `DESIGN:OS Bridge` | **Gap** | `srx-design` `Interop` ([specs/surfaces.md](../../specs/surfaces.md)) | Add optional opt-in external bridge adapter keeping Figma strictly outside core runtime. |
| Caller-graph, test, perf, and error code index | `Repowise` | **Gap** | `srx-index`, `srx-telemetry` ([adr/0003-search.md](../../adr/0003-search.md)) | Join `SCIP` callers with `srx-verify` test timings and OTLP error spans in `srx-index.db`. |
| Cognitive memory retention decay with provenance | `Vestige` | **Gap** | `srx-dream`, `srx-index` ([specs/agent.md](../../specs/agent.md)) | Rank episodic memory recall using recency decay plus `TrustRank` provenance edges. |
| Multiplayer web design canvas with MCP access | `Doop`, `SuperDesign` | **Gap** | `srx-design`, `srx-collab` ([specs/surfaces.md](../../specs/surfaces.md)) | Sync `srx-design` artboards over `loro` CRDT with scoped MCP edit leases. |
| `ai-ready` issue-to-worktree-to-review-to-merge daemon | `Orbi` | **Covered** | `srx-kernel`, `Refinery`, `srx-bots` ([specs/kernel.md](../../specs/kernel.md)) | Claim labeled issues into isolated worktrees and merge only after Refinery checks pass. |
| Tree-sitter symbol, import, and co-change pre-edit map | `Empryo` | **Partial** | `srx-index` ([adr/0003-search.md](../../adr/0003-search.md)) | Combine Git co-change frequency with `SCIP` and `tree-sitter` graphs in RRF scoring. |
| Policy-centered MCP context budget and symbol-delta tools | `SDL-MCP` | **Partial** | `srx-mcp`, `srx-llm` ([features/tokens.md](../../features/tokens.md)) | Return compact AST symbol spans and enforce hard per-tool token caps inside `srx-mcp`. |
| Deterministic UI anti-slop quality critique | `Unslop` | **Gap** | `srx-design`, `srx-verify` ([specs/surfaces.md](../../specs/surfaces.md)) | Add rule-based spacing, contrast, and token-consistency lints with zero borrowed prompts. |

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

## Primary Sources

* [cyl-castillo/agent-console](https://github.com/cyl-castillo/agent-console)
* [gi-dellav/zerostack](https://github.com/gi-dellav/zerostack)
* [jangtrinh/design-os-studio](https://github.com/jangtrinh/design-os-studio)
* [repowise-dev/repowise](https://github.com/repowise-dev/repowise)
* [samvallad33/vestige](https://github.com/samvallad33/vestige)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6 and Section 17)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Closed PR Review Bots Dossier](../closed-pr-review-bots/README.md)
* [Design Directory Index](../README.md)
