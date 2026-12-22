# SuperPlane

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [superplanehq/superplane](https://github.com/superplanehq/superplane)
* **Access & License:** Mixed / open-core — **`Apache-2.0`** core plus separate proprietary enterprise license under `/ee/LICENSE` (verified via GitHub `/license` API)
* **Language / Stack:** **Go** control plane and workflow engine plus TypeScript web dashboard coordinating backlog intake, isolated Docker agent runners, SCM, CI checks, and PR review loops
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SuperPlane** (`superplanehq/superplane`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `superplanehq/superplane` | SPDX `NOASSERTION` | release `v1.2.0` | stars `10,615` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SuperPlane (`runner/v0.7.1`) is an open-core Go and TypeScript DevOps/agent workflow engine implementing a "software factory" control plane that turns backlog issues into review-ready pull requests.

* **Backlog-to-PR pipeline:** Connects issue trackers (GitHub Issues), coding agents, source control, CI checks, and human review inside one automated workflow graph.
* **Task intake and scoring:** Listens to incoming backlog items, evaluates readiness, and invokes planning agents before spawning implementation jobs.
* **Isolated Docker agent runners:** Dispatches execution steps to isolated container workers (`runner/v0.7.1`) that author branches, commit edits, and trigger CI pipelines.
* **Approval gates:** Pauses risky stage transitions until operators explicitly approve progression inside the web UI.
* **Automated CI feedback loops:** Routes test failures, lint errors, and review comments back to assigned coding agents until checks turn green.
* **Go orchestration engine:** Executes persistent pipeline state machines inside a compiled self-hostable Go service.
* **Open-core `/ee/` boundary:** Ships core self-hosted automation under `Apache-2.0` while gating enterprise modules inside `/ee/LICENSE`.
* **Declarative node graph:** Models backlog intake, scoring, runner execution, approvals, and CI feedback as typed connected workflow nodes.
* **Branch-safe execution:** Assigns each automated job an isolated branch and Docker runner (`runner/v0.7.1`) before opening a review PR.
* **Status reconciliation:** Polls SCM and CI check suites continuously to trigger targeted remediation runs on regressions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Runner binary (`runner/v0.7.1`) and pipeline setup/configuration commands. |
| TUI | None | No native terminal UI. |
| Desktop GUI | None | No native desktop client. |
| IDE | None | No IDE extension. |
| Web | Full | Primary TypeScript web dashboard for backlog-to-PR graphs, approvals, CI logs, and agent runs. |
| Mobile | None | No native mobile app. |
| Tablet | None | No native tablet app. |
| TV | None | No 10-foot wallboard view. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runner versioning:** Releases separately tag worker runners (for example `runner/v0.7.1`) alongside core server builds.
* **Docker worker isolation:** Runner containers execute coding agents decoupled from the central Go pipeline server.
* **License path boundary:** Repository SPDX reports `NOASSERTION` due to `/ee/LICENSE`; audit every path before referencing any non-core file.
* **Clean-room posture:** Sharbh derives zero source code, prompts, or verbatim schemas from SuperPlane.
* **Event-driven trigger nodes:** Pipeline graphs bind webhook, issue-label, schedule, and PR-review triggers to containerized agent execution steps declaratively.
* **Auditability and replay:** Captures stage transition timestamps, runner logs, and approval decisions per run so teams debug stalled PR workflows step by step.
* **Multi-repo orchestration:** Coordinates cross-repository backlog items and dependent PRs from one central control plane rather than isolated single-repo YAML files.

---

## Architecture

```mermaid
flowchart LR
  Backlog["Issues / Signed Git COBs"] --> Kernel["srx-kernel.db (Single MIT Core, No /ee Split)"]
  Kernel --> DAG["Task DAG + CoW Worktrees + Refinery Queue"]
  DAG --> Verify["srx-verify + srx-oracle (Blind Holdouts)"]
  Verify --> Audit["srx-audit.db (in-toto / DSSE Chain)"]
  Audit --> Surf["6 Surfaces: CLI / TUI / Desktop / Web / Mobile / TV"]
```

* Shipping one unified `MIT` local-first kernel across all six surfaces avoids both `/ee/` enterprise gating and server-only detachment from local terminals.

---

## Release Notes and Feature Evolution

* **`runner/v0.7.1` (`pushed 2026-12-20`, `10,606` stars, `Apache-2.0` core + `/ee/LICENSE`):** Separately tags isolated Docker agent runners alongside the Go pipeline control plane and TypeScript web dashboard for backlog-to-PR workflows, approval gates, and CI feedback loops.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Component / Path | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Core engine** | Go control plane + TS web UI | Runs declarative backlog-to-PR graphs | Local-first `srx-kernel.db` |
| **Runner workers** | Docker runner (`runner/v0.7.1`) | Runs isolated jobs and opens PRs | CoW worktrees + `srx-sandbox` |
| **Trigger nodes** | Webhooks, labels, schedules, PR reviews | Dispatches pipeline jobs on events | `srx-flow` event triggers |
| **Enterprise split** | `/ee/LICENSE` (SPDX `NOASSERTION`) | Gates RBAC, SSO, and compliance | Single `MIT` core (zero `/ee/`) |
| **Approval gates** | Web UI manual pause steps | Blocks risky stage transitions | Cryptographic `srx-audit.db` gates |

---

## Developer Workflow Analysis

1. **Intake backlog:** Pipeline listens to GitHub Issues, labels, or webhooks and runs a scoring/planning step.
2. **Dispatch Docker worker:** Control plane launches `runner/v0.7.1` on an isolated branch to author code and push commits.
3. **Iterate on CI:** Test failures, lint errors, and review notes loop back into the runner until checks turn green.
4. **Approve and merge:** Operator clears web UI approval gates before merging review-ready pull requests.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `10,606` GitHub stars, release `runner/v0.7.1`, pushed `2026-12-20`, SPDX `NOASSERTION` (`superplanehq/superplane`, `Apache-2.0` core + `/ee/LICENSE`).
* **Runtime footprint:** Requires a Go server, web UI, and Docker runner infrastructure — heavier than `<50 MB` idle solo-laptop `srxd`.
* **License hygiene boundary:** Core self-hosted automation uses `Apache-2.0`, while enterprise RBAC, SSO, and compliance modules require `/ee/LICENSE` terms outside Sharbh's `MIT` allowlist.
* **Benchmark note:** Sharbh contains no measured issue-to-PR turnaround comparison between SuperPlane Docker runners and `srx-kernel` CoW worktrees.

---

## Architectural Trade-offs, Security & User Pain Points

* **Open-core `/ee/` split:** Restricts enterprise governance/approval features under a separate license, violating Sharbh's single `MIT` allowlist if copied.
* **Server-first detachment:** Optimizes for remote CI pipelines rather than ultra-low-latency local editor, PTY, and diff workflows.
* **Missing local `Cedar` and blind holdouts:** Lacks per-tool taint policies, `ScopedReverseProxy` secret isolation, and `srx-oracle` hidden holdout separation.
* **Docker runner overhead:** Spawning full container workers per backlog issue adds image-pull and cold-start cost over CoW worktrees.
* **Limited surface reach:** Ships web dashboard only — no native TUI, GPU desktop, biometric mobile approvals, or TV wallboard.

---

## SWOT Analysis

* **Strengths**
  * High adoption (`10,606` stars, `runner/v0.7.1`) automating backlog intake, CI repair, and PR loops.
  * Decouples isolated Docker agent runners from the central Go workflow server.
  * Captures stage timestamps, runner logs, and approval decisions across multi-repo graphs.
* **Weaknesses**
  * Open-core `/ee/LICENSE` split (`NOASSERTION`) restricts RBAC, SSO, and governance outside `Apache-2.0`.
  * Web-only control plane lacks native TUI, GPU desktop, mobile biometrics, and TV wallboards.
  * Spawning Docker runners per issue adds image-pull latency and cold-start cost over CoW worktrees.
* **Opportunities**
  * Sharbh ships orchestration, approvals, `ForgeProvider`, and `Refinery` under one `MIT` core.
  * Connects all six surfaces offline via `srx-kernel.db`, signed Git COBs, and `loro` CRDTs.
* **Threats**
  * Missing local `Cedar` taint rules and `srx-oracle` blind holdouts weaken PR verification.
  * Server-first architecture detaches automation from local editors, PTYs, and stacked diffs.

---

## STRIDE Threat Model

| Category | Threat in `SuperPlane` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged issue webhook or PR event triggers runner | Unauthorized branch edits or CI cost | Signed `srx-flow` events + host auth (`ADR-0001`) |
| **Tampering** | Compromised Docker runner alters PR checks | Unverified code lands in main branch | `srx-oracle` blind holdouts + `srx-audit.db` (`specs/kernel.md`) |
| **Repudiation** | Enterprise audit gated behind `/ee/` license | Core installs lack signed approval chains | Built-in `MIT` `in-toto`/`DSSE` receipts |
| **Information Disclosure** | Runner container holds broad SCM or CI tokens | Secret leak across untrusted repo build | Zero-custody proxy injection (`ADR-0007`) |
| **Denial of Service** | Image pulls and CI repair loops exhaust cluster | Slow PR turnaround and high infra spend | Instant CoW worktrees + `$50` budget breakers |
| **Elevation of Privilege** | Backlog issue text steers runner with write rights | Indirect prompt-injection repo takeover | `TrustRank` taint tags + `Cedar` gates (`ADR-0007`) |

---

## Competitive Positioning and TCO

| Dimension | `SuperPlane` (`runner/v0.7.1`) | Sharbh (`srx-kernel` + `Refinery`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` core + proprietary `/ee/LICENSE` | `MIT` single core (zero `/ee/` split) | Auditable `MIT` |
| **Pricing / TCO** | Free core + Docker/server + `/ee/` fees | Free local-first; zero governance fee | Zero `/ee/` tax |
| **Idle RSS / Footprint** | Go server + web + Docker runners (`Unmeasured`) | Local `srxd` + CoW worktrees | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Server + Docker registry oriented | Full offline `srx-kernel.db` + CRDTs | `AirgapLocal` default |
| **Surface Parity** | Web dashboard + runner CLI only | CLI, TUI, Desktop, Web, Mobile, Tablet, TV | Six-surface parity |
| **Verification Gate** | CI checks + manual web approval | `srx-oracle` blind holdouts + `DSSE` | Cryptographic proof |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **DevOps platform team:** Automates backlog-to-PR pipelines without glue scripts; switching to Sharbh eliminates `/ee/` licensing friction.
* **Security and compliance team:** Requires full audit trails without paid enterprise tiers; moving to `MIT` `srx-audit.db` removes `/ee/` lock-in.
* **Solo or laptop engineer:** Avoids running Docker servers for local tasks; CoW worktrees cut cold-start and ops friction.
* **Terminal-first engineer:** Approves runs from SSH TUIs or mobile; migration to Sharbh removes web-only surface friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Open-core license block** | `/ee/LICENSE` path pulled into `MIT` build | Legal contamination inside core repo | Critical | Clean-room single `MIT` implementation (`ADR-0002`) |
| **Webhook prompt injection** | Hostile GitHub issue enters scoring agent | Runner executes unintended repo edits | High | `TrustRank` taint tags + `Cedar` gates (`ADR-0007`) |
| **Docker cold-start drag** | Fresh container pulled per small issue | Slow issue-to-PR feedback loop | Medium | APFS/Btrfs/ReFS CoW worktrees in `srx-vcs` |
| **Blind self-test pass** | Runner passes only its own edited tests | Regressions reach human review | High | Isolated `srx-oracle` holdout verification |
| **Server-local disconnect** | Web dashboard detached from local PTY | Slow interactive debugging of failures | Low | Single `srxd` driving TUI/GPU/Web (`ADR-0001`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps platform engineers, engineering managers, and enterprise teams that automate backlog-to-PR "software factory" pipelines across multiple repositories. |
| **Positioning & Messaging** | Markets a declarative Go workflow control plane and TypeScript web dashboard that turn GitHub issues into CI-verified pull requests via isolated Docker runners (`runner/v0.7.1`). |
| **Distribution & Acquisition Channels** | `superplanehq/superplane` (`10,615` stars, `v1.2.0`), container runner images (`runner/v0.7.1`), GitHub webhook triggers, and `superplane.com`. |
| **Pricing, Packaging & Monetization** | Open-core split: `Apache-2.0` core automation paired with proprietary enterprise `/ee/LICENSE` (`NOASSERTION` SPDX) that gates RBAC, SSO, and compliance (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Self-hosted `Apache-2.0` Go server and web dashboard adoption expands enterprise buyers into paid `/ee/LICENSE` governance and approval modules. |
| **Ecosystem, Partnerships & Moats** | Declarative issue-to-PR trigger nodes, multi-repo orchestration, and decoupled container runner execution (`10,615` stars). |
| **Retention, Expansion & Risks** | Proprietary `/ee/` governance paywall, web-only detachment from local `PTY`/editors, Docker cold-start latency over CoW worktrees, and missing `srx-oracle` blind holdouts drive friction. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Win teams blocked by `/ee/LICENSE` RBAC/audit paywalls, web-only server detachment from local `PTY` debugging, or slow per-issue Docker container pulls.
* **Concrete migration and proof-of-value:** Run the full backlog-to-PR loop inside Sharbh's single `MIT` core using `srx-kernel.db`, `srx-flow`, APFS/Btrfs/ReFS CoW worktrees in `srx-vcs`, and `Refinery` queues. Enforce `srx-oracle` blind holdouts, `TrustRank` + `Cedar` gates (`ADR-0007`), and `in-toto`/`DSSE` receipts in `srx-audit.db` across six surfaces (`ADR-0001`, `ADR-0002`, `specs/kernel.md`).
* **Counter-messaging:** Ship enterprise audit trails, approvals, and local-first `loro` CRDT sync inside one `MIT` `<50 MB` daemon with zero `/ee/` split.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* High adoption (`10,606` stars) automating backlog intake, scoring, Docker execution, CI feedback loops, and approval gates into review-ready PRs.
* Reduces manual glue code between GitHub issues, coding agents, and CI checks.

### How Sharbh Outperforms or Uses This
* **Single `MIT` core (no `/ee/` split):** Ships orchestration, approvals, `ForgeProvider` PR loops, and `Refinery` queues under one permissive `MIT` license.
* **Local-first and offline:** Persists DAG state in `srx-kernel.db` and syncs teams via signed Git COBs and `loro` CRDTs.
* **Cryptographic audit chain:** Records every approval receipt and verification run inside `srx-audit.db` with `in-toto`/`DSSE` export.
* **All six surfaces:** Drives CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV from one kernel.

### Structural Weaknesses Sharbh Refuses to Inherit
* No open-core `/ee/` gating inside core governance, security, or approval paths.
* No web-only control plane detached from local terminal and diff UX.
* Clean-room boundary: zero source code, prompts, or templates copied from SuperPlane.

---

## Primary Sources

* [superplanehq/superplane GitHub repository](https://github.com/superplanehq/superplane)
* [SuperPlane Releases (runner/v0.7.1)](https://github.com/superplanehq/superplane/releases)
* [SuperPlane official site](https://superplane.com/)

---

## Cross-References

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0002: Local-First CRDT Collaboration](../../adr/0002-crdt.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
