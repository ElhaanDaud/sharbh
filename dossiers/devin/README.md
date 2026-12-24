# Devin (Cognition)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Devin (Cognition)](https://devin.ai) | [Devin Pricing](https://devin.ai/pricing) | [DeepWiki](https://deepwiki.com)
* **Access & License:** **Proprietary** commercial SaaS (Free `$0`, Pro `$20`/mo, Max `$200`/mo, Teams `$80`/mo min + `$40`/seat, Enterprise ACU billing; Windsurf acquisition folded into Devin Desktop); companion repo `CognitionAI/blockdiff` carries no explicit OSI license
* **Language / Stack:** Proprietary microVM hypervisor (`otterlink`), `blockdiff` block-level disk snapshot diff engine, Devin Desktop (`Windsurf` + Rust `Devin Local` over ACP), and Devin CLI (`agent` internals unverified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Devin**
<!-- srx:research:start -->
* **Verified Snapshot:** source `devin.ai` (Devin Cloud + Devin Desktop + DeepWiki + ACU billing) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Devin CLI supports `/plan`, `/model`, and bidirectional `/handoff` between local machines and cloud microVMs. |
| **TUI** | Partial | Interactive CLI session prompts and progress streams. |
| **Desktop GUI** | Full | Devin Desktop integrates the rebranded Windsurf editor with Rust `Devin Local` on open ACP. |
| **IDE** | Full | Full Windsurf-derived IDE with Codemaps and DeepWiki context navigation. |
| **Web** | Full | Primary Devin Cloud workspace running parallel microVM sessions, DeepWiki, and ACU dashboards. |
| **Mobile** | Indirect | Managed via web/Slack/GitHub PR notifications rather than a local worktree app. |
| **Tablet** | Indirect | Responsive web access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Bidirectional `/handoff`:** Moves live coding sessions back and forth between local machines (`Devin Local` ACP) and remote cloud microVMs directly.
* **DeepWiki shortcut (`deepwiki.com`):** Replacing `github.com` with `deepwiki.com` opens an auto-indexed repository architecture wiki, component map, and MCP server (`DeepWiki` also reports ACU cost breakdowns inside Devin).
* **SWE-2 / Fusion cost optimization:** Newer Devin model/routing tiers cut per-task ACU burn compared to early Devin releases.
* **Unlicensed `blockdiff` companion:** `CognitionAI/blockdiff` publishes block-level diff tooling without an explicit OSI license (effectively all-rights-reserved).

---

## Core Concepts and Technical Mechanisms

* **Dedicated microVM per session (`otterlink`):** Gives every autonomous agent task its own kernel, filesystem, and network boundary to eliminate cross-task contamination.
* **Block-level snapshot diffs (`blockdiff`):** Captures disk and memory snapshot deltas for fast pause/resume and reproducible environment inspection.
* **Manager-worker multi-agent topology:** Coordinates parallel SWE-2.1 / Devin Bots across separate Git worktrees under centralized task orchestration.
* **Automated repo wikis (`DeepWiki` + `Codemaps`):** Generates architectural maps and structural overviews exposed over MCP for faster onboarding and retrieval.
* **Bidirectional `/handoff` pivot:** Moves live sessions cleanly between local machines (`Devin Local` over open `ACP`) and remote cloud `otterlink` microVMs.
* **Integrated Devin Desktop (`Windsurf`):** Pairs the rebranded acquired editor with `Codemaps`, `DeepWiki`, and CLI slash commands (`/plan`, `/model`, `/handoff`).
* **SWE-2 and Fusion routing:** Applies newer routing tiers aimed at lowering per-task ACU burn compared with early Devin releases.
* **ACU usage dashboards:** Tracks task consumption across Free (`$0`), Pro (`$20`/mo), Max (`$200`/mo), Teams (`$80`/mo min + `$40`/seat), and Enterprise ACU contracts.
* **Unlicensed companion boundary (`blockdiff`):** `CognitionAI/blockdiff` publishes block-level diff tooling without an explicit OSI license, excluding it strictly from Sharbh's `Apache-2.0` core.

```mermaid
flowchart LR
    User["Devin Desktop / CLI (/handoff) / Web"] --> Ctrl["Cognition Cloud Control Plane (ACU)"]
    Ctrl --> Mgr["Manager Agent (SWE-2.1 / Bots)"]
    Mgr --> Vm1["otterlink microVM A (blockdiff)"]
    Mgr --> Vm2["otterlink microVM B (blockdiff)"]
    Ctrl --> Wiki["DeepWiki + Codemaps (MCP)"]
    Vm1 --> Pr["Worktree Diffs + PRs"]
    Vm2 --> Pr
```

---

## Release Notes and Feature Evolution

* **Windsurf integration into Devin Desktop:** Paired the acquired Windsurf IDE with Rust `Devin Local` over open ACP and added `Codemaps` plus `DeepWiki` MCP navigation.
* **Bidirectional `/handoff` and SWE-2 tiers:** Enabled moving live sessions between local machines and cloud `otterlink` microVMs alongside SWE-2/Fusion cost tiers and `blockdiff` snapshot diffs.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Surface | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI commands** | `/plan`, `/model`, `/handoff` | Plan mode, model switch, local-to-cloud microVM pivot | `Shift+Tab`, `srx-llm`, `FencedSessionPivot` |
| **Local ACP bridge** | `Devin Local` | Rust local runner connected over open ACP | Native `srx-agent` + optional ACP |
| **Repo wiki & MCP** | `DeepWiki` (`deepwiki.com`) | URL swap from `github.com` opens indexed wiki + MCP | Offline `srx-index` repo maps |
| **Cloud plan tiers** | `Free $0`, `Pro $20`, `Max $200`, `Teams $80 + $40/seat`, Enterprise ACU | Controls cloud microVM sessions and ACU allowance | Local-first zero-ACU `srx` |

---

## Developer Workflow Analysis

1. **Architecture onboarding:** Developer swaps `github.com` for `deepwiki.com` (or queries DeepWiki MCP) alongside `Codemaps` to inspect component boundaries.
2. **Local planning:** Developer uses `/plan` inside Devin Desktop or CLI backed by `Devin Local` over ACP.
3. **Cloud microVM handoff:** Developer calls `/handoff` to move heavy parallel worktree execution onto isolated `otterlink` microVMs.
4. **Snapshot review and return:** Developer inspects `blockdiff` deltas and PRs, then hands the live session back locally when ready.

---

## Empirical Metrics and Benchmarks

* **Pricing structure (`devin.ai/pricing`):** Free (`$0`), Pro (`$20`/mo), Max (`$200`/mo), Teams (`$80`/mo minimum, `$40`/full seat), and Enterprise ACU usage contracts.
* **ACU efficiency variance:** Task costs fluctuate sharply with codebase size, test runtime, and retries (`Unmeasured` independently inside Sharbh CI).
* **Offline capability:** Cloud `otterlink` microVMs and DeepWiki indexing require Cognition cloud connectivity (`0%` airgapped parity).

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud SaaS & ACU lock-in:** Execution, snapshots, and compute metering reside exclusively on Cognition servers under proprietary terms.
* **Unlicensed companion repo hazard:** `CognitionAI/blockdiff` lacks a permissive OSI license and cannot supply copied code to Sharbh's `MIT` workspace.
* **Remote source-code custody:** Private repositories, secrets, and CI workflows execute inside vendor-operated microVMs.
* **Unpredictable ACU burn:** Long stuck loops consume paid quotas unless bounded by hard external cost caps.

---

## Architectural Trade-offs and Limitations

* **Zero local-first `otterlink` parity:** Developers cannot self-host Devin's hypervisor or microVM orchestrator offline inside `Airgap-Local` networks.
* **Cloud-coupled wiki indexing:** DeepWiki targets public GitHub repos freely while private repo indexing locks into paid Devin plans.
* **Proprietary desktop shell:** Windsurf/Devin Desktop bundles closed commercial extensions rather than pure-Rust `MIT` components.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dedicated `otterlink` microVM per session eliminates cross-task filesystem and kernel contamination. | Closed proprietary SaaS hypervisor, desktop extensions, and ACU billing block self-hosting and audits. |
| Block-level snapshot diffs (`blockdiff`) speed pause/resume and reproducible environment inspection. | Zero offline `Airgap-Local` parity — `otterlink` microVMs and private `DeepWiki` require Cognition cloud. |
| Manager-worker topology (`SWE-2.1` / Bots) plus bidirectional `/handoff` across local `ACP` and cloud. | `CognitionAI/blockdiff` lacks an explicit OSI license, blocking permissive code reuse. |
| `DeepWiki` (`deepwiki.com`) + `Codemaps` MCP navigation accelerate repo architecture onboarding. | Private repositories, secrets, and CI workflows execute inside vendor-operated remote microVMs. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate dedicated microVM walls locally via `Firecracker` / `apple/containerization` inside `srx-sandbox`. | Unpredictable ACU burn during stuck agent loops surprises teams without hard external caps. |
| Replace hosted `DeepWiki` with offline pure-Rust `srx-index` (`tree-sitter`, `SCIP`, PageRank, BM25/RRF). | Enterprise data-custody policies restrict uploading private repos to vendor-operated microVMs. |
| Build open `MIT` `FencedSessionPivot` workflows combining local `srx-agent` with optional remote bursts. | Unlicensed companion repos (`blockdiff`) risk accidental IP contamination if copied carelessly. |
| Pair manager-worker Task DAGs with `HolisticCheckpoint` manifests and zero ACU SaaS billing. | Closed Windsurf/Devin Desktop bundling trails open pure-Rust ADEs on idle RSS and transparency. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Recreate per-session isolation, manager-worker leases, and repo wikis locally in `MIT` pure-Rust `srx-sandbox`, `srx-index`, and `srx-kernel`.
* **WO (Weaknesses + Opportunities):** Eliminate proprietary `otterlink` and ACU lock-in with local-first Tier 2 OS / Tier 1 `Firecracker` sandboxes and offline `srx-index`.
* **ST (Strengths + Threats):** Match bidirectional `/handoff` UX (`FencedSessionPivot`) while keeping hard SQLite cost breakers preventing runaway spend.
* **WT (Weaknesses + Threats):** Never copy code from unlicensed repos (`CognitionAI/blockdiff`) or require vendor cloud servers for basic repository indexing.

## Competitive Positioning and TCO

| Dimension | Devin (Cognition) | Direct Rivals (`replit-agent` / `openhands`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `$0`, Pro `$20`, Max `$200`, Teams `$80 + $40/seat`, Enterprise ACU. | `replit-agent`: managed SaaS usage. `openhands`: `MIT` core + PolyForm ent. | `MIT` pure-Rust core; \$0 ACU fees with local `srx-llm` or BYOK. |
| **Idle Footprint** | Cloud `otterlink` microVMs; desktop/ACU variance `Unmeasured` in Sharbh. | `replit-agent`: cloud containers. `openhands`: Python + Docker stack. | `<50 MB` idle `srxd` + lazy Tier 2 OS / Tier 1 microVMs. |
| **Offline / Air-Gap** | `0%` airgapped parity for cloud `otterlink` and private `DeepWiki`. | `replit-agent`: `0%` cloud offline. `openhands`: local CLI possible. | 100% air-gapped local `srx-index`, `srx-sandbox`, and `srx-llm`. |
| **Extensibility** | `/plan`, `/model`, `/handoff`, `Devin Local` ACP, `DeepWiki` MCP. | `replit-agent`: `replit.nix`. `openhands`: Python V1 SDK + `acp`. | `MCP`, `ACP` v2, Task DAG IR, `.agents/`, and `WASI 0.3`. |
| **Governance / License** | Proprietary SaaS (`devin.ai`); `blockdiff` unlicensed. | `replit-agent`: proprietary. `openhands`: `MIT` + PolyForm. | `MIT` core repo with zero unlicensed companion code. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Engineering Manager** | Delegate parallel backlog PRs across isolated environments with visible cost tracking. | ACU burn varies sharply with retries and repo size; private code lives on vendor cloud. | Medium: team workflows and private `DeepWiki` indexes lock into paid plans. | Local Task DAGs + `5` SQLite cost breakers + offline `srx-index`. |
| **Onboarding Developer** | Map an unfamiliar repo's architecture quickly before planning edits. | Private `DeepWiki` indexing requires paid cloud accounts and uploads code externally. | Low: standard Git repos and `MCP` servers migrate cleanly. | Offline `srx-index` (`tree-sitter` + `SCIP` + PageRank + RRF `k=60`). |
| **Hybrid Local/Cloud Builder** | Plan locally and burst heavy parallel runs to isolated microVMs directly. | Cannot self-host `otterlink` hypervisor or audit closed desktop extensions. | Low: `Devin Local` uses open `ACP` patterns directly. | `FencedSessionPivot` + `Firecracker` / `srx-cluster` burst targets. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Devin | Current Mitigation | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `MCP` server impersonates `DeepWiki` or hijacks `Devin Local` `ACP`. | Proprietary desktop cloud control plane (`Undisclosed`). | Pin `srx-mcp` / `ACP` digests and pair endpoints with Ed25519 keys. |
| **Tampering** | Malicious task alters disk snapshots or pushes unreviewed parallel PRs. | Dedicated `otterlink` microVM isolation + `blockdiff` deltas. | Hash-chained `HolisticCheckpoint` WAL + sequential `Refinery` + `srx-oracle`. |
| **Repudiation** | Autonomous `SWE-2.1` bots consume ACUs and merge code with opaque logs. | Cloud ACU dashboards (`DeepWiki` cost breakdowns). | Local tamper-evident `srx-audit` WAL binding leases, spend, and receipts. |
| **Information Disclosure** | Private repos, secrets, and CI workflows live inside vendor-operated VMs. | Per-session microVM boundary on Cognition cloud infrastructure. | Keep repos local; inject scoped tokens strictly at host egress proxy. |
| **Denial of Service** | Stuck autonomous retry loops drain monthly ACU allowances rapidly. | Plan caps and `SWE-2`/Fusion routing tiers. | Five hard `srx-flow` circuit breakers halt runaway time, retries, and spend. |
| **Elevation of Privilege** | Compromised guest task breaks out of `Devin Local` onto host machine. | Cloud microVMs isolate remote tasks; local relies on `Devin Local`. | Uniform `Tier2OsSandbox` / `Tier1MicroVm` + `Cedar` rules locally. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stuck retry loop drains paid ACU quota** | High | High | Unexpected billing spike and halted team runs. | ACU dashboard jump after failed task retries. | Trip hard per-task SQLite cost/retry breakers in `srx-flow`. |
| **Cloud outage disconnects `otterlink` + `DeepWiki`** | Medium | Medium | Complete loss of parallel microVM runs and wiki queries. | Cloud API timeout inside web/desktop UI. | Keep `srx-index`, `srx-sandbox`, and `srx-llm` 100% functional offline. |
| **Unlicensed `blockdiff` code enters `MIT` repo** | Critical | Low | IP/copyright violation blocking permissive release. | Legal/license audit flagging unlicensed source. | Exclude `CognitionAI/blockdiff` strictly; write clean-room `MIT` code. |
| **Compliance rejects vendor source-code custody** | High | High | Regulated teams banned from Devin Cloud microVMs. | InfoSec vendor review rejection. | Deploy local-first `AirgapLocal` Sharbh or self-hosted `Firecracker`. |
| **Parallel bots collide on shared Git branch** | High | Medium | Conflicting PRs and broken target branch CI. | Merge conflict errors across open PRs. | Run sequential `Refinery` merge queue + blind `srx-oracle` gate. |
| **Opaque `/handoff` drops local state silently** | Medium | Low | Lost context when switching local <-> cloud sessions. | Missing tool logs or diverged diff after handoff. | Use two-phase `HolisticCheckpoint` WAL manifests on `FencedSessionPivot`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets engineering managers, AI-forward product teams, and enterprise VP buyers who delegate parallel backlog PRs across `devin.ai` cloud sessions. |
| **Positioning & Messaging** | Positions Devin as an autonomous AI software engineer across Devin Cloud, Devin Desktop (`Windsurf` plus `Devin Local` ACP), `DeepWiki`, and `Codemaps`. |
| **Distribution & Acquisition Channels** | Acquires users via `deepwiki.com` URL swaps on `github.com` repos, Devin CLI `/handoff` flows, Slack/GitHub PR hooks, and Windsurf IDE distribution. |
| **Pricing, Packaging & Monetization** | Sells tiered SaaS (`Free $0`, `Pro $20/mo`, `Max $200/mo`, `Teams $80/mo` min plus `$40/seat`) and Enterprise ACU contracts; ARR stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Converts free `DeepWiki` and low-tier users into `Teams` and Enterprise ACU accounts as parallel `SWE-2.1` bots consume `otterlink` microVMs. |
| **Ecosystem, Partnerships & Moats** | Builds lock-in around proprietary `otterlink` microVMs, `blockdiff` snapshot diffs, private `DeepWiki` indexes, `Codemaps` MCP, and the acquired `Windsurf` IDE base. |
| **Retention, Expansion & Risks** | Expands via Slack/PR bot loops and `SWE-2`/Fusion tiers, yet risks churn from variable ACU burn, `0%` air-gap parity, and remote source custody. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target `Teams` and Enterprise engineering leaders who hit unpredictable ACU quota spikes or fail InfoSec reviews over vendor custody of private repositories.
* **Migration and proof-of-value motion:** Run a pilot that pairs offline `srx-index` repo maps (`ADR-0002`, `ADR-0005`) with `srx-sandbox` microVMs (`ADR-0008`, `FF-SEC-002`). Add `FencedSessionPivot` and `5` SQLite cost breakers in `srx-flow` (`ADR-0003`, `ADR-0006`).
* **Counter-messaging:** Replace proprietary `otterlink` lock-in, unlicensed `blockdiff` code, and metered ACU bills with an `MIT` local-first ADE. Deliver `100%` air-gapped execution at `$0` SaaS seat cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Dedicated microVM isolation per session prevents cross-task filesystem contamination.
* Block-level snapshot diffs accelerate pause/resume and post-hoc review of disk mutations.
* Manager-worker delegation and bidirectional `/handoff` scale parallel worktree execution cleanly.

### How Sharbh Outperforms or Uses It

* **Open local-first microVM + Tier 2 isolation (`srx-sandbox`):** Pairs fast Tier 2 OS confinement (`Landlock`/`seccomp` / Seatbelt) with optional Tier 1 microVMs (`Firecracker` / `apple/containerization`) and zero proprietary `otterlink` lock-in (`ADR-0001`, `ADR-0004`, `FF-SEC-002`).
* **Local-first repo maps (`srx-index`):** Replaces hosted DeepWiki with offline pure-Rust `tree-sitter` + `SCIP` + PageRank + hybrid BM25/vector RRF (`k=60`) (`ADR-0002`, `ADR-0005`).
* **Deterministic Task DAG + Refinery:** Runs parallel manager-worker leases under SQLite circuit breakers and `HolisticCheckpoint` rollback manifests without ACU SaaS billing (`ADR-0003`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never tie autonomous microVM orchestration or snapshot diffing to proprietary ACU cloud billing.
* Never reuse or copy code from unlicensed repositories (`CognitionAI/blockdiff`).
* Never ship an IDE/ADE requiring vendor cloud servers for basic repository mapping.

---

## Primary Sources

* [Devin Official Site](https://devin.ai)
* [Devin Pricing](https://devin.ai/pricing)
* [DeepWiki Official Site](https://deepwiki.com)
* [CognitionAI/blockdiff (Unlicensed Reference)](https://github.com/CognitionAI/blockdiff)

---

## Cross-References

* [Windsurf Dossier](../windsurf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
