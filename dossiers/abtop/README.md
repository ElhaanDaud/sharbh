# abtop

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [graykode/abtop](https://github.com/graykode/abtop)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`ratatui`, `crossterm`, reusable library crate + standalone CLI/TUI binary)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`abtop`** (`graykode/abtop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `graykode/abtop` | SPDX `MIT` | release `v0.5.5` | stars `3,921` | pushed `2026-09-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Exports structured JSON fleet snapshots for shell scripts and external dashboards. |
| **TUI** | Native | `btop`/`htop`-style live terminal monitor for coding agents, tokens, quotas, and orphan ports. |
| **Desktop GUI** | None | No native desktop window ships upstream. |
| **IDE** | None | No embedded editor pane or gutter status indicator. |
| **Web** | None | No browser view or `wasm32` build. |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No tablet dashboard. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels:** Distributed via `cargo install abtop`, shell installer, and PowerShell release installers.
* **JSON snapshot export:** Pipes live structured fleet structs directly into scripts, alerts, or custom status bars.
* **Zero-auth read-only scan:** Reads local OS process metadata, TCP sockets, and agent session files without API keys or logins.
* **Community variants:** Inspired ecosystem ports such as `jabtop` (Java/Quarkus port).

---

## Core Concepts & Technical Mechanisms

`abtop` (`graykode/abtop`) is an `MIT` Rust terminal monitor—"like `btop` for AI coding agents"—giving real-time read-only visibility into active `Claude Code`, `Codex CLI`, and `OpenCode` sessions.

* **Unified fleet table:** Lists concurrent `Claude Code`, `Codex CLI`, and `OpenCode` sessions across local workspaces in one `ratatui` screen.
* **Token & context gauges:** Renders live token totals and context-window fill percentages to flag impending compaction or context limits.
* **Rate-limit quota headroom:** Tracks active API rate-limit windows across supported CLIs so operators rebalance before stalls hit.
* **Child process inspection:** Maps subprocess trees spawned by coding agents to catch runaway compilers or hung test runners.
* **Orphan TCP port detection:** Spots lingering local dev servers left listening after agent sessions terminate.
* **Zero-key read-only posture:** Reads local OS `/proc`/process metadata and session files directly—requiring zero API keys, tokens, or cloud logins.
* **Reusable Rust library crate:** Exposes typed snapshot structs consumable programmatically outside the TUI binary.
* **JSON script output:** Emits machine-readable fleet snapshots for piping into automation or monitoring scripts.
* **Fragile third-party file scraping:** Relies on undocumented upstream CLI session log schemas that break silently on vendor updates.
* **Passive-only limitation:** Cannot pause, kill, throttle, fork, or reap orphan ports—nor drill down into `OTLP` spans or `ChangeId` diffs.

```mermaid
flowchart LR
    Proc["OS Process Tree + Open TCP Ports"] --> Abtop["abtop (Rust ratatui / Read-Only)"]
    Logs["Third-Party CLI Logs (Claude / Codex / OpenCode)"] -.fragile schema.-> Abtop
    Abtop --> TUI["Live TUI Gauges + JSON Snapshot"]
    Sharbh["Sharbh srxd (Authoritative IPC + Kill / Reap / Trace-to-Diff)"] -.supersedes.-> TUI
```

---

## Release Notes and Feature Evolution

* **`v0.5.5` (verified `2026-12-20`, `3,920` stars):** Stable `MIT` Rust release monitoring `Claude Code`, `Codex CLI`, and `OpenCode` with token/quota bars and orphan-port detection.
* **Cross-platform installers:** Expanded beyond `cargo install` to release shell and PowerShell installers.
* **Library split:** Exposed typed Rust fleet structs alongside the interactive `ratatui` binary.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cargo install abtop` | Install | Builds pure-Rust TUI + library crate | Built into `srx-tui` / `srx-ui` natively |
| JSON snapshot mode | CLI flag | Prints machine-readable fleet state | `srx status --json` authoritative RPC |
| Session watchers | Read-only scan | Parses `Claude`, `Codex`, `OpenCode` logs | Authoritative `srxd` / `OSC 7501` state |
| Context fill bars | TUI panel | Highlights approaching context limits | Live `srx-llm` budget & context HUD |
| Orphan port panel | TUI panel | Lists leaked listening TCP ports | One-key reap inside `srxd` Resource Broker |
| Rate-limit headroom | TUI panel | Shows active API quota windows | `srx-llm` quota tracker + 5 breakers |

---

## Developer Workflow Analysis

1. **Zero-config launch:** Developer runs `abtop` in a split terminal while running parallel `Claude Code`, `Codex CLI`, and `OpenCode` sessions.
2. **Pressure triage:** Operator watches context-window bars, rate-limit headroom, and orphan dev-server ports in real time.
3. **Manual remediation:** Because `abtop` is read-only, the operator opens a separate shell to kill stuck processes or free orphan ports.
4. **Sharbh upgrade:** `srxd` publishes authoritative state directly over IPC with active pause/kill/throttle/reap controls and click-through trace-to-diff inspection across all 6 surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,920` GitHub stars on `graykode/abtop`, release `v0.5.5`, pushed `2026-09-14`, SPDX `MIT`.
* **Supported agents:** Tracks `3` primary CLIs (`Claude Code`, `Codex CLI`, `OpenCode`) plus OS child processes and TCP ports.
* **Polling CPU & RSS:** Exact idle CPU/RSS footprint compared with push-based `srxd` telemetry remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Read-only local posture:** Requires zero API keys or outbound network access, minimizing credential attack surface.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `graykode/abtop` `v0.5.5` as of `2026-12-20`; track third-party log parsing robustness on malformed JSONL lines.
* **Fragile log-schema scraping (pain point):** Undocumented session file changes in `Claude Code`, `Codex`, or `OpenCode` silently break token and quota readouts.
* **No active controls (pain point):** Forces operators out into another shell to kill runaway processes or close leaked TCP ports.
* **No trace/diff linkage (pain point):** Displays totals without linking back to the exact prompt span, PTY log, or code diff causing spend spikes.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` pure-Rust `ratatui` UX (`3,920` stars, `v0.5.5`); zero API keys or login; tracks tokens, context fill, rate limits, child processes, and orphan ports; reusable library + JSON export. |
| **Weaknesses** | Read-only (no kill/pause/reap controls); scrapes fragile undocumented third-party CLI log schemas; TUI-only (no Desktop/Web/Mobile/TV); zero trace-to-diff linkage or hard budget enforcement. |
| **Opportunities** | Delivering `abtop`-caliber fleet ergonomics directly atop `srxd`'s authoritative state, active process controls, and `srx-trace` drilldowns across 6 surfaces. |
| **Threats** | Upstream CLI log-format churn breaking parsers; built-in fleet dashboards inside ADEs eliminating standalone read-only monitors. |

### Strategic Takeaways

* **SO:** Ship an authoritative, zero-scraping fleet monitor inside `srx-tui` and `srx-ui` exposing tokens, quotas, child PIDs, and orphan ports natively.
* **WO:** Add active one-chord controls (`pause`, `kill`, `throttle`, `fork`, `reap port`) wired to `srxd`'s Resource Lease Broker.
* **ST:** Link every high-cost session row straight to its `srx-trace` span, PTY log, and `ChangeId` diff.
* **WT:** Never scrape undocumented third-party CLI log formats as the primary telemetry source.

---

## Competitive Positioning and TCO

| Dimension | `abtop` (`v0.5.5`) | `Manifest` (`llm-gateway`) | `srxd` Fleet Monitor (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core, zero sidecar |
| **Idle Footprint** | Low Rust TUI (`Unmeasured`) | Node/NestJS/TypeORM | Built into `<50 MB` `srxd` | Push-based zero-polling |
| **Offline / Air-Gap** | Fully offline | Self-host local | Fully offline | `AirgapLocal` default |
| **Active Controls** | Read-only only | Proxy caps/failover | Pause / kill / reap / throttle | Full fleet control |
| **Data Source** | Fragile CLI file scraping | HTTP proxy + `OTLP` | Authoritative daemon IPC | Trace-to-diff drilldown |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Developer** | Watch active token, context, and quota pressure in one view. | Must open separate shells to kill zombies or free ports. | Low; `ratatui` UX matches `srx-tui`. | Active one-key controls + orphan port reaper. |
| **Systems Operator** | Pipe live agent fleet snapshots into scripts cleanly. | Undocumented CLI log updates break `abtop` parsers. | Low; standard JSON output schema. | Stable authoritative `srx status --json` RPC. |
| **FinOps Reviewer** | Jump from a spend spike directly to the offending diff. | Totals show no span, prompt, or code-change link. | Zero; native trace-to-diff link. | Direct `srx-trace` + `ChangeId` drilldown. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious process prints fake session file inflating/hiding usage. | OS user file ownership checks. | Log scraping lacks authenticated IPC (`SO_PEERCRED`). |
| **Tampering** | Crafted third-party JSONL log breaks parser or corrupts view. | Memory-safe Rust parsing. | Add bounded line/size caps against malicious logs. |
| **Repudiation** | Killed orphan server or spike lacks forensic record. | Read-only snapshot only. | Log active control actions in `srx-audit.db`. |
| **Information Disclosure** | Shared-host `/proc` or snapshot JSON exposes command args. | Local-user read-only execution. | Redact secrets inside `srx status --json` output. |
| **Denial of Service** | Tight polling loop across dozens of huge logs burns CPU. | Lightweight Rust TUI loop. | Push-based `srxd` telemetry eliminates polling storms. |
| **Elevation of Privilege** | Passive monitor has zero write/kill rights. | Read-only posture minimizes privilege. | Gate active kill/reap actions behind `Cedar` inside `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Upstream CLI changes log schema** | Medium | High | Blank/wrong token or quota panel | Parser warning | Use authoritative `srxd` IPC / `OSC 7501` instead. |
| **Orphan dev server blocks port silently** | Low | High | Next agent test fails on `EADDRINUSE` | Port scan alert | Reap orphan PID cleanly via `srxd` Resource Broker. |
| **Operator alerted after quota exhausted** | Medium | Medium | Parallel agent stall | Rate-limit gauge | Enforce hard `srx-llm` 5-breaker caps ahead of `429`. |
| **Huge session log stalls poll cycle** | Low | Medium | Laggy TUI refresh | Frame-time spike | Switch to push events + incremental cursors. |
| **Sensitive CLI arg leaked in JSON export** | High | Low | Secret printed to script log | Secret matcher | Redact secrets before serializing snapshots. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and systems operators who run concurrent `Claude Code`, `Codex CLI`, and `OpenCode` sessions locally. |
| **Positioning & Messaging** | Zero-key, read-only Rust terminal monitor (`btop` for AI coding agents) built with `ratatui` and `crossterm`. |
| **Distribution & Acquisition Channels** | GitHub (`graykode/abtop`, `3,921` stars, `v0.5.5`), `crates.io` (`abtop` binary plus library crate), and shell or PowerShell installers. |
| **Pricing, Packaging & Monetization** | `$0` pure open-source `MIT` CLI/TUI binary and reusable Rust library crate with zero commercial tier (`Undisclosed` sponsorship). |
| **Sales Motion & Adoption Loop** | Zero-auth `cargo install abtop` launch in a split terminal pane, immediate token/quota/orphan-port visibility, and `--json` export into operator scripts. |
| **Ecosystem, Partnerships & Moats** | Clean `ratatui` ergonomics inspired community ports such as `jabtop`; zero backend moat because it scrapes undocumented third-party CLI logs. |
| **Retention, Expansion & Risks** | Lightweight zero-API-key UX drives daily TUI habit; upstream CLI log-schema breaks, read-only passive limits (no kill/reap), and TUI-only scope constrain expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target operators frustrated when `abtop` spots orphan TCP ports yet forces manual shell kills, or when CLI updates break log scrapers.
* **Migration & proof-of-value motion:** Move TUI and `--json` workflows to `srx-tui`, `srx-ui`, and `srx status --json` over `srxd` IPC (`OSC 7501`). Gain one-key pause/kill/reap controls, `srx-llm` 5-breaker caps, and `srx-trace` to `ChangeId` drilldowns (`ADR-0001`).
* **Crisp counter-messaging:** Market Sharbh as authoritative `MIT` fleet control across 6 surfaces—active process governance and trace-to-diff forensics rather than passive log scraping.

---

## How Sharbh Surpasses or Uses This

### What Makes abtop Effective Today

* Fast, zero-config `MIT` Rust `ratatui` dashboard (`3,920` stars) combining token/context gauges, rate-limit headroom, child processes, and orphan port visibility with zero API keys.

### How Sharbh Outperforms or Uses It

* **Authoritative daemon telemetry:** `srxd` publishes live session, token, port, and quota state directly over IPC—eliminating fragile third-party log scraping.
* **Active fleet controls:** Pause, kill, throttle, fork, and reap orphan ports straight from the live monitor via the Resource Lease Broker.
* **Trace-to-diff drilldown:** Jump from any spend spike directly to its `srx-trace` span, PTY log, and `ChangeId` diff across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Read-only monitors forcing operators into separate shells to kill runaway processes or close orphan ports.
* Fragile scraping of undocumented third-party CLI session files.
* Isolated metric screens detached from trace replay, worktrees, and policy enforcement.

---

## Primary Sources

* [graykode/abtop GitHub repository](https://github.com/graykode/abtop)
* [abtop Releases (`v0.5.5`)](https://github.com/graykode/abtop/releases)
* [abtop Crate on crates.io](https://crates.io/crates/abtop)

---

## Cross-References

* [Manifest Dossier](../manifest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
