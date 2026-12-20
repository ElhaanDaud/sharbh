# abtop

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** `https://github.com/graykode/abtop` (`cargo install abtop`; shell and PowerShell release installers; ~3,920 stars)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Rust** (`ratatui`, `crossterm`, library crate plus standalone binary)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `graykode/abtop` | SPDX `MIT` | release `v0.5.5` | stars `3,920` | pushed `2026-09-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Exports JSON snapshots for scripts and external dashboards. |
| **TUI** | Full | `htop`-style live terminal monitor for agent sessions, tokens, quotas, and ports. |
| **Desktop GUI** | None | No native desktop window. |
| **IDE** | None | No embedded editor pane or gutter status. |
| **Web** | None | No browser view or `wasm32` build. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet dashboard. |
| **TV** | None | No 10-foot wallboard mode. |

---

## Core Concepts and Technical Mechanisms

* **Session fleet table:** `abtop` tracks concurrent Claude Code, Codex CLI, and OpenCode sessions across local directories. Operators see live status in one terminal screen.
* **Token and context gauges:** Color bars show token totals and context-window fill percentages. Early alerts warn before context compaction or limit hits.
* **Rate-limit quota view:** Dedicated panels track active rate-limit windows across supported agents. Teams balance workloads before API stalls occur.
* **Child process and port scan:** `abtop` inspects child processes and open local TCP ports. It flags orphan dev servers left behind by finished agents.
* **Read-only security posture:** The monitor reads local process metadata and session files only. It requires zero API keys, logins, or network credentials.
* **Reusable library crate:** The Rust crate exposes structured snapshot structs as JSON. Scripts pipe fleet state into automation tools.

---

## Architectural Trade-offs and Limitations

* **Passive read-only scope:** `abtop` observes state only. It cannot pause, kill, restart, or reprioritize a runaway agent inside the UI.
* **Fragile vendor file parsers:** Repeated reads of third-party session files break when upstream CLIs rename log schemas.
* **TUI-only interface:** Teams lack synchronized Desktop GUI, Web, Mobile, Tablet, and TV fleet views.
* **No trace or diff linkage:** Operators see token totals but cannot jump to the prompt span or code diff that burned budget.
* **No hard budget enforcement:** Warning bars alert users after spikes without active dispatch caps.

---

## How Sharbh Surpasses or Uses This

### What Makes abtop Effective Today

* Delivers a fast, zero-config Rust `htop`-style dashboard with no API keys required.
* Surfaces context-window pressure, rate limits, child processes, and orphan ports together.
* Exports clean JSON snapshots through a reusable `MIT` Rust library crate.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Direct daemon telemetry:** `srxd` publishes authoritative session, token, port, and quota state natively without fragile log scraping.
* **Active fleet controls:** Operators pause, kill, throttle, fork, and reap orphan ports directly from the live monitor.
* **Trace-to-diff drilldown:** Select a high-cost session to open its exact `srx-trace` spans, PTY log, and `ChangeId` diff.
* **Six-surface fleet view:** Sharbh renders identical fleet gauges on CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Read-only dashboards that force operators into separate shells to kill runaway processes or close orphan ports.
* Fragile reads of undocumented third-party CLI session files.
* Isolated metric views detached from trace replay, worktrees, and policy enforcement.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
