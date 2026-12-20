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

* **Bidirectional `/handoff`:** Moves live coding sessions back and forth between local machines (`Devin Local` ACP) and remote cloud microVMs seamlessly.
* **DeepWiki shortcut (`deepwiki.com`):** Replacing `github.com` with `deepwiki.com` opens an auto-indexed repository architecture wiki, component map, and MCP server (`DeepWiki` also reports ACU cost breakdowns inside Devin).
* **SWE-2 / Fusion cost optimization:** Newer Devin model/routing tiers cut per-task ACU burn compared to early Devin releases.
* **Unlicensed `blockdiff` companion:** `CognitionAI/blockdiff` publishes block-level diff tooling without an explicit OSI license (effectively all-rights-reserved).

---

## Core Concepts and Technical Mechanisms

* **Dedicated microVM per session (`otterlink`):** Gives every autonomous agent task its own kernel, filesystem, and network boundary to eliminate cross-task contamination.
* **Block-level snapshot diffs (`blockdiff`):** Captures disk and memory snapshot deltas for fast pause/resume and reproducible environment inspection.
* **Manager-worker multi-agent topology:** Coordinates parallel SWE-2.1 / Devin Bots across separate Git worktrees under centralized task orchestration.
* **Automated repo wikis (`DeepWiki` + `Codemaps`):** Generates architectural maps and structural overviews exposed over MCP for faster onboarding and retrieval.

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
