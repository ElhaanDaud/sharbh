# Cursor

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [cursor.com](https://cursor.com) (Anysphere; acquired Graphite Dec 2025 and Continue Dev June 2026)
* **Access & License:** **Proprietary / Closed-Source** (commercial subscription tiers; cloud indexing, inference, and background agents)
* **Language / Stack:** TypeScript, **Electron** (Chromium + Node.js) fork of `Code - OSS`; proprietary cloud inference, Merkle SHA-256 index, and cloud sandboxes
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active (acquired Graphite Dec 2025)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `agent` / `cursor-agent` CLI with Ink TUI, headless CI mode, and service accounts. |
| **TUI** | Partial | Ink-based interactive terminal mode inside `cursor-agent`. |
| **Desktop GUI** | Native (Electron) | macOS, Linux, and Windows `Code - OSS` fork with Chromium + Node.js footprint. |
| **IDE** | Full | Primary full IDE surface with VS Code extension compatibility, Tab prediction, and Composer/Agent. |
| **Web** | Companion | Cloud / Background Agents run remote sandboxes and open PRs independently of desktop. |
| **Mobile** | None | No full native mobile IDE. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config override:** `CURSOR_CONFIG_DIR` isolates `cursor-agent` profiles; loads `.cursor/agents/` and reads `.claude/agents` and `.codex/agents` for subagent compatibility.
* **Lifecycle hooks:** Exposes `stop`, `beforeSubmitPrompt`, `PreToolUse`, and `PostToolUse` hooks.
* **Cursor Blame:** Tracks line-level edit attribution across human edits, Tab completions, and model/agent turns.
* **Debug Mode & Visual Editor:** Inserts automated runtime log instrumentation to test competing root-cause hypotheses; Browser Visual Editor writes live flexbox/typography/color edits back to source files.

---

## Core Concepts and Technical Mechanisms

* **Three-tier latency architecture:** Splits AI assistance into **Tab next-edit prediction** (`<300 ms`), **inline edits** (`2–5 s`), and asynchronous **Agent / Composer** loops executing multi-file patches and shell commands.
* **Merkle-tree SHA-256 incremental indexing:** Builds a recursive SHA-256 Merkle tree over files and folders. Sync compares root hashes first, skipping identical subtrees to cut upload/embedding work dramatically. New teammates reuse existing peer indexes (~92% structural overlap across enterprise clones), slashing first-query time from hours to seconds.
* **`Priompt`-style priority context packing:** Allocates fixed token budgets declaratively so high-priority slices (cursor selection, active diagnostics, recent edits) survive truncation ahead of older history.
* **Speculative intent prediction + RL filter:** Pre-computes next likely edits in the background and gates Tab ghost-text display with an acceptance filter to cut noisy suggestions.
* **Built-in subagents (`Explore`, `Bash`, `Browser`):** Delegates search, shell verification, and live DOM inspection to scoped sub-loops.
* **Graphite acquisition (Dec 2025):** Added stacked pull requests, merge queues, and AI PR review (*Diamond*) to address review bottlenecks created by faster AI code generation.

```mermaid
flowchart LR
    Editor["Cursor Electron IDE (Code - OSS)"] --> Tab["Tier 1: Tab Prediction (sub-300 ms)"]
    Editor --> Inline["Tier 2: Inline Edits (2-5 s)"]
    Editor --> Agent["Tier 3: Agent / Composer + Subagents"]
    Editor --> Merkle["SHA-256 Merkle Tree Client"]
    Merkle --> Cloud["Proprietary Cloud Index + Team Reuse"]
    Agent --> Mcp["MCP + Dotfiles (~/.cursor/mcp.json)"]
    Agent --> Bg["Background Cloud Sandboxes / Graphite PRs"]
```

---

## Release Notes and Feature Evolution

* **Cursor `3.5` and 2026 Platform Releases:** Shipped isolated **Cloud Agents** running inside cloud VMs with full terminal and browser access while the user's laptop sleeps, **Cursor Origin** native workspace/repository handling, and the **App Marketplace** (Vercel, Cloudflare, Netlify, Socket, Semgrep, Linear).
* **Mobile & Voice (2026):** Released **Cursor Mobile (iOS Beta)** for spinning up, monitoring, and steering Cloud Agents, plus conversational **Voice Chat with Agents** across the Agents Window, IDE, web, and mobile.
* **Agentic Depth (2026):** Added async coordination-tree **Subagents**, **Bugbot** PR review (`~3x` faster, `~90 s` review latency, local `/review`, one-click `Fix in Cursor`), interactive side-panel **Canvases** (tables, diagrams, charts, diffs), and **Design Mode** with multi-select DOM picking, drawing, and voice overlays.
* **Enterprise Distribution (2026):** Added **Team Marketplaces**, **Team MCPs** pushed from admin dashboards, **Cursor Plugins** (`/add-plugin` bundling skills, subagents, MCP, hooks, and rules), and **Service Accounts** for shared team follow-ups.

---

## Application Settings, Keybindings, and Configuration Schema

* **Dual MCP config scopes:** `.cursor/mcp.json` (repository-scoped) and `~/.cursor/mcp.json` (user global). Cursor docs recommend capping active MCP tools near `~40` tools to preserve context token budgets.
* **Profile and subagent paths:** `CURSOR_CONFIG_DIR` overrides config location; loads `.cursor/agents/` and reads `.claude/agents` and `.codex/agents` for subagent compatibility.
* **Remote Control (`Desktop Settings -> Remote Control`):** `Keep this computer awake` prevents host sleep while handling remote mobile/web commands (requires plugged-in power and open lid). Org admins gate remote control under `Org Settings -> Security and identity`.
* **Sandbox network controls:** Enterprise admins define explicit domain allowlists and denylists reachable from agent sandboxes.
* **Team Follow-ups & Service Accounts:** Cloud Agent settings isolate shared collaborative runs under service accounts without exposing personal local secrets or dotfiles.
* **Slash commands & hooks:** `/review`, `/add-plugin`, plus lifecycle hooks `stop`, `beforeSubmitPrompt`, `PreToolUse`, and `PostToolUse`.

---

## Developer Workflow Analysis

1. **Sub-second micro-edit loop:** Developer writes code using sub-`300 ms` Tab prediction and `2–5 s` inline edits packed via `Priompt` token budgets.
2. **Design-to-code loop:** Developer multi-selects DOM elements inside Design Mode, draws or dictates UI notes via Voice Chat, and applies targeted stylesheet patches.
3. **Async refactor loop:** Developer dispatches Composer/Agent which spawns async subagents (`Explore`, `Bash`, `Browser`) and renders progress inside interactive Canvases.
4. **Local and PR review loop:** Developer runs local `/review` via Bugbot (`~90 s`), clicks `Fix in Cursor` for flagged defects, and ships stacked PRs via Graphite integration.
5. **AFK continuation:** Developer shifts long tasks to Cloud Agent VMs, keeps the laptop awake via Remote Control settings or closes it, and steers runs from the iOS Beta app.

---

## Empirical Metrics and Benchmarks

* **Tab latency target:** Sub-`300 ms` next-edit prediction tier; inline edits target `2–5 s`.
* **Merkle peer-index overlap:** Cursor engineering documents `~92%` structural overlap across cloned enterprise repositories, cutting initial team indexing from hours to seconds.
* **Idle RSS and startup:** Exact idle RSS is `Unmeasured` inside Sharbh's harness (Electron + Chromium + Node extension host typically consumes several hundred MiB to >1 GiB vs. `<50 MB` `srxd`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Historically relied on interactive approval prompts inside user-privileged IDE hosts before adding stricter dotfile protection and sandbox modes. Cloud indexing uploads encrypted/chunked repository metadata to Anysphere servers.
* **Disclosed CVEs (2025–2026):**
  * **`CVE-2025-54135` (CurXecute, CVSS 8.6):** Indirect prompt injection (via Slack/web content ingested through MCP) tricked the agent into silently rewriting `~/.cursor/mcp.json` or workspace dotfiles without confirmation, achieving RCE.
  * **`CVE-2026-50548` and `CVE-2026-50549` (DuneSlide, CVSS 9.8):** Critical zero-click sandbox-escape RCE flaws exploiting working-directory path manipulation and symlinks to break out of IDE sandbox boundaries and run arbitrary OS commands.
* **Cloud privacy friction (pain point):** Enterprises with strict air-gap rules cannot adopt cloud Merkle indexing or Background Agents easily.
* **Ecosystem consolidation (pain point):** Acquiring Continue Dev (archived June 2026) and Graphite reduced independent OSS choices.
* **Electron rebase debt (pain point):** Forking `Code - OSS` carries Chromium/Node RAM overhead and continuous upstream rebase drag.

---

## Architectural Trade-offs and Limitations

* **Closed-source Electron monolith:** No auditable core crates, high idle RAM, and slow cold start relative to native Rust GPU editors.
* **Mandatory cloud coupling:** Core prediction, team Merkle indexing, and Background Agents depend on proprietary Anysphere servers rather than local-first `AirgapLocal` execution.
* **Unverifiable safety boundary:** Prompt injection into dotfile config (`CurXecute`) and symlink escapes (`DuneSlide`) showed why prompt-level checks fail without hard OS + `Cedar` boundaries.
* **No local blind oracle:** Self-checks run inside the writable agent workspace without isolated `srx-oracle` custody.

---

## How Sharbh Surpasses or Uses This

### What Makes Cursor Effective Today

* Latency-tiered assistance (sub-300 ms Tab, fast inline edits, async multi-file agent) aligns naturally with developer attention.
* Merkle-tree SHA-256 hashing with incremental subtree sync eliminates wasteful full-repo re-indexing.
* Graphite stacked diffs recognize that review queues — not raw typing — become the primary bottleneck.

### How Sharbh Outperforms or Uses It

* **Pure-Rust tiered-latency ADE (`srx-editor` + `srx-llm`):** Delivers sub-300 ms local FIM/next-edit routing (`Apache-2.0` Mellum or local weights), AST-aware inline edits (`ast-grep-core`), and async CoW worktree agents with zero Electron/Chromium tax (`<50 MB` idle `srxd`) (`ADR-0001`, `ADR-0002`, `FF-014`).
* **Local-only SHA-256 Merkle indexer (`srx-index`):** Builds Merkle subtree hashes locally into SQLite (`srx-index.db` FTS5 + vec + `SCIP` + PageRank repo-map) — zero third-party cloud uploads under default `AirgapLocal`.
* **Immutable dotfile & symlink defense (`srx-sandbox` + `srx-policy`):** Blocks `CurXecute`-class MCP config writes and `DuneSlide`-class symlink sandbox escapes at the OS kernel + `Cedar` boundary with mandatory signed receipts (`ADR-0003`, `ADR-0006`).
* **Native stacked diffs (`srx-vcs` + `Refinery`):** Brings `ChangeId` stacked review queues locally without SaaS lock-in. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary Electron/`Code - OSS` forks with multi-hundred-MB idle RAM.
* Uploading source chunks or embeddings to vendor cloud indexes by default.
* Writable dotfile configs (`mcp.json`) accessible to indirect prompt injections.

---

## Primary Sources

* [Cursor Official Site](https://cursor.com)
* [Cursor Blog — Secure Codebase Indexing (Merkle Trees)](https://cursor.com/blog/secure-codebase-indexing)
* [Cursor Blog — Graphite Acquisition](https://cursor.com/blog)
* [SecurityWeek — CurXecute (CVE-2025-54135) & DuneSlide (CVE-2026-50548/50549)](https://www.securityweek.com)

---

## Cross-References

* [Windsurf / Devin Desktop Dossier](../windsurf/README.md)
* [Zed Dossier](../zed/README.md)
* [Graphite Dossier](../graphite/README.md)
* [Continue Dossier](../continue/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
