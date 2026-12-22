# `anomalyco/browse`

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [anomalyco/browse](https://github.com/anomalyco/browse)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust native CLI / local relay / `MCP` server binary + Chromium-family browser extension (Playwright-style `page` API)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`anomalyco/browse`** (`anomalyco/browse`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/browse` | SPDX `MIT` | release `v0.5.1` | stars `1,558` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **v0.5.1 (`2026-12-20` snapshot):** Rewrites earlier `browser-control` prototypes into a single `MIT` Rust CLI, relay, and `MCP` binary (`1,544` stars).
* **Collapsed background tab groups:** Runs agent navigation inside grouped, collapsed Chromium tabs so background work never steals window focus.
* **Human handoff pause/resume:** Stops at logins, `2FA`, passkeys, and payment prompts so users complete auth before resuming execution.
* **Tab-ID handle model:** Replaces global mutable sessions with explicit per-tab IDs returned by navigation calls for parallel tool safety.
* **Redaction and `WebMCP`:** Strips credential headers from network captures and supports viewport emulation, recordings, and page-exposed `WebMCP` tools.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `browse install` | Setup CLI | Detects installed coding agents and patches their `MCP` configs cleanly. | Opt-in only; Sharbh manages external `MCP` bindings explicitly. |
| `execute` JS tool | Generic `MCP` | Exposes Playwright-style `page`, `snapshot()`, and `handoff()` scripts. | Scoped to explicit tab IDs and tagged as low-`TrustRank` output. |
| Discrete OpenCode tools | Code mode | Exposes `navigate`, `snapshot`, `click`, `fill`, `screenshot`, `network`, `recording`. | Mapped behind `srx-mcp` with `Cedar` permission checks. |
| Toolbar tab lending | Extension UI | Lets users lend one open tab manually and reclaim it at any time. | Primary control boundary preventing unrequested tab access. |
| Network/console capture | Redaction | Records HTTP traffic and console logs while stripping credential headers. | Still tagged as untrusted tainted data before entering agent prompts. |
| `WebMCP` calls | Page tools | Invokes tool definitions exposed by visited web pages. | Blocked from triggering mutating shell or secret actions autonomously. |
| `npm` / `bun` / `pnpm` / `yarn` shims | Packaging | Dispatches package-manager shims to the same native Rust binary. | External install only; zero Chromium extensions bundled in Sharbh. |

## Developer Workflow Analysis

1. **Prefer ephemeral CI default:** Automated E2E verification stays on ephemeral `Playwright MCP` profiles instead of touching personal browser cookies.
2. **Opt in to tab lending:** When debugging authenticated SaaS dashboards, the user explicitly lends one Chromium tab via the toolbar icon.
3. **Pause on sensitive auth:** Login, `2FA`, passkey, and payment gates halt automation until the human finishes and resumes execution.
4. **Quarantine scraped outputs:** Sharbh tags snapshots, console logs, and HAR captures as low-`TrustRank` data so page text cannot trigger privileged commands.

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

## SWOT Analysis

* **Strengths:** Lightweight `MIT` Rust relay binary (`1,544` stars), collapsed tab groups, explicit tab lending, human handoffs, and redacted HAR capture.
* **Weaknesses:** Exposes real browser cookies to indirect prompt injection, requires a Chromium extension, omits Firefox/Safari, and skips headless CI.
* **Opportunities:** Gives human-supervised authenticated QA a low-RAM Rust alternative to Node-based browser wrappers when paired with `TrustRank` tainting.
* **Threats:** Compromised web pages can inject instructions via DOM snapshots, console logs, or `WebMCP` schemas into connected coding agents.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Malicious webpage mimics login or `WebMCP` tool metadata. | Tricks agent into leaking tokens or calling rogue actions. | Tag all browser output low-`TrustRank`; require human auth handoff. |
| Tampering | Indirect prompt injection hidden inside DOM text or console logs. | Steers agent to edit files or run destructive shell commands. | Block tainted inputs from triggering mutating tools without approval. |
| Repudiation | Background tab actions mutate live SaaS state without audit trail. | Operator cannot trace which tool call modified an account. | Log per-tab IDs, URLs, and tool calls inside Sharbh receipts. |
| Information Disclosure | Ambient SSO cookies, cloud consoles, or unredacted HAR payloads. | Exfiltrates live account sessions through connected agents. | Keep real profiles opt-in only; isolate `srxd` sockets from the relay. |
| Denial of Service | Heavy web apps, HAR logs, and video captures consume unified RAM. | Starves concurrent builds and local model inference. | Track runner memory inside the Resource Lease Broker. |
| Elevation of Privilege | JavaScript `execute` tool escapes intended declarative action scope. | Performs arbitrary DOM mutations or unauthorized requests. | Restrict tab access to managed groups or explicitly lent tabs. |

## Competitive Positioning and TCO

| Tool | License | Core Runtime | Session Profile | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **`anomalyco/browse` (`v0.5.1`)** | `MIT` | Native Rust relay + Chromium ext | Real user browser profile | Zero license cost; few MB idle relay RAM; Chromium only. |
| **Playwright MCP** | `Apache-2.0` | Node.js + headless Chromium | Clean ephemeral profile | Zero license cost; higher Node/browser RAM; best for CI. |
| **Browser-use / Selenium** | `MIT` / `Apache-2.0` | Python / JVM drivers | Configurable profiles | Zero license cost; heavy runtime footprint; slower startup. |
| **Commercial cloud browsers** | Proprietary | Hosted remote Chromium | Managed proxy sessions | Per-minute pricing; fails air-gap/offline local debugging. |
| **Sharbh `Interop` boundary** | `MIT` | Ephemeral default + opt-in `browse` | `TrustRank` tainted tabs | Minimal overhead; zero bundled Chromium or extensions. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend engineer:** Debugs authenticated dashboards without re-logging in; switching to headless scripts adds SSO setup friction.
* **QA operator:** Captures reproducible video and HAR proofs across tabs; tab-ID handles reduce parallel-test flakiness.
* **Security team:** Blocks ambient cookie exposure during unattended runs; `TrustRank` tagging lowers risk without banning opt-in use.
* **ADE platform team:** Refuses bundled Chromium inside desktop archives; external `Interop` avoids extension maintenance churn.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Indirect prompt injection | Hostile webpage embeds instructions in DOM or `WebMCP` schema. | Attempts unauthorized file edits or secret exfiltration. | Critical | Enforce low-`TrustRank` taint boundary and `Cedar` tool gates. |
| Unintended SaaS mutation | Agent acts inside primary SSO session without scoped tab lending. | Modifies live production dashboard settings or data. | High | Require explicit toolbar tab lending and human handoffs on auth. |
| RAM exhaustion on laptop | Concurrent video recordings and heavy tabs stay open during builds. | Slows desktop UI and crashes local inference workers. | Medium | Track active browser runners inside Resource Lease Broker. |
| Headless CI mismatch | Pipeline invokes `browse` without a desktop Chromium extension. | Automation stalls waiting for extension relay handshake. | Medium | Default CI verification lanes to ephemeral `Playwright MCP`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, QA operators, and AI coding-agent users (`OpenCode`, `Claude Code`, `Cursor`, `Codex`, `Zed`) debugging authenticated dashboards inside everyday Chromium browsers. |
| **Positioning & Messaging** | Lightweight `MIT` Rust CLI, relay, and `MCP` bridge linking agents to Chromium profiles via collapsed tab groups, tab lending, and human auth handoffs. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`anomalyco/browse`, `1,558` stars, `v0.5.1`), multi-package shims (`npm`, `bun`, `pnpm`, `yarn`), `browse install` config patcher, and Chromium extension distribution. |
| **Pricing, Packaging & Monetization** | Completely free `MIT` open-source binary and extension (`$0`), shipping zero hosted cloud proxy or commercial SaaS tiers (`Undisclosed` commercial plans). |
| **Sales Motion & Adoption Loop** | Developers run `browse install` to patch existing `MCP` agent configs automatically, lend one authenticated Chromium tab via toolbar icon, and record redacted HAR/video bug proofs. |
| **Ecosystem, Partnerships & Moats** | First-class `OpenCode` discrete-tool code mode (`navigate`, `snapshot`, `click`), Playwright-style `execute` compatibility for generic `MCP` hosts, and `WebMCP` page tool support. |
| **Retention, Expansion & Risks** | Real browser profiles expose ambient SSO cookies to indirect DOM prompt injection, Chromium extensions break headless CI, and Firefox/Safari lack extension support. |

### Sharbh Counter-GTM Playbook

* Position `anomalyco/browse` as an opt-in human-supervised `Interop` bridge for authenticated dashboard debugging. Keep ephemeral `Playwright MCP` profiles as Sharbh's CI default (`ADR-0006`, `ADR-0007`).
* Isolate `srxd` sockets from the relay for zero-lock-in adoption. Tag snapshots, HAR captures, and `WebMCP` data low-`TrustRank` behind `srx-mcp` + `Cedar`, tracking browser RAM in Resource Lease Broker (`specs/surfaces.md`, `specs/kernel.md`).
* Maintain strict runtime boundaries. Sharbh never bundles Chromium or browser extensions in core `MIT` archives and never defaults autonomous agents to primary SSO profiles.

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
* [Transport Protocol ADR](../../adr/0006-transport.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
