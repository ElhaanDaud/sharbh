# LongHorizon-Harness

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [AMAP-ML/LongHorizon-Harness](https://github.com/AMAP-ML/LongHorizon-Harness)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** long-running computer-use and CLI orchestration harness implementing the **Manage-Execute-Audit (MEA)** loop with `AgentAdapter`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LongHorizon-Harness** (`AMAP-ML/LongHorizon-Harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AMAP-ML/LongHorizon-Harness` | SPDX `MIT` | release `v0.1.8` | stars `1,936` | pushed `2026-12-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Runs multi-hour workflows across CLI tools and desktop environments via `AgentAdapter`. |
| **TUI** | None | No interactive terminal multiplexer dashboard ships upstream. |
| **Desktop GUI** | Partial | Drives target desktop apps through computer-use automation; no native IDE shell. |
| **IDE** | None | No IDE extension ships upstream. |
| **Web** | None | No hosted web dashboard ships upstream. |
| **Mobile** | None | No native mobile app or approval surface. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Externalized task-state ledger:** Persists verified progress outside the executor's context window so restarts resume strictly from audited checkpoints.
* **`AgentAdapter` runtime wrapper:** Wraps existing agents (`Claude Code`, `Codex CLI`, `OpenClaw`) without modifying their inner tool loops.
* **Three-role MEA split:** Separates **Manager** (plans next bounded subtask), **Fresh-Context Executor** (clean slate per subtask), and **Read-Only Auditor** (verifies actual system state).

---

## Core Concepts & Technical Mechanisms

LongHorizon-Harness (`AMAP-ML/LongHorizon-Harness`, August 2026 paper by Alibaba AMAP-ML) reformulates long-running agent runs as externalized task-state management using a **Manage-Execute-Audit (MEA)** loop.

* **Anti-context-rot design:** Targets compounding errors, goal drift, token bloat, and false self-assessments inside continuous single-window sessions.
* **Manager role:** Holds structural `task_state` *outside* executor context, inspects verified facts, and dispatches one bounded `subtask` at a time.
* **Fresh-Context Executor:** Spawns a clean-slate context window per `subtask`, stripping historical noise and hallucinated `progress` markers.
* **Read-Only Auditor:** Inspects actual files, `CLI` output, and desktop `UI` state after execution—refusing to trust executor self-reports.
* **Verified-only ledger commits:** Updates external `task_state` *exclusively* with facts independently verified by the `Auditor` role.
* **`AgentAdapter` interoperability:** Wraps `Claude Code`, `Codex CLI`, and `OpenClaw` unmodified beneath the same `MEA` loop.
* **Recoverable verified checkpoints:** Rolls back or resumes interrupted multi-hour runs cleanly from the last verified `checkpoint` record.
* **Cross-app computer use:** Combines desktop `GUI` automation and `CLI` workflows inside one checkpointed `Python` harness.
* **Prompt-only auditor boundary:** Upstream isolates the `Auditor` via prompt/role rules rather than Linux `mount` namespaces or `srx-oracle` holdout isolation (`ADR-0007`).
* **Python harness overhead:** Relies on `Python` scripting without a compiled pure-Rust `srx-kernel`, `INV-GUI-10` modal pause, `LoopThrashGuard`, or six-surface operator supervision.

```mermaid
flowchart LR
    Ledger["External Verified Task-State Ledger"] --> Mgr["Manager (Plans Next Bounded Subtask)"]
    Mgr --> Exec["Fresh-Context Executor (AgentAdapter)"]
    Exec --> Env["Workspace / CLI / Desktop State"]
    Env --> Audit["Read-Only Auditor (Checks Real State)"]
    Audit -- "Verified Facts Only" --> Ledger
    Sharbh["Sharbh srx-kernel + Blind srx-oracle Namespace"] -.supersedes in pure Rust.-> Ledger
```

---

## Release Notes and Feature Evolution

* **`v0.1.8` (verified `2026-12-20`, `1,936` stars):** Active `MIT` releases following the August 2026 research release (*"LongHorizon-Harness: Advancing Long-Horizon Agents for Real-World Tasks"*).
* **`AgentAdapter` expansion:** Added wrappers for `Claude Code`, `Codex CLI`, and `OpenClaw` beneath the MEA loop.
* **Benchmark publication:** Upstream paper reported gains on `WeaveBench`, `Terminal-Bench 2.1`, and `OSWorld 2.0` (`Unmeasured` independently inside Sharbh).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Manager state ledger | External file | Stores verified facts outside executor | `srx-kernel.db` + `CAS` `HolisticCheckpoint` |
| Fresh-context reset | Per subtask | Discards executor history after each step | `srx handoff` + visible `Handoff` dividers |
| Read-only Auditor | Role config | Verifies real FS/UI state post-subtask | Blind `srx-oracle` in separate mount namespace |
| `AgentAdapter` | Plugin | Wraps `Claude Code`, `Codex CLI`, `OpenClaw` | `srx-agent` + optional `ACP` `Interop` |
| Checkpoint resume | Recovery | Restarts from last verified ledger entry | Two-phase `HolisticCheckpoint` + `LoopThrashGuard` |
| GUI action driver | Computer use | Drives desktop apps without modal guard | `srx-computer` (`INV-GUI-10` modal pause) |

---

## Developer Workflow Analysis

1. **Subtask dispatch:** Manager reads the external verified ledger and emits one bounded subtask specification.
2. **Clean-slate execution:** Fresh-Context Executor runs through `AgentAdapter` (CLI or desktop GUI) with zero stale conversation carry-over.
3. **Independent audit:** Read-Only Auditor inspects real filesystem, CLI, or desktop state directly and records only verified facts back into the ledger.
4. **Sharbh upgrade:** Replaces Python prompt-only separation with deterministic `CAS` snapshots, `LoopThrashGuard`, OS-namespace-isolated `srx-oracle`, and `INV-GUI-10` guarded `srx-computer`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,936` GitHub stars on `AMAP-ML/LongHorizon-Harness`, release `v0.1.8`, pushed `2026-12-01`, SPDX `MIT`.
* **Upstream-reported benchmark gains (August 2026 paper, `Unmeasured` independently in Sharbh):**
  * `WeaveBench` (Qwen 3.7-Plus): reported `51.8%` -> `80.7%`.
  * `Terminal-Bench 2.1`: reported `69.7%` -> `77.2%` with lower token consumption.
  * `OSWorld 2.0`: reported `3x` binary completion lift on desktop computer-use tasks.
* **Sharbh comparison:** Pure-Rust `srx-kernel` + `srx-oracle` overhead versus Python harness remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Prompt-only auditor boundary (pain point):** Because the Auditor lacks a separate OS mount namespace or blind holdout isolation, an executor can accidentally leak misleading state files inside the shared workspace.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `AMAP-ML/LongHorizon-Harness` `v0.1.8` as of `2026-12-20`; watch unconstrained computer-use GUI actions on host desktops.
* **Unprotected GUI input (pain point):** Lacks `INV-GUI-10` anti-self-click guards and stateful chord blocklists preventing agents from clicking `Cedar` approval modals.
* **Limited supervision UX (pain point):** No native TUI, Desktop GUI, mobile approval, or live diff review surfaces for multi-hour runs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` MEA architecture (`Manager` / `Fresh-Context Executor` / `Read-Only Auditor`); strong upstream benchmark results (`WeaveBench`, `Terminal-Bench 2.1`, `OSWorld 2.0`); `AgentAdapter` reuse across existing CLIs. |
| **Weaknesses** | Python scripting overhead; prompt-only auditor isolation (no OS mount namespace); lacks `INV-GUI-10` GUI approval-modal safety guard; no multi-surface supervision UI. |
| **Opportunities** | Pure-Rust `srx-kernel` + `srx handoff` + blind `srx-oracle` + `srx-computer` (`INV-GUI-10`) hardens the MEA pattern with real OS boundaries and six-surface operator control. |
| **Threats** | Native ADE orchestrators absorbing fresh-context checkpointing directly; computer-use safety incidents if approval dialogs stay clickable. |

### Strategic Takeaways

* **SO:** Mirror the MEA discipline natively via `srx handoff` fresh-context resets, `CAS` checkpoints, and blind `srx-oracle` auditing.
* **WO:** Enforce auditor independence at the OS level using separate Linux mount / K8s namespaces and cryptographic receipts instead of prompt instructions.
* **ST:** Guard every GUI action through `srx-computer` (`v0.4.0`) with `INV-GUI-10` approval-modal pause and destructive chord blocks.
* **WT:** Never trust executor self-reports to advance task-state ledgers.

---

## Competitive Positioning and TCO

| Dimension | `LongHorizon-Harness` (`v0.1.8`) | `Cua` (`v0.42.0`) | `srx-kernel` + `srx-oracle` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API | `MIT` (`$0`) + optional Cloud | `MIT` (`$0`) | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Python harness | Multi-GB GUI VMs | `<50 MB` `srxd` + lazy worker | Pure-Rust zero-Python core |
| **Offline / Air-Gap** | Needs local model/CLI | Local `Lume` VMs | Fully offline | `AirgapLocal` default |
| **Extensibility** | `AgentAdapter` | `MCP` + 4 SDKs | `Task DAG IR` + `ACP` | 6-surface supervision |
| **Auditor Isolation** | Prompt-only role split | VM boundary | OS mount / K8s namespace | Cryptographic blind holdout |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Autonomous Factory Lead** | Run multi-hour coding jobs without context rot or drift. | Single continuous sessions hallucinate completion. | Low; MEA mental model maps to `srx-kernel`. | Deterministic `srx handoff` + `LoopThrashGuard` + `srx-oracle`. |
| **Security Engineer** | Stop GUI agents from clicking security dialogs themselves. | Raw computer-use input lacks modal guards. | Low; enforce at input driver layer. | `srx-computer` `INV-GUI-10` pause + chord blocklist. |
| **Team Operator** | Monitor and approve long-horizon tasks across devices. | CLI-only logs force laptop babysitting. | Low; native daemon RPC across surfaces. | Live steering on CLI, TUI, Desktop, Web, Mobile, Tablet, TV. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Executor writes fake success artifact tricking Auditor. | Read-only Auditor inspects real FS/UI state. | Shared namespace lets hostile executor plant fakes. |
| **Tampering** | Executor edits external ledger directly. | Manager writes ledger only post-audit. | Enforce OS permission/mount separation (`srx-oracle`). |
| **Repudiation** | Multi-hour run corrupts state with no signed proof. | Checkpointed task-state files. | Record immutable receipts in `srx-audit.db`. |
| **Information Disclosure** | Desktop screenshots capture secrets across open windows. | Scoped subtask execution. | Redact/isolate workspaces via `srx-sandbox` or VMs. |
| **Denial of Service** | Stalled subtask loops infinitely draining API budget. | Bounded subtasks and fresh contexts. | Add `LoopThrashGuard` + 5-breaker SQLite caps. |
| **Elevation of Privilege** | GUI agent clicks OS/ADE approval prompt itself. | Manual human oversight. | Enforce `INV-GUI-10` anti-self-click modal pause. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Executor spoofs audit check file** | High | Medium | False `done` state corrupts downstream steps | Blind `srx-oracle` namespace | Isolate holdout checks in separate mount namespace. |
| **GUI agent clicks approval modal** | Critical | Medium | Unapproved irreversible action | `INV-GUI-10` input interceptor | Pause computer-use loop on any `Cedar` modal. |
| **Context thrash across failing subtasks** | Medium | High | High token spend, zero progress | `LoopThrashGuard` counter | Escalate to human operator after breaker trips. |
| **Interrupted 3-hour run loses state** | Medium | Medium | Re-running completed work | Checkpoint manifest check | Resume from last `CAS`-verified `HolisticCheckpoint`. |
| **Unverified upstream benchmark assumption** | Low | Medium | Mis-sized expectations | Local eval check | Re-benchmark on Sharbh workloads before citing gains. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Autonomous factory leads and agent harness researchers running multi-hour CLI and desktop computer-use jobs across existing coding agents. |
| **Positioning & Messaging** | Alibaba AMAP-ML positions LongHorizon-Harness (`v0.1.8`) around the Manage-Execute-Audit (`MEA`) loop to eliminate context rot, goal drift, and false executor self-reports. |
| **Distribution & Acquisition Channels** | Acquires adopters via GitHub (`AMAP-ML/LongHorizon-Harness`, `1,936` stars), the August 2026 research paper, and upstream `WeaveBench`, `Terminal-Bench 2.1`, and `OSWorld 2.0` claims. |
| **Pricing, Packaging & Monetization** | Ships at `$0` open-source (`MIT`) with BYO agent subscriptions or API keys; commercial services or managed hosting remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Operator wraps `Claude Code`, `Codex CLI`, or `OpenClaw` unmodified via `AgentAdapter`, externalizes `task_state` into checkpoints, and lets the Read-Only Auditor gate progress. |
| **Ecosystem, Partnerships & Moats** | Drop-in `AgentAdapter` compatibility across leading CLI agents plus verified-only checkpointing drives rapid experimentation without rewriting inner tool loops. |
| **Retention, Expansion & Risks** | Prompt-only Auditor isolation lets executors plant fake files in shared workspaces, GUI automation lacks `INV-GUI-10` modal pause guards, and CLI-only logs limit supervision (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Displace LongHorizon-Harness when multi-hour Python runs face workspace audit spoofing, GUI agents self-click security modals, or operators refuse CLI-only babysitting.
* Migrate `MEA` subtasks into `srx-kernel` `CAS` `HolisticCheckpoint` tasks with `srx handoff` resets and blind OS-namespace `srx-oracle` auditing. Add `LoopThrashGuard`, `INV-GUI-10` `srx-computer` guards, and optional `ACP` `Interop`.
* Counter prompt-only role separation with real Linux mount and K8s namespaces, cryptographic `srx-audit.db` receipts (`ADR-0007`), and live steering across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

---

## How Sharbh Surpasses or Uses This

### What Makes LongHorizon-Harness Effective Today

* Clean `MIT` **Manage-Execute-Audit (MEA)** architecture (`1,936` stars) pairing fresh-context resets, independent auditing, and verified checkpoints across both CLI and desktop GUI tasks via `AgentAdapter`.

### How Sharbh Outperforms or Uses It

* **Kernel checkpoints + `srx handoff`:** Resets context deterministically via `CAS` snapshots, visible `Handoff` dividers, and `LoopThrashGuard`—zero Python overhead.
* **Blind `srx-oracle` auditing:** Moves Auditor independence from prompts into separate Linux mount / K8s namespaces with cryptographic receipts.
* **Safe `srx-computer` (`v0.4.0`):** Enforces `INV-GUI-10` approval-modal pause, destructive chord blocks, and signed helper manifests.
* **Six-surface operator control:** Steer and approve long-horizon runs from CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Prompt-only auditor separation without OS namespace enforcement.
* Unrestricted computer-use input capable of clicking security or approval dialogs.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from LongHorizon-Harness.

---

## Primary Sources

* [AMAP-ML/LongHorizon-Harness GitHub repository](https://github.com/AMAP-ML/LongHorizon-Harness)
* [LongHorizon-Harness Releases (`v0.1.8`)](https://github.com/AMAP-ML/LongHorizon-Harness/releases)
* [LongHorizon-Harness Paper & Documentation](https://github.com/AMAP-ML/LongHorizon-Harness/blob/main/README.md)

---

## Cross-References

* [Cua Dossier](../cua/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
