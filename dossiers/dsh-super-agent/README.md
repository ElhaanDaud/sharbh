# dsh-super-agent

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [vicfei/dsh-super-agent](https://github.com/vicfei/dsh-super-agent)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** orchestrator, **SQLite** (`better-sqlite3`) single-writer state, per-ticket **Git worktrees**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`dsh-super-agent`** (`vicfei/dsh-super-agent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vicfei/dsh-super-agent` | SPDX `MIT` | release `v2.0.1` | stars `35` | pushed `2026-12-09` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs the orchestrator daemon, admission checks, and CLI worker dispatch loops. |
| **TUI** | None | No interactive terminal dashboard ships upstream. |
| **Desktop GUI** | None | No native desktop workspace exists. |
| **IDE** | None | No editor or LSP client exists. |
| **Web** | None | No native web UI exists; status reports return to issue or chat threads. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shadow trust ladder:** Advances autonomous admission across three modes: `off`, `observe` (default), and `auto`.
* **Immutable host admission tables:** Evaluates incoming events against static SQLite tables that untrusted tickets cannot edit.
* **Event-source lineage:** Models GitHub and Feishu-style proactive repo event triggers with attention budgets (aligned with the DeepSeek `dsh-superagent-prototype` pattern).
* **Hard-timeout workers:** Dispatches external CLI agents inside per-ticket Git worktrees with explicit execution timeouts.

---

## Core Concepts & Technical Mechanisms

`dsh-super-agent` (`vicfei/dsh-super-agent`) is an `MIT` TypeScript proactive agent orchestrator (`35` stars) built around immutable host-enforced admission tables, a three-stage `off`/`observe`/`auto` shadow trust ladder, and single-writer SQLite (`better-sqlite3`) state.

* **Host-enforced admission:** Routes incoming issues, comments, and webhooks through immutable host admission tables prior to launching any agent.
* **Privilege separation:** Prevents untrusted external issues, comments, or webhooks from modifying their own admission rules or scopes.
* **Three-stage trust ladder:** Steps automation explicitly through `off`, `observe`, and `auto` modes.
* **`off` mode:** Ignores inferred proactive tasks and accepts explicit direct human commands only.
* **`observe` default mode:** Evaluates events and records shadow "would accept" decisions without editing repository files.
* **`auto` mode:** Permits admitted events to spawn worker runs only after operators validate precision during `observe`.
* **Executor-agnostic workers:** Launches external CLI agents inside per-ticket Git worktrees bounded by hard timeouts.
* **Single-writer SQLite state:** Uses `better-sqlite3` transactions to serialize admission verdicts and audit history cleanly.
* **Static table limits:** Simple SQL admission rows lack a typed policy language like `Cedar` for rich principal/resource/taint rules.
* **Worktree-only boundary:** Git worktrees separate branches without confining host files or network egress via OS sandboxes.

```mermaid
flowchart LR
    Evt["External Event (Issue / Comment / Webhook)"] --> Adm["Immutable Host Admission Table (SQLite)"]
    Adm --> Mode["Trust Ladder: off / observe (default) / auto"]
    Mode -->|observe| Log["Shadow 'would accept' Audit Log"]
    Mode -->|auto| WT["Per-Ticket Git Worktree Worker (Hard Timeout)"]
    Sharbh["Sharbh srx-orchestrate (Cedar Admission + CoW + srx-sandbox + 6 Surfaces)"] -.supersedes.-> Adm
```

---

## Release Notes and Feature Evolution

* **`v2.0.1` (verified `2026-12-20`, `35` stars):** Active `MIT` release pushed `2026-12-09` implementing `off`/`observe`/`auto` shadow gating and SQLite admission logs.
* **Architecture lineage:** Echoes proactive attention-budgeted repository orchestration patterns popularized by `deepseek-ai/dsh-superagent-prototype`.
* **Focused scope:** Stays headless CLI-first with reports returned directly to issue/chat threads.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Mode | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `off` | Trust ladder | Direct human commands only | `srx-orchestrate` manual mode |
| `observe` | Trust ladder | Default; logs "would accept" only | Default shadow mode in `srxd` |
| `auto` | Trust ladder | Runs admitted events automatically | Human-promoted `Cedar` grant |
| Admission table | SQLite | Immutable host event rules | Typed `Cedar` admission policy |
| Per-ticket worktree | Isolation | Git branch + hard timeout | CoW worktree + `srx-sandbox` |
| `better-sqlite3` | Persistence | Single-writer local transaction log | Pure-Rust `STRICT` SQLite + `DSSE` |

---

## Developer Workflow Analysis

1. **Install and connect:** Operator deploys the TypeScript daemon with event hooks wired to repo issues or chat webhooks.
2. **Shadow evaluation (`observe`):** Host logs "would accept" verdicts against immutable admission tables while making zero repo edits.
3. **Promote to `auto`:** Once precision holds up, operator flips admission rules to `auto`, dispatching timed CLI workers in per-ticket worktrees.
4. **Sharbh upgrade:** `srx-policy` replaces static SQL tables with pure-Rust `Cedar` rules, `srx-orchestrate` ships `off`/`observe`/`auto` natively, and operators review shadow queues across CLI, TUI, Desktop, Web, Mobile, and Tablet (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `35` GitHub stars on `vicfei/dsh-super-agent`, release `v2.0.1`, pushed `2026-12-09`, SPDX `MIT`.
* **Admission latency:** Exact SQLite evaluation time per webhook burst remains `Unmeasured`.
* **False-positive rate in `observe`:** Production precision metrics across public repos remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong privilege separation idea:** Keeping admission tables immutable and outside untrusted issue bodies blunts naive webhook prompt injection.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `vicfei/dsh-super-agent` `v2.0.1` as of `2026-12-20`.
* **No OS sandbox layer (pain point):** Per-ticket Git worktrees stop branch clashes only; they do not block host secret reads or outbound network leaks.
* **C++ native addon risk (pain point):** `better-sqlite3` introduces Node.js native build and ABI friction across OS upgrades.
* **Headless-only visibility (pain point):** Operators lack TUI, Desktop, Web, or Mobile queues to inspect shadow decisions and approve promotions.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` design (`v2.0.1`); separates untrusted event text from immutable host admission tables; safe `off` -> `observe` -> `auto` shadow rollout; hard worker timeouts. |
| **Weaknesses** | Small adoption (`35` stars); Node.js + `better-sqlite3` native addon churn; static SQL tables lack `Cedar` expressiveness; worktree-only (no OS sandbox); headless-only UX. |
| **Opportunities** | Adopting `off`/`observe`/`auto` shadow admission directly inside `srx-orchestrate` atop pure-Rust `Cedar` policies and multi-surface approval queues. |
| **Threats** | Prompt-injection payloads bypassing coarse static rules and executing inside unsandboxed per-ticket worktrees. |

### Strategic Takeaways

* **SO:** Ship `off`, `observe` (default), and `auto` trust modes natively inside `srx-orchestrate` backed by `Cedar` admission policies.
* **WO:** Expose shadow "would accept" receipts inside CLI, TUI, Desktop, Web, Mobile, and Tablet so humans calibrate precision safely.
* **ST:** Isolate every admitted worker inside a CoW worktree plus `srx-sandbox` with strict egress limits (`ADR-0007`).
* **WT:** Never rely on Node.js native C++ SQLite addons or worktree-only boundaries for autonomous webhook execution.

---

## Competitive Positioning and TCO

| Dimension | `dsh-super-agent` (`v2.0.1`) | Raw Webhook Bots | `Sharbh` (`srx-orchestrate`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | Mixed | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Node.js + `better-sqlite3` | Cloud / server | Built into `<15 MB` `srxd` | Zero extra daemon |
| **Offline / Air-Gap** | Local SQLite state | Cloud-coupled | Full `AirgapLocal` default | Local-first audit |
| **Policy Language** | Static SQL tables | Ad-hoc regex | Typed `Cedar` + taint rules | Formal admission |
| **Worker Isolation** | Git worktree + timeout | Often unsandboxed | CoW + `srx-sandbox` + `srx-oracle` | Fail-closed default |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **OSS Maintainer** | Triage issues proactively without PR spam. | Headless logs hide shadow decisions. | Low; clean `off/observe/auto` concept. | Multi-surface shadow inbox. |
| **AppSec Engineer** | Prevent hostile issues from triggering edits. | Worktrees alone leave host creds open. | Zero; native `Cedar` engine. | `Cedar` + `srx-sandbox` jail. |
| **Platform Lead** | Deploy reliable single-binary admission logic. | Node.js + `better-sqlite3` native builds. | Low; SQL rules map to `Cedar`. | Pure-Rust `srxd` binary. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged webhook impersonates trusted maintainer. | Host admission verification. | Cryptographic webhook signature + `UntrustedExternal`. |
| **Tampering** | Event payload tries to edit admission rules. | Immutable host admission tables. | Compile `Cedar` rules from committed `HEAD` only. |
| **Repudiation** | Disputed autonomous PR trigger. | Single-writer SQLite audit table. | Hash-chained `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Admitted worker reads `~/.ssh` or `.env`. | Worktree separation only. | `srx-sandbox` FS deny + `srx-proxy --broker`. |
| **Denial of Service** | Issue storm floods admission queue. | Hard worker timeouts. | Rate limits, attention budgets, and `srx-llm` caps. |
| **Elevation of Privilege** | Worker escalates out of `observe` into `auto`. | Host controls mode transition. | Biometric-signed human promotion in `srx-policy`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt injection passes static rule** | Critical | Medium | Unwanted edit in worktree | Shadow audit review | `srx-sandbox` + blind `srx-oracle` + human PR gate. |
| **Native `better-sqlite3` fails Node upgrade** | Medium | Medium | Daemon fails to start | Startup error | Pure-Rust `srxd` avoids native Node addons. |
| **Worker hangs past timeout limit** | Low | Medium | Blocked ticket queue | Hard timeout kill | `srxd` Broker reaps PID group cleanly. |
| **Operator promotes `auto` prematurely** | Medium | Medium | Noisy unwanted PRs | Attention budget cap | One-click rollback to `observe` across surfaces. |
| **Missing UI hides shadow drift** | Low | High | Slow rule tuning | Audit gap | Live shadow queue in TUI/Desktop/Web/Mobile. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets solo maintainers and DevOps engineers who automate GitHub or Feishu ticket triage via proactive background CLI workers. |
| **Positioning & Messaging** | Positions `dsh-super-agent` (`v2.0.1`) as an `MIT` TypeScript orchestrator with immutable host admission tables and an `off`/`observe`/`auto` shadow trust ladder. |
| **Distribution & Acquisition Channels** | Distributes directly through GitHub (`vicfei/dsh-super-agent`, `35` stars, pushed `2026-12-09`) alongside conceptual alignment with `deepseek-ai/dsh-superagent-prototype`. |
| **Pricing, Packaging & Monetization** | Ships `MIT` OSS at `$0` (`Undisclosed` commercial services); operators pay their own external CLI agent token bills directly. |
| **Sales Motion & Adoption Loop** | Enters workflows in `observe` default mode, logs shadow "would accept" SQLite verdicts, and promotes validated rules to timed `auto` worktree workers. |
| **Ecosystem, Partnerships & Moats** | Relies on executor-agnostic CLI worker dispatch, single-writer `better-sqlite3` transactions, and per-ticket Git worktrees with narrow ecosystem reach (`35` stars). |
| **Retention, Expansion & Risks** | Faces churn risk from `better-sqlite3` C++ addon ABI breaks across Node upgrades, worktree-only credential exposure, static SQL table limits, and headless logs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target maintainers who want `off`/`observe`/`auto` shadow admission without `better-sqlite3` native Node addon breaks, static SQL limits, or unsandboxed per-ticket worktrees.
* **Migration and proof-of-value motion:** Map SQL admission rules into typed `Cedar` policies inside `srx-policy` (`ADR-0007`) and run `srx-orchestrate` in default `observe` mode. Isolate workers in CoW worktrees plus `srx-sandbox`, and review shadow queues across all six surfaces (`ADR-0001`).
* **Counter-messaging:** Replace a `35`-star Node.js CLI prototype with one pure-Rust `srxd` daemon backed by `srx-proxy --broker`, `srx-oracle` gates, and hash-chained `DSSE` receipts in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes dsh-super-agent Effective Today

* Separates untrusted event text cleanly from immutable host-enforced admission tables (`v2.0.1`, `MIT`).
* Introduces a practical `off` -> `observe` -> `auto` trust ladder for cautious autonomy rollout.
* Logs shadow "would accept" decisions ahead of repository edits to bound prompt-injection blast radius.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `Cedar` admission engine (`srx-policy`):** Replaces static SQL tables with immutable, typed `Cedar` admission policies compiled in pure Rust (`ADR-0007`).
* **Built-in trust ladder (`srx-orchestrate`):** Ships `off`, `observe`, and `auto` modes natively with `observe` as the fail-closed default.
* **Sandboxed CoW workers and six-surface queue:** Launches admitted tickets inside CoW worktrees plus `srx-sandbox` jails and exposes shadow receipts across CLI, TUI, Desktop GUI, Web, Mobile, and Tablet (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Worktree-only isolation lacking kernel filesystem and network sandboxes.
* Runtime dependence on Node.js and native C++ SQLite bindings.
* Headless-only visibility hiding shadow-mode decisions from human reviewers.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from `dsh-super-agent`.

---

## Primary Sources

* [vicfei/dsh-super-agent GitHub repository](https://github.com/vicfei/dsh-super-agent)
* [dsh-super-agent Releases (`v2.0.1`)](https://github.com/vicfei/dsh-super-agent/releases)
* [DeepSeek Super Agent Prototype Reference](https://github.com/deepseek-ai/dsh-superagent-prototype)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
