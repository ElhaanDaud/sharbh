# Plannotator

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [backnotprop/plannotator](https://github.com/backnotprop/plannotator)
* **Access & License:** Open-source, **Apache-2.0** (verified via GitHub SPDX API; earlier listed MIT)
* **Language / Stack:** Local-first **TypeScript** ephemeral HTTP server, browser review UI, **`tree-sitter`** semantic diffs, agent lifecycle hooks
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`plannotator`** (`backnotprop/plannotator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `backnotprop/plannotator` | SPDX `Apache-2.0` | release `v0.29.49` | stars `17,657` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installs hooks and slash commands (`/plannotator-annotate`, `/plannotator-review`, `/plannotator-last`). |
| **TUI** | Partial | Includes terminal annotation support alongside the primary browser review UI. |
| **Desktop GUI** | None | Opens a local browser tab instead of a native desktop window. |
| **IDE** | None | No standalone editor or LSP client ships upstream. |
| **Web** | Full | Spins up an ephemeral local browser workspace for plans, diffs, HTML, and inbox review. |
| **Mobile** | None | No native iOS or Android app exists. |
| **Tablet** | None | No dedicated tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **`ExitPlanMode` interception:** Hooks agent plan mode (such as `Claude Code`) to pause execution and open visual plan review.
* **Stateless URL sharing:** Compresses plans into Base64 URL fragments for zero-backend sharing.
* **Cross-agent plugin hooks:** Integrates `Claude Code`, `OpenCode`, `Codex`, `Copilot CLI`, and `Pi` via lifecycle hooks.
* **Last-reply review:** `/plannotator-last` opens the latest agent response for inline line-level annotation.

---

## Core Concepts & Technical Mechanisms

Plannotator (`backnotprop/plannotator`) is an `Apache-2.0` local-first TypeScript review workspace (`17,608` stars) that intercepts agent plans before code edits happen and aggregates diffs, PRs, and multi-agent blockers in one browser Decision Inbox.

* **Plan interception (`ExitPlanMode`):** Hooks agent plan mode, pauses execution via IPC/state machine, and opens visual review before edits begin.
* **Inline plan and doc annotation:** Attaches comments, edits, and approvals to Markdown plans, folders, URLs, rendered HTML, and specs.
* **Semantic `tree-sitter` diffs:** Reviews local `Git`, `Jujutsu` (`jj`), GitHub PR, and GitLab MR diffs while detecting moved, renamed, and inlined code.
* **Multi-agent Decision Inbox:** Collects asynchronous prompts, blockers, prototypes, and diffs from parallel agents inside one queue.
* **Single-click feedback loop:** Bundles approved steps and inline notes straight back into the paused agent turn.
* **Cross-agent plugins:** Connects to `Claude Code`, `OpenCode`, `Codex`, `Copilot CLI`, and `Pi` using hooks and slash commands.
* **Stateless Base64 URL sharing:** Shares private plans via compressed URL fragments with zero persistent cloud database.
* **Last-reply annotation (`/plannotator-last`):** Opens the latest agent output for targeted critique before continuation.
* **Ephemeral server churn:** Spawns short-lived local HTTP servers per review pause instead of running inside one persistent daemon.
* **Hook and URL limits:** Depends on volatile third-party hook schemas; Base64 fragments break on large plans and lack peer auth.

```mermaid
flowchart LR
    Agent["Agent CLI (Claude / OpenCode / Codex / Copilot / Pi)"] -->|ExitPlanMode hook| Srv["Ephemeral Local TypeScript Server"]
    Srv --> UI["Browser Review UI + Decision Inbox"]
    UI --> Diff["tree-sitter Semantic Diff (Git / jj / PR)"]
    UI -->|notes / approve| Srv
    Srv -->|IPC resume| Agent
    Sharbh["Sharbh srx-inbox + srx-review + iroh srx-share"] -.supersedes.-> Srv
```

---

## Release Notes and Feature Evolution

* **`v0.29.47` (verified `2026-12-20`, `17,608` stars):** Mature, fast-moving `Apache-2.0` release with `ExitPlanMode` interception, `tree-sitter` semantic diffs, `jj` support, and multi-agent Inbox.
* **Active cadence:** Pushed `2026-12-20`, reflecting heavy adoption across terminal coding agent workflows.
* **License correction:** Verified `Apache-2.0` via GitHub SPDX API (superseding earlier `MIT` listings).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ExitPlanMode` hook | Lifecycle | Pauses agent for human plan sign-off | Native `srx-inbox` approval gate |
| `/plannotator-annotate` | CLI / Plugin | Opens Markdown/HTML/doc for notes | Cross-surface `srx-review` pane |
| `/plannotator-review` | CLI / Plugin | Launches Git / `jj` / PR semantic diff | `srx-vcs` `ChangeId` stacked diffs |
| `/plannotator-last` | CLI / Plugin | Annotates latest agent response | Direct turn-linked inline critique |
| Decision Inbox | Multi-agent | Queues questions, blockers, diffs | Persistent `srx-inbox` in `srxd` |
| Base64 URL fragment | Share | Stateless plan link without backend | Encrypted `iroh` CRDT `srx-share` |

---

## Developer Workflow Analysis

1. **Plan pause:** Agent triggers `ExitPlanMode`; Plannotator pauses execution and starts an ephemeral local HTTP server.
2. **Visual critique:** Developer annotates Markdown plan steps or checks `tree-sitter` semantic diffs across Git, `jj`, or PRs inside the browser UI.
3. **Resume or triage:** Single-click approval resumes the agent with inline notes while Decision Inbox queues parallel blockers.
4. **Sharbh upgrade:** `srx-inbox` and `srx-review` live natively inside `srxd` across TUI, Desktop, IDE, Web, Mobile, and Tablet with `Cedar` approval tokens and encrypted `iroh` sharing (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `17,608` GitHub stars on `backnotprop/plannotator`, release `v0.29.47`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Agent compatibility:** Targets `5` named CLIs (`Claude Code`, `OpenCode`, `Codex`, `Copilot CLI`, `Pi`) plus Git and `jj`.
* **Server startup and RSS:** Exact ephemeral HTTP boot time and browser tab RAM remain `Unmeasured`.
* **URL fragment ceiling:** Practical browser size limit for compressed Base64 shares remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Local-first privacy advantage:** Zero mandatory cloud database keeps plans and diffs on the developer machine by default.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `backnotprop/plannotator` `v0.29.47` as of `2026-12-20`.
* **Unauthenticated Base64 links (pain point):** Large sensitive architecture plans shared via URL fragments lack peer auth and leak if URLs are logged or forwarded.
* **Volatile hook schemas (pain point):** External CLI updates alter lifecycle hook payloads and break interception unexpectedly.
* **Missing native surfaces (pain point):** Relies on browser tabs rather than unified Desktop GUI, IDE, Mobile biometric approvals, or TV dashboards.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Very high adoption (`17,608` stars, `v0.29.47`); `Apache-2.0` local-first UX; early plan interception; `tree-sitter` semantic diffs (Git, `jj`, PRs); multi-agent Decision Inbox. |
| **Weaknesses** | Ephemeral HTTP servers per pause; fragile external hook wrappers; Base64 URL size and auth limits; browser-centric UX without Mobile, Tablet, or TV parity. |
| **Opportunities** | Building persistent Decision Inbox, semantic `tree-sitter` diffs, and `Cedar`-bound plan gates natively across all six Sharbh surfaces. |
| **Threats** | Native ADEs embedding plan interception and semantic diff review directly inside core agent loops. |

### Strategic Takeaways

* **SO:** Anchor plan sign-off, semantic diffs, and multi-agent blockers inside persistent `srx-inbox` with zero ephemeral web servers.
* **WO:** Replace large Base64 share links with E2E-encrypted `iroh` CRDT snapshots (`srx-share`, `ADR-0006`).
* **ST:** Bind every human plan approval to a cryptographic `Cedar` token so agents cannot run prior to explicit sign-off.
* **WT:** Never tie core human-in-the-loop review gates to fragile third-party CLI hook schemas.

---

## Competitive Positioning and TCO

| Dimension | `Plannotator` (`v0.29.47`) | `Crit` (`v0.25.1`) | `Sharbh` (`srx-inbox` + `srx-review`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Process Model** | Ephemeral local HTTP server | Single Go HTTP server | Persistent `srxd` daemon IPC | Zero server churn |
| **Diff Intelligence** | `tree-sitter` semantic (Git/`jj`) | Syntax diff (Git/`jj`/Sapling) | `tree-sitter` + `SCIP` + `ChangeId` | Rebase-stable threads |
| **Share Security** | Stateless Base64 URL fragment | `crit.md` / self-host | Encrypted `iroh` CRDT P2P | Peer-authenticated |
| **Surfaces** | Web + partial TUI | Web + CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Staff Architect** | Steer agent plans before code edits start. | Separate browser tab churn per pause. | Low; standard Markdown plans. | Native `srx-inbox` + `Cedar` gates. |
| **Parallel Agent Lead** | Triage blockers across 5+ active agents. | No mobile push/biometric approvals. | Low; zero proprietary backend. | Six-surface inbox + phone sign-off. |
| **PR Reviewer** | Spot moved or renamed code quickly. | Hook drift across external agent CLIs. | Zero; `ChangeId` + `tree-sitter`. | Built-in semantic stacked diffs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local script submits forged approval to ephemeral port. | Localhost ephemeral server. | Enforce `SO_PEERCRED` and `Cedar` approval tokens. |
| **Tampering** | Agent edits plan file after human approval. | Pauses turn during review. | Hash-pin approved plan digest in `srx-audit.db`. |
| **Repudiation** | Disputed approval of risky architectural change. | Single-session feedback bundle. | Sign approval decisions with user key inside `srxd`. |
| **Information Disclosure** | Sensitive Base64 URL leaks via chat/browser history. | Local-first no-DB design. | Encrypted peer-authenticated `iroh` `srx-share`. |
| **Denial of Service** | Huge rendered HTML or plan hangs browser tab. | Local client rendering. | Bounded size caps + sandboxed preview workers. |
| **Elevation of Privilege** | Rendered HTML artifact runs JS targeting review API. | Local origin separation. | Strict CSP/origin isolation under `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **External CLI breaks `ExitPlanMode` hook** | High | High | Agent executes plan unreviewed | Missing review pause | Native `srx-inbox` gate enforced inside `srxd`. |
| **Large plan truncates Base64 share URL** | Low | Medium | Broken teammate share link | URL error | Peer-synced `iroh` CRDT `srx-share` snapshots. |
| **Approved plan drifts silently during edit** | Medium | Medium | Wrong code shipped | Diff review mismatch | Digest-locked `Cedar` execution grant. |
| **Ephemeral port left orphaned on crash** | Low | Medium | Stale review server running | Port scan | Single persistent `srxd` removes per-pause servers. |
| **Malicious HTML runs scripts in preview** | High | Low | Local review API hijacked | Origin violation | Sandboxed preview iframe/worker with fail-closed CSP. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and staff architects who review `Claude Code`, `OpenCode`, `Codex`, `Copilot CLI`, and `Pi` plans before code edits. |
| **Positioning & Messaging** | Local-first `Apache-2.0` plan-interception and `tree-sitter` diff workspace (`v0.29.49`) with zero cloud database lock-in. |
| **Distribution & Acquisition Channels** | Viral GitHub organic reach (`17,657` stars on `backnotprop/plannotator`), agent CLI slash-command plugins, and `plannotator.ai` site. |
| **Pricing, Packaging & Monetization** | `$0` open-source `Apache-2.0` local TypeScript server and browser UI; commercial monetization or paid tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up self-serve install of `ExitPlanMode` hooks and `/plannotator-review`; Base64 URL fragments drive peer sharing. |
| **Ecosystem, Partnerships & Moats** | Integrates across `5` terminal coding CLIs plus `Git`, `Jujutsu` (`jj`), GitHub PR, and GitLab MR diff workflows. |
| **Retention, Expansion & Risks** | Multi-agent Decision Inbox drives daily habit; volatile third-party hook schemas, ephemeral server churn, and Base64 URL leaks threaten retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams that hit broken `ExitPlanMode` hooks after agent CLI updates or leak sensitive plans via unauthenticated Base64 URL fragments.
* **Migration & proof-of-value:** Replace ephemeral local TypeScript servers with persistent `srxd` IPC in `srx-inbox`, `srx-review`, `srx-vcs` `ChangeId` diffs, and encrypted `iroh` `srx-share` (`ADR-0001`, `ADR-0006`).
* **Counter-messaging:** Keep human plan sign-off inside one `MIT` six-surface daemon bound to `Cedar` approval tokens, not fragile browser tabs or third-party CLI hooks.

---

## How Sharbh Surpasses or Uses This

### What Makes Plannotator Effective Today

* Intercepts agent plans before edits happen so humans steer architecture early (`17,608` stars).
* Pairs `tree-sitter` semantic diffs (`Git`, `jj`, PRs) with a multi-agent Decision Inbox.
* Keeps workflows local-first with zero mandatory cloud backend under `Apache-2.0`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Built-in `srx-inbox` and `srx-review`:** Runs persistently inside `srxd` with zero ephemeral web servers across TUI, Desktop GUI, IDE, Web, Mobile, and Tablet (`ADR-0001`).
* **Encrypted P2P sharing (`srx-share`):** Replaces giant Base64 URL fragments with signed CRDT snapshots over `iroh` QUIC (`ADR-0006`).
* **Verifiable `Cedar` plan gates:** Locks approved plan digests to execution tokens so agents cannot act without explicit human sign-off.

### Structural Weaknesses Sharbh Refuses to Inherit

* Fragile external hook wrappers tied to volatile third-party CLI schemas.
* Ephemeral local HTTP servers spawned per review pause.
* Unauthenticated Base64 share URLs for sensitive architecture plans.

---

## Primary Sources

* [backnotprop/plannotator GitHub repository](https://github.com/backnotprop/plannotator)
* [Plannotator Releases (`v0.29.47`)](https://github.com/backnotprop/plannotator/releases)
* [Plannotator Website](https://plannotator.ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
