# AgentAPI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [coder/agentapi](https://github.com/coder/agentapi)
* **Access & License:** Open-source, **MIT** (**ARCHIVED** `2026-09-13`; zero active upstream maintenance)
* **Language / Stack:** **Go** (`lib/termexec`, `lib/screentracker`, `lib/httpapi`) plus embedded **Next.js** web UI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`agentapi`** (`coder/agentapi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coder/agentapi` | SPDX `MIT` | release `v0.12.2` | stars `1,493` | pushed `2026-09-13` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches `agentapi server -- <agent_command>` wrapping target CLI agent binaries. |
| **TUI** | None | No native terminal client ships upstream. |
| **Desktop GUI** | None | No native desktop application exists. |
| **IDE** | None | No embedded IDE extension exists. |
| **Web** | Partial | Embedded Next.js chat UI served at `http://localhost:3284/chat`. |
| **Mobile** | None | No native iOS or Android client exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **OpenAPI routes:** Exposes `/openapi.json` and interactive `/docs` alongside `POST /message` and `GET /messages`.
* **Command wrapper syntax:** Launches any interactive CLI through `agentapi server -- <agent_command>`.
* **Virtual terminal engine:** Translates REST message payloads into simulated keystrokes via `lib/termexec`.
* **Screen-buffer parser:** Infers turn completion and assistant replies from rendered terminal grids via `lib/screentracker`.

---

## Core Concepts & Technical Mechanisms

AgentAPI (`coder/agentapi`, archived `2026-09-13`) is an `MIT` Go HTTP wrapper (`1,493` stars) that exposes one OpenAPI REST server and embedded Next.js chat UI in front of interactive CLI agents such as `Claude Code`, `Aider`, `Goose`, `Codex`, `Gemini CLI`, `Amp`, and `OpenCode`.

* **Unified OpenAPI facade:** Standardizes disparate CLI agents behind `/openapi.json`, `/docs`, `POST /message`, and `GET /messages`.
* **In-memory terminal emulation (`lib/termexec`):** Runs each target CLI inside a virtual PTY and converts HTTP requests into simulated keystrokes.
* **Screen-state parser (`lib/screentracker`):** Scrapes rendered terminal buffers to detect idle prompts and extract assistant text.
* **Embedded Next.js chat UI:** Compiles a minimal web frontend at `http://localhost:3284/chat` directly inside the Go binary.
* **Broad CLI coverage:** Targets `Claude Code`, `Aider`, `Goose`, `Codex`, `Gemini CLI`, `Amp`, and `OpenCode` without upstream patches.
* **Automation bridge:** Enables CI scripts, PR bots, and `MCP` servers to drive interactive agents via simple HTTP calls.
* **Fragile screen-scrape heuristics:** Breaks silently whenever a wrapped CLI alters ANSI colors, spinners, or TUI box layouts.
* **Discarded structured telemetry:** Flattening output into text grids loses typed tool calls, token totals, errors, and diffs.
* **No crash-isolated persistence:** Restarting the `agentapi` process destroys attached virtual terminals and active session state.
* **Archived lifecycle:** Repository was archived on `2026-09-13`, leaving upstream CLI drift and security fixes unmaintained.

```mermaid
flowchart LR
    Client["HTTP / MCP / CI Client"] --> API["lib/httpapi (/message, /messages, /openapi.json)"]
    API --> Term["lib/termexec (Virtual Terminal Keystrokes)"]
    Term --> CLI["Wrapped CLI (Claude / Aider / Goose / Codex / Gemini)"]
    CLI --> Scrape["lib/screentracker (ANSI Buffer Parser)"]
    Scrape --> UI["Embedded Next.js UI (localhost:3284/chat)"]
    Sharbh["Sharbh srxd (Native ACP v2 + MCP + srx-pty)"] -.supersedes.-> API
```

---

## Release Notes and Feature Evolution

* **`v0.12.2` (final release, archived `2026-09-13`, `1,493` stars):** Final `MIT` snapshot verified `2026-12-20`.
* **Archived status:** No further upstream patches address ANSI layout changes in newer CLI agent releases.
* **Historical significance:** Pioneered uniform HTTP/OpenAPI wrapping before structured `ACP v2` adoption matured.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Endpoint | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `agentapi server -- <cmd>` | CLI | Wraps interactive CLI in virtual PTY | `srx-pty` crash-isolated adapter inside `srxd` |
| `POST /message` | REST | Injects prompt as keystrokes | Typed `ACP v2` / `MCP` request RPC |
| `GET /messages` | REST | Returns screen-scraped history | Structured `srx-kernel` event stream |
| `/openapi.json` / `/docs` | Spec | Auto-generated HTTP API schema | Versioned `ACP v2` + `srx-proto` schemas |
| `localhost:3284/chat` | Web UI | Embedded Next.js chat panel | Six-surface `srx-ui` (`wasm32` / Desktop / TUI) |

---

## Developer Workflow Analysis

1. **Wrapper launch:** Operator starts `agentapi server -- <agent_command>` to expose an interactive CLI on port `3284`.
2. **Programmatic dispatch:** CI script or bot calls `POST /message` and polls `GET /messages` while `lib/screentracker` parses ANSI frames.
3. **Browser observation:** Developer opens `http://localhost:3284/chat` to view scraped assistant replies.
4. **Sharbh upgrade:** `srxd` communicates natively over `ACP v2` and `MCP` with typed tool events, reserving `srx-pty` strictly as an isolated legacy fallback (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,493` GitHub stars on `coder/agentapi`, final release `v0.12.2`, archived `2026-09-13`, SPDX `MIT`.
* **Wrapped CLI count:** Targets `7` named CLIs (`Claude Code`, `Aider`, `Goose`, `Codex`, `Gemini CLI`, `Amp`, `OpenCode`).
* **Binary size and RSS:** Go plus bundled Next.js idle footprint remains `Unmeasured`.
* **Scrape accuracy:** Turn-completion detection error rate on modern CLI releases remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Loopback auth gap:** Default loopback HTTP exposure lacks fine-grained capability policies or `Cedar` checks against untrusted local callers.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `coder/agentapi` `v0.12.2` as of `2026-12-20`; archived status stops future dependency updates.
* **Broken screen scraping (pain point):** TUI redesigns, progress bars, and spinners silently break `lib/screentracker` parsing.
* **Lost telemetry (pain point):** Flat terminal text drops structured token usage, tool-call arguments, and diff provenance.
* **Process-coupled state (pain point):** Crash or restart of `agentapi` kills all wrapped agent terminals immediately.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean OpenAPI contract (`/openapi.json`, `/docs`); zero-setup embedded web UI (`/chat`); worked across `7` disparate CLI agents without upstream forks; `MIT` license (`1,493` stars). |
| **Weaknesses** | **Archived** `2026-09-13`; brittle ANSI screen scraping; discards typed tool calls, tokens, and diffs; minimal loopback auth; no TUI/Desktop/Mobile/TV; restart drops sessions. |
| **Opportunities** | Replacing keystroke scraping with native `ACP v2` and `MCP` typed streams inside crash-isolated `srxd` across all six surfaces. |
| **Threats** | Continuing reliance on archived wrappers exposes teams to broken TUI parsers and unpatched Go/Next.js dependencies. |

### Strategic Takeaways

* **SO:** Standardize primary agent control on native `ACP v2` and `MCP` protocols rather than PTY text scraping (`ADR-0006`).
* **WO:** Keep `srx-pty` inside `srxd` as a crash-isolated fallback only for legacy tools lacking `ACP`/`MCP`.
* **ST:** Gate every local Unix socket and remote `WebTransport` endpoint with `Cedar` capability policies.
* **WT:** Never build production ADE automation on archived screen-scraping binaries.

---

## Competitive Positioning and TCO

| Dimension | `AgentAPI` (`v0.12.2`, Archived) | `Sharbh` (`srxd` + `ACP v2`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Maintenance Status** | **Archived** (`2026-09-13`) | Active pure-Rust core | Long-term maintained |
| **Transport Protocol** | Virtual PTY keystrokes + scrape | Native `ACP v2` + `MCP` | Typed event streams |
| **Telemetry Fidelity** | Flat text grid only | Tool calls, tokens, diffs, `OTLP` | Lossless provenance |
| **Auth / Policy** | Minimal loopback HTTP | `SO_PEERCRED` + `Cedar` + `WebTransport` | Fail-closed default |
| **Surfaces** | CLI + minimal `/chat` web | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |
| **License** | `MIT` (archived; zero upstream fixes) | `MIT` pure-Rust core (active) | Maintained `MIT` |
| **Idle RSS / Footprint** | Go binary + embedded Next.js (`Unmeasured`) | Native `srxd` + `srx-pty` daemon | `<15 MB` daemon RSS |
| **Offline / Air-Gap Cost** | Zero license fee; self-patch maintenance cost | Free offline `AirgapLocal` default | Zero vendor fee |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **CI / Bot Developer** | Drive CLI coding agents programmatically. | Archived screen scraper breaks on CLI updates. | Low; `ACP v2` replaces `/message`. | Typed `srx-proto` + `ACP v2` RPCs. |
| **Platform Engineer** | Expose remote chat control safely. | Unauthenticated localhost port risks injection. | Low; no persistent proprietary DB. | `Cedar`-gated `WebTransport` (`ADR-0006`). |
| **Multi-Agent Operator** | Recover sessions after daemon restarts. | Restarts terminate attached virtual PTYs. | Zero; crash-isolated `srxd` design. | Durable `srx-pty` persistence. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Any local process sends prompts to port `3284`. | Loopback binding only. | Enforce `SO_PEERCRED` and passkey/token auth. |
| **Tampering** | Terminal escape sequence fools `lib/screentracker`. | Buffer parsing heuristics. | Use typed `ACP v2` JSON/binary framing instead. |
| **Repudiation** | Disputed prompt sent via HTTP automation. | Minimal chat history in RAM. | Durable hash-chained logs in `srx-audit.db`. |
| **Information Disclosure** | Scraped transcript leaks raw terminal secrets. | No built-in secret scrub. | Run pre-write `srx-redact` inside `srxd`. |
| **Denial of Service** | Heavy spinner output stalls screen parser loop. | Go runtime limits only. | Backpressure-bounded `srx-pty` ring buffers. |
| **Elevation of Privilege** | Prompt injection drives arbitrary keystrokes. | Wrapped CLI permissions. | `Cedar` capability gates before tool execution. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Wrapped CLI updates TUI layout** | High | High | Parser stalls or truncates replies | Timeout on `/messages` | Switch to native `ACP v2` / `MCP` adapter. |
| **Unpatched dependency in archived repo** | High | Medium | Local HTTP or Web UI vuln | Advisory scan | Retire archived binary; use `srxd`. |
| **Process crash kills active agent** | High | Medium | Lost work and PTY state | Exit alert | Crash-isolated `srx-pty` keeps state alive. |
| **Loopback prompt injection** | Critical | Low | Unauthorized agent execution | Audit miss | Fail-closed `Cedar` + `SO_PEERCRED` checks. |
| **ANSI colors corrupt message text** | Low | High | Garbled bot responses | Test failure | Typed RPC eliminates ANSI scraping entirely. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CI/CD bot authors, platform engineers, and `MCP` integrators who want an HTTP OpenAPI wrapper over interactive terminal coding CLIs. |
| **Positioning & Messaging** | Zero-patch Go + embedded Next.js wrapper (`v0.12.2`, archived `2026-09-13`) that exposes `POST /message`, `GET /messages`, and `localhost:3284/chat` across `7` CLIs. |
| **Distribution & Acquisition Channels** | Historical GitHub distribution (`coder/agentapi`, `1,493` stars, pushed `2026-09-13`, status `ARCHIVED`) as a standalone Go binary. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source utility (`v0.12.2`); archived status shifts all ongoing TUI-parser and Go/Next.js CVE patching onto end-user teams. |
| **Sales Motion & Adoption Loop** | Run `agentapi server -- <agent_command>`, test `/docs` OpenAPI routes and `/chat`, and wire CI scripts before upstream CLI updates break `lib/screentracker`. |
| **Ecosystem, Partnerships & Moats** | Built by `Coder` to bridge `Claude Code`, `Aider`, `Goose`, `Codex`, `Gemini CLI`, `Amp`, and `OpenCode`; archival erased its maintenance moat as `ACP v2` rose. |
| **Retention, Expansion & Risks** | Simplicity drove early prototypes; permanent `2026-09-13` archival, brittle ANSI scraping, dropped tool/token telemetry, unauthenticated loopback HTTP, and crash-lost sessions force migration off it. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target CI/bot teams stranded on archived `coder/agentapi` (`v0.12.2`) whenever CLI TUI updates break `lib/screentracker` or security audits flag unauthenticated port `3284`.
* **Migration & proof-of-value motion:** Replace `POST /message` and `localhost:3284/chat` with `MIT` `srxd` native `ACP v2`, `MCP`, and `srx-proto` RPCs (`ADR-0001`, `ADR-0006`). Keep crash-isolated `srx-pty` only for legacy CLIs behind `SO_PEERCRED`, `Cedar`-gated `WebTransport`, and `srx-redact`.
* **Crisp counter-messaging:** Market Sharbh as actively maintained pure-Rust structured telemetry and durable session control to replace dead Go/Next.js screen scraping.

---

## How Sharbh Surpasses or Uses This

### What Makes AgentAPI Effective Today

* Demonstrated clear demand for a single OpenAPI contract in front of `7` interactive CLI coding agents (`1,493` stars).
* Bundled a zero-setup web chat UI (`/chat`) inside one compiled `MIT` binary.
* Simplified early `MCP` delegation and pull-request automation before `ACP v2` existed.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native structured protocol (`ACP v2` + `MCP`):** Carries typed events, tool calls, token counts, diffs, and cancellations with zero ANSI screen scraping (`ADR-0006`).
* **Crash-isolated fallback (`srx-pty`):** Hosts legacy PTY-only tools inside `srxd` with strict timeouts, ring buffers, and durable session recovery.
* **Fail-closed capability API:** Authenticates local Unix sockets (`SO_PEERCRED`) and remote `WebTransport` clients through `Cedar` policies across all six surfaces (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Screen-scraped keystroke bridges as a primary agent transport protocol.
* Archived, unmaintained wrappers discarding structured tool-call and token telemetry.
* Unauthenticated HTTP endpoints exposing local agent terminals to arbitrary callers.

---

## Primary Sources

* [coder/agentapi GitHub repository (archived)](https://github.com/coder/agentapi)
* [AgentAPI Releases (`v0.12.2`)](https://github.com/coder/agentapi/releases)
* [Agent Client Protocol (ACP)](https://agentclientprotocol.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
