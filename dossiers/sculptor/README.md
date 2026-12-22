# Sculptor

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [imbue-ai/sculptor](https://github.com/imbue-ai/sculptor)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Electron** (**TypeScript / React** frontend), **Python** backend (~`56.7%`), **Git worktrees**, cached **Docker** dev containers
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`sculptor`** (`imbue-ai/sculptor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `imbue-ai/sculptor` | SPDX `MIT` | release `sculptor-v0.50.0` | stars `289` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop workspace only; no standalone multiplexer CLI exists. |
| **TUI** | None | No SSH or headless terminal UI ships upstream. |
| **Desktop GUI** | Native (Electron) | Electron app targeting macOS Apple Silicon and Linux. |
| **IDE** | Partial | Embedded terminal, diff view, and Pairing Mode syncing into external IDEs. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cached dev containers:** Reuses pre-cached Docker images per workspace to skip repeated `pip install` or `npm install` runs.
* **Structured harness streaming:** Attaches to `Claude Code` and `Pi` as structured streams instead of blind PTY scraping.
* **Pairing Mode:** Mirrors live edits from an agent workspace into a local IDE for human review and direct takeover.
* **Crash recovery logs:** Persists structured control logs to restore active agent states after desktop restarts.

---

## Core Concepts & Technical Mechanisms

Sculptor (`imbue-ai/sculptor`, `289` stars) is an `MIT` Electron and Python desktop ADE from Imbue for running parallel coding agents (`Claude Code`, `Pi`) inside isolated Git worktrees or pre-cached Docker dev containers.

* **Parallel isolated workspaces:** Maps each task to an isolated Git worktree or optional Docker dev container to avoid file collisions.
* **Cached Docker dev containers:** Shortens container startup by caching dependency layers (`pip install`, `npm install`) across runs.
* **Structured harness streaming:** Reads typed plans, context meters, and tool calls directly from `Claude Code` and `Pi` streams.
* **Session crash recovery:** Replays structured control logs to restore active sessions after desktop UI crashes.
* **Pairing Mode IDE sync:** Syncs live agent edits into an external developer IDE for quick review and manual takeover.
* **Cross-OS desktop focus:** Ships signed builds for macOS Apple Silicon and Linux only.
* **Electron + Python footprint:** Bundled Chromium plus a ~`56.7%` Python backend raises idle RSS and cold-start latency sharply.
* **Docker isolation dependency:** Worktrees alone provide zero kernel syscall bounds; hard isolation requires running Docker Engine.
* **Missing Windows and remote surfaces:** Omits Windows, SSH TUI, Web (`wasm32`), Mobile, Tablet, and TV clients.
* **No formal proof plane:** Wraps external CLIs without `Cedar` policies, `ChangeId` stacked diffs, blind `srx-oracle` checks, or P2P collaboration.

```mermaid
flowchart LR
    UI["Sculptor Desktop (Electron / React / TypeScript)"] --> Py["Python Backend (~56.7% / Control Logs)"]
    Py --> Stream["Structured Streams (Claude Code / Pi)"]
    Py --> WT["Git Worktree or Cached Docker Container"]
    WT --> Pair["Pairing Mode (Sync to External IDE)"]
    Sharbh["Sharbh srxd (under 15 MB Rust + CoW + Seatbelt/Landlock + srx-editor)"] -.supersedes.-> Py
```

---

## Release Notes and Feature Evolution

* **`sculptor-v0.50.0` (verified `2026-12-20`, `289` stars):** Active `MIT` release pushed `2026-12-19` with cached dev containers, Pairing Mode, and crash recovery.
* **Architecture stability:** Maintains Electron + React frontend atop the Python orchestration backend.
* **Narrow target agents:** Focuses primarily on structured streaming integration for `Claude Code` and `Pi`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Git worktrees | Isolation | Per-task branch checkout | Zero-copy CoW worktrees (`srx-vcs`) |
| Cached dev containers | Sandbox | Pre-cached Docker images | Zero-Docker OS sandbox + opt microVM |
| Structured harness stream | IPC | Typed context/plan/tool events | Native `ACP v2` + `srx-proto` |
| Pairing Mode | UX | Syncs edits to external IDE | Native `srx-editor` (`ropey` + `LSP`) |
| Control logs | Recovery | Restores state post-crash | Crash-isolated `srxd` WAL journal |
| Context meters | Telemetry | Live window fill readout | Built-in `srx-llm` budget HUD |

---

## Developer Workflow Analysis

1. **Workspace creation:** Developer assigns a task inside Electron; Sculptor spins up a Git worktree or cached Docker container.
2. **Structured run:** Python backend streams plans, tool calls, and context meters from `Claude Code` or `Pi`.
3. **Pairing review:** Developer switches to Pairing Mode to inspect or finish edits inside an external IDE.
4. **Sharbh upgrade:** `<15 MB` `srxd` replaces Electron and Python, enforces zero-Docker `Seatbelt`/`Landlock`/`WASI 0.3` sandboxes, and unifies `srx-editor` + `ChangeId` stacked diffs across all six surfaces (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `289` GitHub stars on `imbue-ai/sculptor`, release `sculptor-v0.50.0`, pushed `2026-12-19`, SPDX `MIT`.
* **Backend share:** Python accounts for roughly `56.7%` of the repository.
* **Desktop + Docker RSS:** Combined Electron, Python, and container RAM overhead remains `Unmeasured`.
* **Container boot time:** Warm cached dev-container startup latency remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Structured stream hygiene:** Avoiding blind PTY scraping reduces control-sequence parsing ambiguities.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `imbue-ai/sculptor` `sculptor-v0.50.0` as of `2026-12-20`.
* **Docker setup friction (pain point):** Developers must install and run Docker Engine for hard syscall isolation beyond plain worktrees.
* **Heavy Electron + Python weight (pain point):** High idle RAM and multi-process startup lag versus a native Rust daemon.
* **Platform gaps (pain point):** Omits Windows, SSH TUI, Web, Mobile, Tablet, and TV entirely.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` license (`sculptor-v0.50.0`); cached dev containers skip slow installs; structured harness streaming avoids PTY scraping; Pairing Mode bridges external IDEs; crash recovery logs. |
| **Weaknesses** | Small adoption (`289` stars); heavy Electron + ~`56.7%` Python stack; requires Docker for hard isolation; lacks Windows, TUI, Web, Mobile, Tablet, TV, `Cedar`, and `srx-oracle`. |
| **Opportunities** | Keeping structured harness streams, crash recovery, and instant CoW dependency caches inside `<15 MB` pure Rust with zero Docker requirement. |
| **Threats** | High Electron/Python maintenance cost; pure-Rust ADEs removing both Docker overhead and external IDE sync bridges. |

### Strategic Takeaways

* **SO:** Preserve structured event streaming and crash-safe WAL recovery inside `srxd` (`<15 MB` base RSS).
* **WO:** Replace Docker-only isolation defaults with native `Seatbelt`/`Landlock`/`WASI 0.3` plus CoW dependency clones (`srx-vcs`).
* **ST:** Embed `srx-editor` (`ropey` + `ChangeId` stacked diffs) natively so no external Pairing Mode sync bridge is required.
* **WT:** Never bundle Electron and Python backends simply to orchestrate parallel agent worktrees.

---

## Competitive Positioning and TCO

| Dimension | `Sculptor` (`v0.50.0`) | `Parallel Code` (`v6.0.1`) | `Sharbh` (`srxd` + `srx-editor`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Electron + Python (~`56.7%`) | Electron + SolidJS | `<15 MB` `srxd` + native UI | Minimal local RSS |
| **Offline / Air-Gap** | Local + Docker daemon | Local worktrees | Full `AirgapLocal` default | Zero Docker required |
| **Hard Isolation** | Optional Docker container | None (host worktrees) | `Seatbelt`/`Landlock`/`Cedar` | Fail-closed default |
| **Surfaces** | Desktop (macOS/Linux) | Desktop (macOS/Linux) | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ML / Systems Dev** | Run agents in pre-cached isolated workspaces. | Heavy Electron + Docker daemon RAM. | Low; standard Git worktrees. | Zero-Docker CoW + OS sandboxes. |
| **IDE-Loyal Engineer** | Inspect and take over live agent edits quickly. | Pairing Mode sync bridge overhead. | Low; Git/`LSP` compatible. | Built-in `srx-editor` + diffs. |
| **Windows / SSH Dev** | Run parallel agent orchestration anywhere. | macOS Apple Silicon & Linux only. | Zero; cross-OS Rust core. | Six-surface parity on all OSes. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue container process impersonates stream host. | Local Python IPC boundary. | `SO_PEERCRED` + signed `ACP v2` channels. |
| **Tampering** | Poisoned cached image alters subsequent builds. | Docker layer cache reuse. | Digest-pin images; prefer local CoW caches. |
| **Repudiation** | Disputed edit during Pairing Mode handoff. | Control logs capture harness turns. | Sign human + agent edits in `srx-audit.db`. |
| **Information Disclosure** | Host mounts expose credentials inside container. | Container path scoping. | Zero raw keys; `srx-proxy --broker` egress. |
| **Denial of Service** | Cached Docker layers fill workstation SSD. | Manual Docker prune. | `srxd` Broker disk quotas and TTL cleanup. |
| **Elevation of Privilege** | Unsandboxed worktree mode runs destructive shell. | Optional Docker container only. | Default-deny `Seatbelt`/`Landlock` + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Docker daemon stopped or missing** | Medium | High | Hard isolation unavailable | Preflight error | Native OS sandbox default needs zero Docker. |
| **Pairing Mode sync conflicts with IDE** | Medium | Medium | Overwritten local edits | File watcher error | Native `srx-editor` directly in CoW worktree. |
| **Electron crash drops live window** | Low | Medium | UI reset mid-run | Process exit | Structured `srxd` WAL restores view cleanly. |
| **Stale cached container drifts deps** | Low | Medium | Flaky test failures | Test failure | Reproducible CoW lockfile checks. |
| **Windows developer blocked completely** | Medium | High | Platform unavailable | Missing binary | Cross-OS pure-Rust `srx` builds. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS Apple Silicon and Linux engineers running parallel `Claude Code` and `Pi` sessions inside isolated workspaces (`289` stars). |
| **Positioning & Messaging** | Desktop orchestrator combining Git worktrees, cached Docker dev containers, structured agent streaming, and `Pairing Mode` external IDE sync. |
| **Distribution & Acquisition Channels** | Open-source GitHub distribution (`imbue-ai/sculptor`, release `sculptor-v0.50.0`), Imbue website (`imbue.com`), and signed desktop binaries. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` license (`$0` software cost plus user API fees); commercial enterprise plans, ARR, and customer counts are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led download activates cached Docker containers to skip `pip install` or `npm install` wait times and mirrors edits via `Pairing Mode`. |
| **Ecosystem, Partnerships & Moats** | Built by Imbue with first-party structured harness adapters for `Claude Code` and `Pi` plus crash-recovery control logs. |
| **Retention, Expansion & Risks** | Niche adoption (`289` stars), Electron plus ~`56.7%` Python RAM weight, Docker dependency, and zero Windows, TUI, Web, or Mobile support limit expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Capture macOS, Linux, Windows, and SSH engineers stalled by Sculptor's Electron plus Python (`~56.7%`) footprint, Docker Engine requirement, and desktop-only reach.
* **Migration and proof-of-value motion:** Import existing Git worktrees into `<15 MB` `srxd` (`ADR-0001`), activate `srx-vcs` CoW worktrees, `ADR-0007` `Seatbelt`/`Landlock`/`Cedar` sandboxes, `srx-editor`, and `ChangeId` stacked diffs.
* **Counter-messaging:** Native `MIT` six-surface parity, zero-Docker OS sandboxes, and blind `srx-oracle` checks remove Electron lag and external `Pairing Mode` bridges.

---

## How Sharbh Surpasses or Uses This

### What Makes Sculptor Effective Today

* Combines cached dev-container isolation with parallel Git worktrees inside one desktop app (`289` stars, `MIT`).
* Uses structured harness streams (`Claude Code`, `Pi`) for clean context meters, plan views, and crash recovery.
* Ships Pairing Mode for quick handoffs into external IDEs.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Low-RSS native Rust runtime (`srxd` + `srx-pty`):** Keeps base idle memory under `15 MB` without Electron or Python (~`56.7%`) overhead (`ADR-0001`).
* **Zero-Docker default isolation:** Enforces `Seatbelt`, `Landlock`, `seccompiler`, and `WASI 0.3` sandboxes natively ahead of optional microVM escalation (`ADR-0007`).
* **Built-in editor and six surfaces:** Pairs `srx-editor` (`ropey`), `ChangeId` stacked diffs, and blind `srx-oracle` checks across CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron memory footprint paired with a multi-process Python orchestration backend.
* Optional Docker dependency for process isolation where native OS sandboxes suffice.
* Desktop-only reach omitting Windows, SSH TUI, Web, Mobile, Tablet, and TV.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Sculptor.

---

## Primary Sources

* [imbue-ai/sculptor GitHub repository](https://github.com/imbue-ai/sculptor)
* [Sculptor Releases (`sculptor-v0.50.0`)](https://github.com/imbue-ai/sculptor/releases)
* [Imbue Website](https://imbue.com/)

---

## Cross-References

* [Container Use Dossier](../container-use/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Pi Dossier](../pi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
