# OpenRig

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [mvschwarz/openrig](https://github.com/mvschwarz/openrig)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** (`rig` CLI, **Hono** local HTTP daemon), **SQLite**, **`tmux`**, embedded **`MCP`** server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`openrig`** (`mvschwarz/openrig`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mvschwarz/openrig` | SPDX `Apache-2.0` | release `v0.8.1` | stars `9,148` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `npm` CLI (`rig`) loads declarative YAML topologies and manages team seats inside `tmux`. |
| **TUI** | Partial | Provides a terminal view alongside `tmux` panes and splits as the operator console. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No IDE extension or native code editor exists. |
| **Web** | None | No standalone browser workspace exists. |
| **Mobile** | None | No native iOS or Android client exists. |
| **Tablet** | None | No tablet dashboard exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hono local daemon:** Runs a background TypeScript/Hono HTTP server tracking seat state, queues, and message routing.
* **Embedded `MCP` server:** Lets lead and worker agents query team topology, read queues, and modify rig seats dynamically.
* **Durable seat mapping:** Maps transient `tmux` agent processes to persistent named roles such as developer and reviewer.
* **Specialized skill templates:** Ships YAML specs and skill definitions for repeatable multi-seat team topologies.

---

## Core Concepts & Technical Mechanisms

OpenRig (`mvschwarz/openrig`) is an `Apache-2.0` TypeScript multi-agent orchestration runtime (`9,136` stars). It turns unmodified CLI agents (`Claude Code`, `Codex`, `Pi`) running inside persistent `tmux` sessions into structured teams backed by a Hono daemon, SQLite queues, and an embedded `MCP` server.

* **Declarative YAML rig topologies:** Defines multi-seat team layouts (such as developer plus reviewer) in checked-in YAML specifications.
* **Durable seat identities:** Separates persistent team roles ("seats") from transient underlying agent CLI processes.
* **Local Hono HTTP daemon:** Coordinates active seats, routes messages, and exposes state over a local HTTP control plane.
* **SQLite persistence:** Stores task queues, team topologies, message histories, and seat metadata across restarts.
* **Persistent `tmux` execution:** Keeps unmodified `Claude Code`, `Codex`, and `Pi` processes alive inside isolated host `tmux` sessions.
* **Targeted task routing:** Delegates work explicitly from lead seats to specialized worker seats instead of broadcasting prompts.
* **Durable work queues:** Retains queued tasks even when individual agent processes crash, exit, or detach.
* **Embedded `MCP` server:** Exposes rig introspection and routing tools so agents coordinate directly through standard `MCP` calls.
* **`tmux` scraping fragility:** Couples terminal lifecycle and output capture to external `tmux` text buffers instead of typed PTY IPC.
* **Ambient host trust boundary:** Runs worker CLIs inside shared host shells without OS sandboxes, `Cedar` taint rules, or CoW worktrees.

```mermaid
flowchart LR
    YAML["YAML Rig Topology Spec"] --> Daemon["OpenRig Daemon (TypeScript + Hono)"]
    Daemon --> DB["SQLite (Queues + Topologies + History)"]
    Daemon --> MCP["Embedded MCP Server (rig CLI / TUI)"]
    Daemon --> Tmux["Persistent tmux Sessions (Claude / Codex / Pi)"]
    Sharbh["Sharbh srxd (srx-pty + STRICT SQLite DAG + Cedar)"] -.supersedes.-> Daemon
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (verified `2026-12-20`, `9,136` stars):** Active `Apache-2.0` release featuring durable SQLite queues, YAML topologies, `rig` CLI/TUI, Hono daemon, and embedded `MCP`.
* **Update cadence:** Pushed `2026-12-20`, reflecting active iteration on multi-seat CLI orchestration.
* **Agent neutrality:** Wraps unmodified upstream CLIs without rewriting model loops or provider auth.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| YAML rig manifest | Config | Checked-in team seats and roles | `.srx/config.toml` from committed `HEAD` |
| `rig` CLI / TUI | Operator UI | Inspects seats, queues, and logs | Unified `srx` CLI + `Ratatui` `srx-tui` |
| Hono HTTP daemon | Control plane | Routes seat messages locally | Pure-Rust `srxd` over `SO_PEERCRED` IPC |
| SQLite state store | Persistence | Queues, topologies, message logs | `srx-kernel` `STRICT` SQLite DAG tables |
| `tmux` sessions | Execution | One session per seat on host | `srx-pty` (`<15 MB` RSS, `OSC 133`/`7501`) |
| Embedded `MCP` server | Coordination | Agents inspect/route rig tasks | Typed `Run`, `Task`, `Dispatch`, `Mailbox` |

---

## Developer Workflow Analysis

1. **Topology declaration:** Developer writes or picks a YAML rig spec defining seat identities such as lead, developer, and reviewer.
2. **Daemon startup:** `rig` launches the Hono daemon backed by SQLite and spawns unmodified CLI agents inside persistent `tmux` sessions.
3. **Structured delegation:** Lead seat routes targeted tasks via the embedded `MCP` server; SQLite preserves queues across crashes or SSH disconnects.
4. **Sharbh upgrade:** `srxd` replaces Node.js, Hono, and `tmux` with native `srx-pty`, loads `.srx/config.toml` fail-closed from committed `HEAD`, and isolates each worker in its own CoW worktree and `Cedar` sandbox across six surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,136` GitHub stars on `mvschwarz/openrig`, release `v0.8.0`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Daemon idle RSS:** Exact memory footprint of the Node.js/TypeScript Hono daemon plus `tmux` server remains `Unmeasured`.
* **Seat recovery latency:** Restart time for crashed agent seats draining SQLite queues remains `Unmeasured`.
* **Max concurrent seats:** Validated throughput ceiling on one workstation remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Structured coordination gain:** Named seats and SQLite queues prevent lost prompts compared with ad-hoc terminal tabs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `mvschwarz/openrig` `v0.8.0` as of `2026-12-20`.
* **Unverified repo config risk (pain point):** Checked-in YAML topologies can introduce risky commands if loaded without committed-`HEAD` verification.
* **Ambient host permissions (pain point):** Workers share host credentials and filesystem access inside `tmux` with zero OS sandbox or `Cedar` gate.
* **`tmux` and Node.js prerequisites (pain point):** Requires external `tmux`, Node.js, and `npm` dependencies, adding supply-chain and version churn.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`9,136` stars, `v0.8.0`); permissive `Apache-2.0` license; durable SQLite queues; clean seat identity model; works with unmodified `Claude Code`, `Codex`, and `Pi` CLIs; embedded `MCP`. |
| **Weaknesses** | Fragile `tmux` session coupling; Node.js/`npm` runtime dependency; zero OS sandboxing or `Cedar` policies; no Desktop, IDE, Web, Mobile, Tablet, or TV surfaces. |
| **Opportunities** | Implementing durable seat identities and crash-safe task queues directly inside `srx-kernel` `STRICT` SQLite atop `srx-pty`. |
| **Threats** | `tmux` formatting changes breaking scraping; native Rust ADE orchestrators absorbing YAML team topologies directly. |

