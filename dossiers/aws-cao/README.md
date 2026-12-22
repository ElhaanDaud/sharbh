# CLI Agent Orchestrator (CAO)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [awslabs/cli-agent-orchestrator](https://github.com/awslabs/cli-agent-orchestrator)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python 3.10+** (`uv tool install`, `cao-server`), **`tmux` 3.3+**, WebSocket PTY streaming, local Web UI (`localhost:9889`), **`MCP`**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`aws-cao`** (`awslabs/cli-agent-orchestrator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `awslabs/cli-agent-orchestrator` | SPDX `Apache-2.0` | release `v2.6.0` | stars `2,003` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `cao-server`, `cao install`, `cao launch`, and `cao session status` for fleet control. |
| **TUI** | Partial | Relies on raw `tmux` windows and panes rather than a custom rich TUI. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No integrated code editor or LSP client exists. |
| **Web** | Partial | Local web monitor on `http://localhost:9889` streams PTY views. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Distribution via `uv`:** Installs cleanly with `uv tool install` requiring Python 3.10+ and `tmux` 3.3+ on the host.
* **Three `MCP` verbs:** Exposes **Handoff** (synchronous wait), **Assign** (parallel async worker), and **Send Message** (direct text) over `MCP` and HTTP.
* **Crontab scheduling:** Supports cron-like scheduled flows for routine monitoring and unattended recurring runs.
* **Provider roster:** Drives `Claude Code`, `Kiro CLI`, `Codex`, `GitHub Copilot CLI`, `Cursor CLI`, and `Antigravity CLI` using native auth state.

---

## Core Concepts & Technical Mechanisms

AWS CLI Agent Orchestrator (`awslabs/cli-agent-orchestrator`) is an `Apache-2.0` Python + `tmux` supervisor-worker orchestrator (`1,987` stars) that coordinates multiple CLI coding agents through three simple `MCP` primitives, cron-like schedules, and a local WebSocket monitor at `localhost:9889`.

* **Supervisor-worker topology:** Keeps architectural context inside one supervisor session while delegating domain tasks to specialized worker CLIs.
* **Three coordination primitives:** Provides `Handoff` (sync wait), `Assign` (async parallel worker), and `Send Message` (direct text) via `MCP` and HTTP.
* **Isolated `tmux` panes:** Launches every supervisor and worker inside a dedicated `tmux` 3.3+ window so operators attach and override directly.
* **`cao-server` control plane:** Local Python 3.10+ server tracks fleet status, schedules cron flows, and streams PTY output over WebSockets.
* **Scheduled automated flows:** Supports crontab-like scheduling for recurring monitoring and unattended automation tasks.
* **Provider-neutral CLI reuse:** Preserves native login state across `Claude Code`, `Kiro CLI`, `Codex`, `GitHub Copilot CLI`, `Cursor CLI`, and `Antigravity CLI`.
* **Local web monitor (`localhost:9889`):** Streams active session views into a lightweight browser dashboard.
* **Fragile `tmux` IPC:** Pane scraping and keystroke injection break whenever wrapped CLIs modify prompts or TUI layouts.
* **Multi-runtime install chain:** Requires Python 3.10+, `uv`, `tmux` 3.3+, and each target CLI aligned on the host.
* **Shared checkout risk:** Runs parallel workers without automatic CoW worktrees, OS sandboxes, `Cedar` gates, or `ChangeId` attribution.

```mermaid
flowchart LR
    Sup["Supervisor CLI (tmux window)"] -->|Handoff / Assign / Send Message| Srv["cao-server (Python 3.10+ / MCP / HTTP / Cron)"]
    Srv --> W1["Worker 1 (Claude / Kiro / Codex in tmux)"]
    Srv --> W2["Worker 2 (Copilot / Cursor / Antigravity in tmux)"]
    Srv --> Web["Local Web UI (localhost:9889)"]
    Sharbh["Sharbh srxd (Single Rust Binary + srx-pty + ACP v2 + CoW + Cedar)"] -.supersedes.-> Srv
```

---

## Release Notes and Feature Evolution

