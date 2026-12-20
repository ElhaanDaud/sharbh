# `anomalyco/browse`

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [anomalyco/browse](https://github.com/anomalyco/browse)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust native CLI / local relay / `MCP` server binary + Chromium-family browser extension (Playwright-style `page` API)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`anomalyco/browse`** (`anomalyco/browse`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/browse` | SPDX `MIT` | release `v0.5.1` | stars `1,544` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`anomalyco/browse` (`v0.5.1`) is an MIT-licensed browser automation bridge connecting AI coding agents to a user's everyday Chromium-family browser. Rewritten as a lightweight native Rust binary, it replaces sterile headless browser logins with extension-mediated tab groups and human handoffs.

* **Rust native relay binary:** Consolidates the CLI, local relay daemon, and `MCP` server into one small Rust executable, cutting idle RAM compared to Node/Playwright runners.
* **Real authenticated browser profile:** Connects to Chrome, Brave, Edge, Arc, Vivaldi, or Opera via an extension so agents inherit active cookies, SSO sessions, and extensions without re-logging in.
* **Collapsed background tab groups:** Runs agent navigation inside background tabs grouped and collapsed automatically so work never steals focus from active windows.
* **Human handoff pause/resume:** Stops on logins, `2FA`, passkeys, or payment gates and hands the tab to the user; clicking Continue resumes agent execution cleanly.
* **Explicit tab lending:** Lets users manually lend one open tab from the extension toolbar icon and reclaim it at any time.
* **Tab-ID handle model:** Replaces global mutable sessions with explicit per-tab IDs returned by navigation calls, improving concurrency across parallel tool invocations.
* **Dual client tool surface:** Exposes discrete tools (`navigate`, `snapshot`, `click`, `fill`, `screenshot`, `network`, `recording`) to OpenCode and a Playwright-style JavaScript `execute` tool to other `MCP` hosts (`Claude Code`, `Cursor`, `Codex`, `Zed`).
* **Redacted network and console capture:** Records HTTP traffic and browser console errors while stripping sensitive credential headers automatically.
* **Video recordings and snapshots:** Exports tab recordings and structural accessibility snapshots for reproducible bug reports and visual verification.
* **Emulation and `WebMCP`:** Supports viewport, color-scheme, user-agent, and geolocation emulation, plus calling tools exposed by pages via `WebMCP`.
* **Multi-agent installer (`browse install`):** Detects installed coding agents and patches their `MCP` configs while preserving formatting and comments.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Rust `browse` binary driving relay lifecycle, `browse install`, and direct CLI actions. |
| TUI | Partial | Interactive searchable picker inside `browse install`; no persistent dashboard TUI. |
| Desktop GUI | Partial | Operates inside the user's existing Chromium browser via toolbar popup and tab groups. |
| IDE | Partial | Integrates with `OpenCode`, `Claude Code`, `Cursor`, `VS Code`, `Codex`, and `Zed` over `MCP`. |
| Web | Full | Chromium-family extension (`Chrome`, `Brave`, `Edge`, `Arc`, `Vivaldi`, `Opera`). |
| Mobile | None | No mobile browser extension support. |
| Tablet | None | No tablet support. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Package manager shims:** Published across `npm`, `bun`, `pnpm`, and `yarn`, each dispatching to the same compiled native Rust binary.
* **OpenCode vs generic `MCP` modes:** Switches automatically between flat discrete tools (OpenCode code mode) and batched JavaScript `execute` wrappers (`page`, `snapshot()`, `handoff()`) for standard `MCP` clients.
* **Extension trust boundary:** Only tabs opened inside the managed group or explicitly lent via the toolbar button become addressable by the relay.
* **Successor lineage:** Replaces earlier `browser-control` prototypes with a single Rust relay binary.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent (MCP / CLI)"] --> Relay["browse Rust Binary (CLI + Relay + MCP)"]
  Relay --> Ext["Chromium Extension (Tab Groups / Lending)"]
  Ext --> Tabs["Background Agent Tabs (Real Profile)"]
  Tabs --> Handoff["Human Handoff (Login / 2FA / Passkey)"]
  Handoff --> Relay
  Tabs --> Cap["Snapshots / Redacted HAR / Video"]
  Cap --> Agent
```

* Keeping the local relay in Rust trims idle memory while preserving explicit user control over tab lending and sensitive auth walls.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,544` GitHub stars, release `v0.5.1`, pushed `2026-12-20`, license `MIT`.
* **Idle footprint:** Upstream notes the rewritten Rust relay idles at a few megabytes, markedly lighter than spawning a dedicated Node.js Playwright controller plus headless Chromium instance.
* **Benchmark note:** Sharbh has not run a local RSS or latency comparison against `Playwright MCP` inside this workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **High ambient-auth blast radius:** Acting inside a developer's real browser profile puts live SaaS cookies, cloud consoles, and SSO sessions near indirect prompt injections from untrusted web pages.
* **Extension coupling:** Requires installing and maintaining a Chromium extension, making `browse` unsuitable for headless CI environments (where ephemeral `Playwright MCP` wins).
* **Tab memory contention:** Keeping heavy web apps, video recording, and HAR capture open competes with builds and local models for unified RAM.
* **JavaScript `execute` surface:** Exposing JS script evaluation to external `MCP` clients expands tool capability compared to narrow declarative action schemas.
* **Non-Chromium gap:** Firefox and Safari users cannot attach the Chromium-only extension.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves authenticated dashboard QA and real-session debugging cleanly with collapsed tab groups, tab lending, and human handoffs on `2FA`, passkeys, and payments.
* Lightweight `MIT` Rust relay binary cuts background overhead compared to Node-based browser wrappers.
* Redacts credential headers automatically in network capture logs.

### How Sharbh Outperforms or Uses It
* **Opt-in external `Interop` runner only:** Ephemeral `Playwright MCP` profiles remain Sharbh's default for automated E2E verification and CI. `anomalyco/browse` activates only when the user explicitly opts into real-browser tab lending.
* **`Cedar` + `TrustRank` taint boundary:** Tags all DOM snapshots, console logs, and HAR captures from lent tabs as low-`TrustRank` tainted inputs so scraped page text cannot trigger mutating shell commands or secret reads without human approval.
* **Isolated socket and lease tracking:** Never exposes raw host API keys or `srxd` control sockets to the browser relay, and logs active runner memory under the Resource Lease Broker.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never defaults autonomous coding agents to a user's primary authenticated browser profile.
* Never bundles Chromium or browser extensions inside Sharbh's core `MIT` distribution.
* Never skips human confirmation on login, `2FA`, passkey, or payment screens.

---

## Primary Sources

* [anomalyco/browse GitHub repository](https://github.com/anomalyco/browse)
* [OpenCode browser documentation](https://opencode.ai/)
* [anomalyco/browse releases (v0.5.1)](https://github.com/anomalyco/browse/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