### Strategic Takeaways

* **SO:** Preserve durable seat/role identities and crash-safe queues inside `srx-kernel` (`Run`, `Task`, `Dispatch`, `Mailbox`).
* **WO:** Eliminate `tmux` and Node.js dependencies by driving sessions natively through `srx-pty` (`<15 MB` base RSS).
* **ST:** Load `.srx/config.toml` strictly from committed `HEAD` with tighten-only monotonicity so untrusted YAML cannot weaken policy.
* **WT:** Never run parallel CLI workers on a shared host filesystem without CoW worktrees and OS sandboxes.

---

## Competitive Positioning and TCO

| Dimension | `OpenRig` (`v0.8.0`) | `AWS CAO` (`v2.6.0`) | `Sharbh` (`srxd` + `srx-pty`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Runtime Deps** | Node.js + Hono + `tmux` | Python + `uv` + `tmux` | Single native Rust binary | Zero external mux |
| **State Durability** | SQLite queues | In-memory / Python server | `STRICT` SQLite DAG | Crash-resilient IPC |
| **Isolation** | Host `tmux` shell | Host `tmux` shell | CoW worktree + `Cedar` sandbox | Fail-closed default |
| **Surfaces** | CLI + partial TUI | CLI + local web monitor | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Orchestrator** | Coordinate lead, builder, and reviewer seats cleanly. | Fragile `tmux` panes and manual conflict cleanup. | Low; YAML topologies map to `.srx/`. | Native `srx-pty` + CoW worktrees. |
| **SSH Operator** | Keep agent teams alive across dropped connections. | Must maintain Node.js, `npm`, and `tmux` versions. | Low; standard terminal workflow. | Single static `srxd` binary. |
| **Security Lead** | Prevent rogue YAML configs from expanding rights. | Shared host `tmux` panes hold ambient secrets. | Zero; fail-closed policy model. | Committed-`HEAD` configs + `Cedar`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue worker spoofs lead seat on local HTTP API. | Localhost daemon binding. | Authenticate every call via `SO_PEERCRED` + tokens. |
| **Tampering** | Untrusted branch modifies YAML rig definition. | Human checks out repo branch. | Load `.srx/config.toml` from committed `HEAD` only. |
| **Repudiation** | Disputed task delegation between seats. | SQLite message history logs. | Sign `Mailbox` entries inside `srx-audit.db`. |
| **Information Disclosure** | Worker reads secrets belonging to host or sibling seat. | Separate `tmux` sessions only. | OS namespaces + `srx-proxy --broker` secret isolation. |
| **Denial of Service** | Infinite delegation loop fills SQLite queue. | Manual operator stop via `rig`. | Hard depth, retry, and `srx-llm` budget caps. |
| **Elevation of Privilege** | Worker calls `MCP` rig tool to relax seat rules. | Team topology rules. | Tighten-only `Cedar` monotonicity per child seat. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`tmux` server crash drops active panes** | High | Medium | Active CLI turns interrupted | Seat health probe | `srxd` isolates PTYs with durable WAL replay. |
| **Two seats edit same checkout concurrently** | High | High | Overwritten files and broken git index | Git dirty error | Provision one CoW worktree per seat (`srx-vcs`). |
| **Untrusted YAML alters startup command** | Critical | Low | Arbitrary host command execution | Config trust diff | Fail-closed `.srx/` check against committed `HEAD`. |
| **`npm` dependency compromised upstream** | High | Low | Supply-chain code execution | Audit scanner | Zero Node.js/npm runtime in pure-Rust `srxd`. |
| **Stuck worker blocks reviewer queue** | Medium | Medium | Pipeline stalls indefinitely | Task TTL watchdog | Reap/retry seat automatically via `srxd` Broker. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo orchestrators and SSH terminal operators running persistent teams of unmodified `Claude Code`, `Codex`, and `Pi` CLIs. |
| **Positioning & Messaging** | `Apache-2.0` TypeScript orchestrator (`v0.8.1`, `9,148` stars) turning `tmux` sessions into YAML-defined seats backed by Hono, SQLite queues, and embedded `MCP`. |
| **Distribution & Acquisition Channels** | GitHub (`mvschwarz/openrig`), `openrig.dev`, npm `rig` CLI installs, and shareable YAML rig topology skill templates. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source CLI and local Hono daemon; commercial services or hosted tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers install `rig` via npm, check in a YAML lead/developer/reviewer topology, and keep `tmux` agent queues surviving SSH disconnects. |
| **Ecosystem, Partnerships & Moats** | Agent-neutral `tmux` wrapping of unmodified upstream CLIs plus crash-safe SQLite work queues drive fast viral adoption among terminal users. |
| **Retention, Expansion & Risks** | Fragile `tmux` scraping, Node.js/npm prerequisite, ambient host permissions without CoW worktrees or `Cedar`, and `Unmeasured` daemon RSS/recovery latency limit scale. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target SSH operators hit by `tmux` server drops, concurrent checkout edit collisions, or unverified YAML configs running unsandboxed on host shells.
* **Migration and proof-of-value:** Map YAML seat topologies to committed-`HEAD` `.srx/config.toml` and `srx-kernel` `STRICT` SQLite DAG tables (`Run`, `Task`, `Dispatch`, `Mailbox`) over `<15 MB` `srx-pty`, `srx-vcs` CoW worktrees, and `srx-proxy --broker` (`ADR-0001`).
* **Counter-messaging:** Keep durable named seats and crash-resilient queues across all six surfaces in one static `MIT` Rust binary with zero `tmux` or Node.js dependencies.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenRig Effective Today

* Strong adoption (`9,136` stars, `v0.8.0`) validating structured YAML lead-and-worker topologies.
* Separates durable seat identities and SQLite work queues from transient CLI processes.
* Keeps unmodified `Claude Code`, `Codex`, and `Pi` sessions alive across SSH disconnects via `tmux`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-pty` daemon:** Replaces `tmux` and Hono with persistent Unix PTY/ConPTY sessions (`<15 MB` base RSS) and structured `OSC 133`/`7501` status (`ADR-0001`).
* **Fail-closed repo manifests:** Loads `.srx/config.toml` strictly from committed `HEAD` with tighten-only monotonicity so untrusted YAML cannot weaken security.
* **Typed `srx-kernel` DAG and six surfaces:** Tracks `Run`, `Task`, `Dispatch`, and `Mailbox` messages in `STRICT` SQLite tables across macOS, Linux, Windows, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling multi-agent lifecycle state to external `tmux` text buffers.
* Letting unverified repository config files grant ambient agent execution permissions.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenRig.

---

## Primary Sources

* [mvschwarz/openrig GitHub repository](https://github.com/mvschwarz/openrig)
* [OpenRig Releases (`v0.8.0`)](https://github.com/mvschwarz/openrig/releases)
* [OpenRig Website](https://openrig.dev/)

---

## Cross-References

* [tmux-mux Cluster Dossier](../tmux-mux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
