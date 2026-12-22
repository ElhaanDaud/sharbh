# Orchestrator.inc

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OrchestratorInc/agent-orchestrator](https://github.com/OrchestratorInc/agent-orchestrator)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** desktop workspace (macOS, Windows, Linux), **Git worktrees**, **Kanban PR board**, QR-paired **iPhone/Android** apps
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`orchestrator-inc`** (`OrchestratorInc/agent-orchestrator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OrchestratorInc/agent-orchestrator` | SPDX `Apache-2.0` | release `v0.16.2` | stars `16,056` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Drives `35+` external CLI agents and harnesses as isolated worker processes. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI client exists. |
| **Desktop GUI** | Native (TypeScript shell) | Cross-platform macOS, Windows, and Linux desktop workspace with live Kanban lanes. |
| **IDE** | None | Focuses on fleet orchestration, PR tracking, and diffs rather than a full code editor. |
| **Web** | None | Relies on desktop and mobile companion apps instead of a standalone web ADE. |
| **Mobile** | Companion | QR-paired iPhone and Android apps inspect CI checks, chat, and approve steps remotely. |
| **Tablet** | Partial | Mobile companion adapts to tablets without dedicated multi-pane tablet layouts. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Broad agent catalog:** Integrates `35+` external coding CLIs and harnesses including `Claude Code`, `Codex`, and `OpenHands`.
* **QR mobile pairing:** Links iPhone and Android apps via QR code for CI status, steering, and approvals on the go.
* **Automated CI feedback loop:** Routes failed CI checks, review comments, and merge conflicts straight back into the responsible worker branch.
* **Live Kanban PR tracking:** Moves task cards automatically across active, PR, CI, and review lanes until merge.

---

## Core Concepts & Technical Mechanisms

Orchestrator.inc (`OrchestratorInc/agent-orchestrator`, `16,028` stars) is an `Apache-2.0` cross-platform TypeScript fleet supervisor (`v0.16.2`) that plans, runs, and monitors `35+` CLI coding agents from task breakdown to merged PR via worktrees, live Kanban boards, CI feedback loops, and QR-paired mobile apps.

* **Coordinator-worker fleet:** Primary coordinator agent decomposes high-level goals into parallel worker tasks across isolated branches.
* **Per-worker Git worktrees:** Assigns every worker its own branch and worktree to avoid concurrent overwrites on one checkout.
* **Live Kanban PR board:** Advances worker cards automatically across progress, pull request, CI status, and code review lanes.
* **Automated CI feedback loop:** Feeds CI failures, review comments, and merge conflicts back to the worker branch until green.
* **Broad `35+` CLI catalog:** Drives `Claude Code`, `Codex`, `OpenHands`, and other external coding CLIs side by side.
* **QR-paired mobile companions:** Lets engineers check CI status, steer workers, and approve actions from iPhone and Android.
* **TypeScript runtime weight:** Multiple worker shells, PR pollers, and TypeScript UI views inflate memory pressure and JS dependency churn.
* **Unbounded external CLI trust:** Orchestrates `35+` external CLIs without unified OS sandboxes, `Cedar` policies, or signed capability tokens.
* **Blind CI retry burn:** Looping raw CI failures back into the same worker burns tokens when root causes live in shared specs or flaky tests.
* **Missing TUI, Web, IDE, and proofs:** Omits SSH TUI, Web (`wasm32`), embedded code editor, and blind `srx-oracle` verification gates.

```mermaid
flowchart LR
    Coord["Coordinator Agent (Task Breakdown)"] --> Fleet["35+ External CLIs in Git Worktrees"]
    Fleet --> Board["Live Kanban PR Board (Desktop + QR Mobile)"]
    Board --> CI["Automated CI / Review Feedback Loop"]
    CI -.raw log retry risk.-> Fleet
    Sharbh["Sharbh srxd (Task DAG IR + CoW + Blind srx-oracle + iroh P2P)"] -.supersedes.-> Coord
```

---

## Release Notes and Feature Evolution

* **`v0.16.2` (verified `2026-12-20`, `16,028` stars):** Active `Apache-2.0` release pushed `2026-12-20` with `35+` CLI adapters, Kanban PR lanes, and QR mobile pairing.
* **Curated momentum:** Listed across `5` curated agent-engineering lists with rapid star growth.
* **Cross-OS desktop:** Ships macOS, Windows, and Linux desktop apps paired with iOS and Android companions.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Coordinator fleet | Orchestration | Breaks goals into parallel workers | Typed `srx-kernel` Task DAG IR |
| `35+` CLI wrappers | Agents | `Claude`, `Codex`, `OpenHands`, etc. | First-party `srx-agent` + `ACP v2` |
| Live Kanban PR board | Tracking | Tracks progress, PR, CI, review | Six-surface `srx-kernel` board |
| CI feedback loop | Retry | Sends failures back to worker | Circuit-broken + blind `srx-oracle` |
| QR mobile pairing | Remote | iPhone/Android steering & approvals | `iroh` QUIC + passkey + `Cedar` |
| Per-worker worktrees | VCS | Git branch isolation | Instant CoW + `ChangeId` stacks |

---

## Developer Workflow Analysis

1. **Goal breakdown:** Coordinator decomposes a feature or bug into worker cards placed on the live Kanban board.
2. **Parallel execution:** Each worker runs one of `35+` external CLIs inside its own Git worktree while PR/CI status updates automatically.
3. **Mobile steering & CI loop:** Failed CI logs route back into workers while QR-paired phones approve blocked actions until merge.
4. **Sharbh upgrade:** `<15 MB` `srxd` replaces TypeScript fleet overhead with typed Task DAG IR, budget/retry circuit breakers, CoW worktrees, blind `srx-oracle` verification, and `iroh` QUIC pairing across all six surfaces (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `16,028` GitHub stars on `OrchestratorInc/agent-orchestrator`, release `v0.16.2`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Catalog breadth:** `35+` supported CLI agents and harnesses across `5` curated lists.
* **Fleet idle RSS:** Exact memory footprint running `5+` TypeScript-supervised workers remains `Unmeasured`.
* **CI loop token waste:** Average retry spend on flaky CI loops remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **External CLI trust exposure (pain point):** Supervising `35+` CLIs without OS sandboxes or `Cedar` policies leaves ambient host secrets exposed.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `OrchestratorInc/agent-orchestrator` `v0.16.2` as of `2026-12-20`.
* **Unbounded CI retry loops (pain point):** Feeding raw CI failures back into workers repeatedly drains API budgets on flaky tests or spec errors.
* **Missing IDE/TUI/Web core (pain point):** Engineers switch out to editors or SSH terminals to edit code directly.
* **No blind proof gate (pain point):** Relies strictly on repo CI without isolated `srx-oracle` holdout tests or `SARIF` gates.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`16,028` stars, `v0.16.2`, `Apache-2.0`); task-to-merged-PR Kanban automation; `35+` CLI compatibility; automated CI feedback loop; QR-paired iOS/Android approvals. |
| **Weaknesses** | Heavy TypeScript supervision stack; unmanaged external CLIs lacking OS sandboxes/`Cedar`; blind CI retry loops burn tokens; omits SSH TUI, Web (`wasm32`), embedded editor, TV, and `srx-oracle`. |
| **Opportunities** | Delivering task-to-PR Kanban supervision atop typed `srx-kernel` DAGs with retry/budget breakers, CoW worktrees, and blind `srx-oracle` verification in `<15 MB` Rust. |
| **Threats** | Flaky CI loops destroying user token trust; high JS dependency churn across `35+` fast-moving CLI integrations. |

### Strategic Takeaways

* **SO:** Drive live Kanban PR boards and mobile QR pairing directly from typed `srx-kernel` Task DAG IR and `iroh` QUIC (`ADR-0006`).
* **WO:** Gate automated CI retry loops behind explicit retry caps, flaky-test detection, and root-cause `srx-llm` circuit breakers.
* **ST:** Confine every delegated worker inside CoW worktrees, OS sandboxes, and `Cedar` capability policies (`ADR-0007`).
* **WT:** Never orchestrate `35+` third-party CLIs at ambient host privileges without signed capability tokens and blind `srx-oracle` gates.

---

## Competitive Positioning and TCO

| Dimension | `Orchestrator.inc` (`v0.16.2`) | `Emdash` (`v1.2.19`) | `Sharbh` (`srxd` + `srx-kernel`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | TypeScript desktop + pollers | TypeScript + Monaco | `<15 MB` `srxd` + native UI | Minimal base RSS |
| **Offline / Air-Gap** | Local + remote CI | Local + SSH/SFTP | Full `AirgapLocal` default | Zero cloud lock-in |
| **Retry Safety** | Raw CI loop to worker | Manual review | DAG budgets + 5 breakers + oracle | Bounded token spend |
| **Surfaces** | Desktop + Mobile companion | Desktop + partial CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Engineering Manager** | Supervise parallel PRs from phone & desktop. | Unbounded CI retries burn API quota. | Low; standard GitHub PRs. | DAG budgets + QR `iroh` approvals. |
| **Platform Engineer** | Coordinate diverse coding CLIs safely. | Ambient host perms across `35+` CLIs. | Low; standard `ACP v2` adapters. | `Cedar` + `srx-sandbox` per worker. |
| **Hands-On Lead** | Jump from Kanban card straight into code/SSH. | Missing IDE editor, TUI, and Web UI. | Zero; native `srx-editor`. | Six-surface unified ADE. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue phone pairs with desktop orchestration host. | QR code pairing flow. | Hardware passkey + pinned `iroh` peer IDs. |
| **Tampering** | Worker modifies CI config to force green PRs. | Git branch separation. | Blind `srx-oracle` outside worker write scope. |
| **Repudiation** | Disputed automated merge or retry approval. | PR/Kanban history logs. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | External CLI reads secrets or PR tokens. | Separate worker worktrees. | `srx-sandbox` + `srx-proxy --broker`. |
| **Denial of Service** | Flaky CI loop drains API tokens continuously. | Manual card pause. | Hard retry, time, and `srx-llm` budget caps. |
| **Elevation of Privilege** | Prompt injection in PR comment runs shell cmd. | Worker context routing. | Tag PR text `UntrustedExternal` + `Cedar` gate. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Flaky CI loops worker until quota gone** | High | High | Unexpected token bill | Spend spike | Hard retry cap + flaky classifier breaker. |
| **PR comment injects hostile command** | Critical | Medium | Compromised worker branch | Taint tag alert | Default-deny `Cedar` + human approval gate. |
| **Worker games repo test suite** | High | Medium | Buggy code lands green | Post-merge fail | Blind `srx-oracle` holdout tests. |
| **Upstream CLI flag breaks adapter** | Medium | High | Card stalls mid-fleet | Exit error | Native `srx-agent` + stable `ACP v2`. |
| **Desktop-only blocks SSH debugging** | Low | High | Remote operator friction | Surface gap | Full `Ratatui` `srx-tui` parity. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering managers and tech leads supervising multi-agent PR fleets across macOS, Windows, Linux desktops, and mobile phones. |
| **Positioning & Messaging** | Positions as an `Apache-2.0` coordinator-worker fleet supervisor driving `35+` external CLIs from task breakdown through worktrees, Kanban PR lanes, and CI merge. |
| **Distribution & Acquisition Channels** | Distributes `v0.16.2` (`16,056` stars, `5` curated lists) via `OrchestratorInc/agent-orchestrator`, `orchestrator.inc`, cross-OS desktop installers, and QR-paired iOS/Android apps. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` desktop workspace and mobile companion apps; cloud relay or enterprise fleet management tiers stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Top-down team-lead viral loop: connect existing `Claude Code`, `Codex`, or `OpenHands` CLIs, watch Kanban PR lanes, and approve steps via mobile QR pairing. |
| **Ecosystem, Partnerships & Moats** | Broad compatibility across `35+` CLI harnesses and automated CI-to-worker feedback loops lower initial onboarding friction. |
| **Retention, Expansion & Risks** | Mobile QR approvals create strong daily habit, while unbounded CI retry token burn (`Undisclosed` waste), ambient CLI privileges, and no TUI/IDE/Web (`Unmeasured` RSS) erode trust. |

### Sharbh Counter-GTM Playbook

* Target Orchestrator.inc fleets hit by runaway flaky-CI retry bills, ambient host privileges across `35+` third-party CLIs, or missing SSH TUI and code-editor surfaces.
* Move Kanban PR lanes and mobile QR pairing onto `<15 MB` `srxd` (`ADR-0001`, `ADR-0006`) using typed `srx-kernel` Task DAG IR, `srx-llm` retry caps, CoW `srx-vcs` stacks, and `iroh` QUIC.
* Counter raw CI feedback loops with blind `srx-oracle` holdout tests, `srx-sandbox` plus `Cedar` capability policies (`ADR-0007`), `DSSE` receipts in `srx-audit.db`, and an `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes Orchestrator.inc Effective Today

* Validates end-to-end fleet supervision from task breakdown through worktrees, PR status, CI feedback, and merge (`16,028` stars, `v0.16.2`).
* Connects live Kanban lanes across Desktop and QR-paired iPhone/Android apps under `Apache-2.0`.
* Integrates cleanly with `35+` external coding CLIs and harnesses.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Typed Task DAG kernel (`srx-kernel`):** Replaces prompt-only dispatch with structured DAG IR, explicit token/retry budgets, and lease locks (`ADR-0001`).
* **Sub-15 MB Rust core (`srxd` + `srx-vcs`):** Runs instant CoW worktrees and `ChangeId` stacked diffs across CLI, TUI, Desktop, IDE, Web (`wasm32`), Mobile, Tablet, and TV.
* **Blind `srx-oracle` and E2E P2P (`srx-net`):** Prevents CI gaming and pairs phones/tablets/TVs over `iroh` QUIC with passkeys and `Cedar` approval policies (`ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* High-RSS TypeScript supervision stacks tied to unmanaged third-party CLI processes.
* Retry loops feeding raw CI logs back into workers without budget or root-cause circuit breakers.
* Desktop-plus-mobile scope omitting SSH TUI, Web (`wasm32`), and in-process code editing.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Orchestrator.inc.

---

## Primary Sources

* [OrchestratorInc/agent-orchestrator GitHub repository](https://github.com/OrchestratorInc/agent-orchestrator)
* [Orchestrator.inc Releases (`v0.16.2`)](https://github.com/OrchestratorInc/agent-orchestrator/releases)
* [Orchestrator.inc Website](https://orchestrator.inc/)

---

## Cross-References

* [Orca Dossier](../orca/README.md)
* [OpenHands Dossier](../openhands/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