* **`v2.6.0` (verified `2026-12-20`, `1,987` stars):** Active `Apache-2.0` release supporting `6` named CLI providers, cron scheduling, `MCP`, and `localhost:9889` Web UI.
* **Update cadence:** Pushed `2026-12-20`, showing active AWS Labs maintenance.
* **Ergonomic baseline:** Keeps supervisor-worker verbs minimal (`Handoff`, `Assign`, `Send Message`) so LLMs compose flows reliably.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cao-server` | Control plane | Python + WebSocket server (`localhost:9889`) | Pure-Rust `srxd` daemon IPC |
| `cao install` / `cao launch` | CLI | Sets up and boots agent topology | `srx` declarative `.srx/` launch |
| `cao session status` | CLI | Prints active supervisor/worker state | `srx status` across 6 surfaces |
| `Handoff` / `Assign` / `Send Message` | `MCP` verbs | Sync, async, and direct delegation | Typed `Task` / `Dispatch` / `Mailbox` |
| `tmux` 3.3+ windows | Execution | One pane per agent session | Crash-isolated `srx-pty` (`<15 MB` RSS) |
| Cron schedule flows | Automation | Unattended recurring tasks | Policy-capped `srxd` scheduler |

---

## Developer Workflow Analysis

1. **Prerequisites and start:** Operator installs Python 3.10+, `uv`, `tmux` 3.3+, and runs `cao-server` plus `cao launch`.
2. **Hierarchical delegation:** Supervisor calls `Handoff`, `Assign`, or `Send Message` over `MCP` to fan work across worker `tmux` windows.
3. **Inspect and override:** Operator attaches directly to any `tmux` pane or checks `http://localhost:9889` to monitor live PTY streams.
4. **Sharbh upgrade:** One static pure-Rust `srx` binary replaces Python, `uv`, and `tmux` scraping with typed `ACP v2` streams, automatic CoW worktrees, `Cedar` envelopes, and six-surface fleet control (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,987` GitHub stars on `awslabs/cli-agent-orchestrator`, release `v2.6.0`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Supported CLI roster:** `6` named providers (`Claude Code`, `Kiro CLI`, `Codex`, `GitHub Copilot CLI`, `Cursor CLI`, `Antigravity CLI`).
* **Server idle RSS:** Exact combined Python `cao-server` plus `tmux` footprint remains `Unmeasured`.
* **Handoff latency:** Round-trip `Handoff` / `Assign` parse latency across `tmux` panes remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Clear verb surface:** Three bounded delegation verbs simplify auditing compared with open-ended shell spawning.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `awslabs/cli-agent-orchestrator` `v2.6.0` as of `2026-12-20`.
* **Shared working tree collisions (pain point):** Workers share host filesystems without automatic CoW worktrees or OS sandboxes.
* **Fragile `tmux` scraping (pain point):** Keystroke injection and screen polling fail when vendor CLIs update TUI screens.
* **Local unencrypted web monitor (pain point):** Port `9889` lacks E2E P2P encryption, passkeys, and mobile/tablet/TV layouts.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clear supervisor-worker pattern (`Handoff`, `Assign`, `Send Message`); `Apache-2.0` AWS Labs backing (`1,987` stars, `v2.6.0`); `6` CLI providers; cron schedules; direct `tmux` attach override; `MCP` server. |
| **Weaknesses** | Fragile `tmux` keystroke scraping; Python 3.10+ / `uv` / `tmux` 3.3+ install chain; no auto worktrees or OS sandboxes; no `Cedar` budgets or `ChangeId` attribution; basic local web view only. |
| **Opportunities** | Preserving the three crisp coordination verbs atop typed `ACP v2` streams, automatic CoW worktrees, and `Cedar`-scoped workers in pure Rust. |
| **Threats** | Upstream CLI UI redesigns breaking `tmux` scrapers; native single-binary ADE orchestrators lowering setup friction to zero. |

### Strategic Takeaways

* **SO:** Mirror `Handoff`, `Assign`, and `Send Message` semantics as typed `srx-kernel` RPCs (`Task`, `Dispatch`, `Mailbox`).
* **WO:** Ship one static Rust binary with zero Python, `uv`, or `tmux` dependencies and millisecond cold start.
* **ST:** Assign every delegated worker an isolated CoW worktree, `Cedar` capability envelope, and kernel sandbox (`ADR-0007`).
* **WT:** Never build multi-agent transport on `tmux` screen scraping or unauthenticated localhost web ports.

---

## Competitive Positioning and TCO

| Dimension | `AWS CAO` (`v2.6.0`) | `OpenRig` (`v0.8.0`) | `Sharbh` (`srxd` + `srx-pty`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Runtime Deps** | Python 3.10+ + `uv` + `tmux` | Node + Hono + `tmux` | Single static Rust binary | Zero external mux |
| **IPC Protocol** | `tmux` scraping + `MCP` | `tmux` + HTTP + `MCP` | Typed `ACP v2` + `srx-proto` | Zero screen scraping |
| **Worker Isolation** | Shared host directory | Shared host directory | CoW worktree + `Cedar` sandbox | Fail-closed default |
| **Surfaces** | CLI + `localhost:9889` | CLI + partial TUI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Tech Lead** | Delegate sub-tasks cleanly from one supervisor agent. | Shared checkouts collide and `tmux` scrapes break. | Low; `3` verbs map directly. | Typed `srx-kernel` DAG + CoW. |
| **Platform Operator** | Run scheduled unattended agent workflows. | Python/`uv`/`tmux` version drift across hosts. | Low; cron specs port cleanly. | Single binary + budget breakers. |
| **Security Reviewer** | Bound what a worker agent can touch vs supervisor. | Zero `Cedar` policy or `ChangeId` attribution. | Zero; native policy kernel. | Tighten-only `Cedar` envelopes. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue worker spoofs supervisor `Send Message` call. | Localhost HTTP/`MCP` server. | Authenticate sender identity via `SO_PEERCRED`. |
| **Tampering** | Concurrent workers overwrite the same file. | Separate `tmux` windows only. | Isolate each worker in its own CoW worktree. |
| **Repudiation** | Disputed action inside unattended cron flow. | Local session output logs. | Hash-chained `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Worker pane prints secrets into `localhost:9889`. | Loopback binding only. | `srx-redact` + passkey `WebTransport` (`ADR-0006`). |
| **Denial of Service** | Unbounded `Assign` fan-out or cron loop drains quota. | Manual `cao session status`. | Hard depth, concurrency, and `srx-llm` budget caps. |
| **Elevation of Privilege** | Worker gains broader rights than supervisor task. | Native CLI login state. | Tighten-only `Cedar` monotonicity per worker. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Worker CLI changes TUI prompt layout** | High | High | `Handoff` hangs or misreads reply | Timeout error | Replace `tmux` scraping with typed `ACP v2`. |
| **Parallel workers edit same source file** | High | High | Corrupted working tree | Git conflict | Auto-provision one CoW worktree per worker. |
| **Cron flow burns API budget overnight** | Medium | Medium | Unexpected token bill | Spend spike | Hard `srx-llm` 5-breaker budget cap. |
| **`tmux` version mismatch (`<3.3`)** | Low | Medium | `cao launch` refuses to start | Preflight error | Zero `tmux` dependency in pure-Rust `srxd`. |
| **Unauth local process accesses port `9889`** | High | Low | Secret/prompt exposure | Audit miss | Authenticated Unix socket + `Cedar` policy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Tech leads and platform operators who run multi-agent fleets across existing CLI tools (`Claude Code`, `Kiro CLI`, `Codex`, `Copilot CLI`, `Cursor CLI`, `Antigravity CLI`). |
| **Positioning & Messaging** | Pitches a lightweight, vendor-neutral `Apache-2.0` supervisor-worker orchestrator built on `tmux` 3.3+ and three clean `MCP` verbs (`Handoff`, `Assign`, `Send Message`). |
| **Distribution & Acquisition Channels** | Distributes via `awslabs/cli-agent-orchestrator` (`2,003` stars, `v2.6.0`), `uv tool install`, AWS Labs documentation, and `localhost:9889` local dashboards. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source orchestrator backed by AWS Labs; operators pay existing vendor CLI subscriptions and API token bills (`Undisclosed` AWS internal spend). |
| **Sales Motion & Adoption Loop** | Zero-cost CLI pull: operators keep native CLI auth state, install Python 3.10+ / `uv` / `tmux` 3.3+, run `cao-server` and `cao launch`, and schedule cron flows. |
| **Ecosystem, Partnerships & Moats** | AWS Labs trust, native auth preservation across `6` major coding CLIs, direct `tmux` pane attach for human overrides, and simple 3-verb LLM composition. |
| **Retention, Expansion & Risks** | `tmux` scraping breaks when upstream CLIs change TUI layouts; shared working directories cause file collisions; lacks OS sandboxes, `Cedar` budgets, and mobile/IDE views. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target multi-agent leads who hit `tmux` keystroke-scrape failures after CLI updates, parallel checkout collisions, and Python/`uv`/`tmux` host version drift.
* **Migration & proof-of-value motion:** Map `Handoff`, `Assign`, and `Send Message` directly to typed `Task`, `Dispatch`, and `Mailbox` RPCs in `MIT` `srx-kernel`, `srxd`, and `srx-pty` (`<15 MB` RSS) over `ACP v2` (`ADR-0001`, `ADR-0006`, `ADR-0007`).
* **Counter-messaging:** Ship one static `MIT` Rust binary that gives every delegated worker an isolated CoW worktree, `Cedar` capability envelope, `5`-breaker `srx-llm` budget cap, and six-surface control.

---

## How Sharbh Surpasses or Uses This

### What Makes CLI Agent Orchestrator Effective Today

* Defines a clean supervisor-worker pattern with three crisp `MCP` verbs (`Handoff`, `Assign`, `Send Message`).
* Supports `6` major CLI providers, cron-like scheduled flows, and direct pane attachment (`1,987` stars, `v2.6.0`).
* Preserves vendor-native authentication state under permissive `Apache-2.0` licensing.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native typed daemon (`srxd`):** Replaces Python, `uv`, and `tmux` keystroke scraping with typed IPC over `srx-pty` and `ACP v2` streams in one static binary (`ADR-0001`).
* **Isolated CoW DAG workers:** Automatically grants each worker its own CoW worktree, `Cedar` capability envelope, and kernel sandbox (`ADR-0007`).
* **Full multi-surface control:** Renders supervisor-worker graphs across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* `tmux` screen scraping and keystroke injection as an inter-agent transport layer.
* Shared working directories lacking automatic worktree or OS sandbox boundaries.
* Multi-runtime install chains requiring Python, `uv`, and `tmux` version alignment.

---

## Primary Sources

* [awslabs/cli-agent-orchestrator GitHub repository](https://github.com/awslabs/cli-agent-orchestrator)
* [CLI Agent Orchestrator Releases (`v2.6.0`)](https://github.com/awslabs/cli-agent-orchestrator/releases)
* [CLI Agent Orchestrator Documentation](https://awslabs.github.io/cli-agent-orchestrator/)

---

## Cross-References

* [dmux Dossier](../dmux/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
