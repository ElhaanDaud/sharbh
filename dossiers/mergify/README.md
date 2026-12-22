# Mergify

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Mergifyio/mergify](https://github.com/Mergifyio/mergify)
* **Access & License:** **Proprietary core engine** (removed from `Mergifyio/mergify` in mid-2022); commercial SaaS GitHub App / **Mergify Enterprise Server** (free OSS tier); auxiliary CLI helpers carry **`Apache-2.0`**
* **Language / Stack:** Closed-source backend service + **`.mergify.yml`** declarative rulesets + GitHub App APIs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Mergify**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Mergifyio/mergify` | SPDX `Apache-2.0` | release `5.0.0` | stars `341` | pushed `2023-09-07` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Minor `Apache-2.0` CLI/action helpers; core merge queue runs remotely as SaaS or Enterprise Server. |
| **TUI** | None | No interactive terminal UI ships. |
| **Desktop GUI** | None | No local desktop app ships. |
| **IDE** | None | No editor extension or local worktree integration ships. |
| **Web** | Full | Primary GitHub App SaaS dashboard, queue view, and analytics console. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet interface ships. |
| **TV** | None | No TV interface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Repository config (`.mergify.yml`):** Defines `queue_rules`, `priority_rules`, `batch_size`, `max_parallel_checks`, `queue_conditions`, and `merge_conditions`.
* **Merge strategies:** Supports `merge`, `squash`, `rebase`, and `merge-batch` per queue.
* **Legacy repo status:** Public `Mergifyio/mergify` reflects frozen `5.0.0` (`2023-09-07`), not the active proprietary SaaS engine.

---

## Core Concepts & Technical Mechanisms

Mergify (`Mergifyio/mergify`) automates high-throughput GitHub pull-request landing through **speculative parallel merge queues**, **dynamic batching**, **automatic bisection**, and **`.mergify.yml`** rules so concurrent human and AI PRs cannot break `main`.

* **Speculative parallel checks:** Tests queued PR `#2` optimistically against `main + PR #1` before PR `#1` merges, cutting serial queue wait times.
* **Speculation depth (`max_parallel_checks`):** Caps concurrent speculative runs (for example depth `3` or `5`) to balance speed against wasted `CI` compute.
* **Dynamic batching (`batch_size`):** Groups multiple PRs into one combined `CI` check and merges passing batches atomically.
* **Automatic batch bisection:** Splits failing batches to isolate and evict only offending PRs while healthy PRs land.
* **`Fail First` bisection optimization:** Re-runs failing tests first inside split batches to shorten eviction latency and save runner minutes.
* **Declarative `.mergify.yml` rules:** Configures `queue_rules`, `priority_rules`, `queue_conditions`, `merge_conditions`, and strategies (`merge`, `squash`, `rebase`, `merge-batch`).
* **Multiple prioritized queues:** Separates urgent hotfixes from automated dependency bumps so critical fixes jump ahead cleanly.
* **Monorepo scope partitioning:** Filters triggers and required checks to impacted sub-projects to reduce cross-team blocking.
* **Queue analytics dashboards:** Tracks queue wait times, batch efficiency, failure rates, and `CI` compute burn across teams.
* **Mid-2022 closed-source split:** Removed core engine code from public `Mergifyio/mergify` (`5.0.0` frozen `2023-09-07`), leaving SaaS/Enterprise plus minor `Apache-2.0` helpers.

```mermaid
flowchart LR
    PRs["Concurrent Human / Agent PRs (GitHub)"] --> Rules[".mergify.yml (queue_rules / priority_rules)"]
    Rules --> Spec["Speculative Parallel Queue (max_parallel_checks)"]
    Spec --> Batch["Dynamic Batching (batch_size)"]
    Batch --> CI["GitHub CI Runners"]
    CI -. "Failure" .-> Bisect["Auto Bisection + Fail First"]
    Bisect --> Evict["Evict Offending PR"]
    CI --> Main["Atomic Land to main"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Mid-2022 license/source split** | Pulled core merge-queue engine out of public `Mergifyio/mergify`. | Blocked public auditing, OSS forks, and permissive code reuse. |
| **`5.0.0` legacy repo (`2023-09-07`)** | Frozen public repo at `341` stars still showing SPDX `Apache-2.0`. | Causes licensing confusion relative to proprietary active SaaS core. |
| **SaaS `Fail First` & batching** | Added speculative queues, dynamic `batch_size`, and `Fail First` bisection in hosted product. | Validated high-throughput PR landing algorithms for concurrent teams. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Block | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `queue_rules` / `priority_rules` | `.mergify.yml` | Defines queue ordering, hotfix precedence, and merge strategies. |
| `max_parallel_checks` | `.mergify.yml` | Caps speculative depth (commonly `3`–`5`) to limit wasted CI compute. |
| `batch_size` | `.mergify.yml` | Sets number of PRs verified together inside one combined run. |
| `queue_conditions` / `merge_conditions` | `.mergify.yml` | Gates queue entry and final atomic land rules. |

---

## Developer Workflow Analysis

1. **Author `.mergify.yml`:** Team declares queue priorities, speculation depth, batch size, and required GitHub checks.
2. **Submit concurrent PRs:** Humans and agents push branches to GitHub and request queue entry.
3. **Run speculative batches:** Hosted GitHub App creates speculative draft branches and triggers CI runners.
4. **Bisect failures:** On batch failure, `Fail First` bisection isolates and evicts the offending PR.
5. **Land healthy batch:** Remaining green PRs merge atomically into `main`.

---

## Empirical Metrics and Benchmarks

* **Legacy repo baseline:** Frozen public `Mergifyio/mergify` `5.0.0` holds `341` GitHub stars (pushed `2023-09-07`).
* **Common tuning knobs:** Frequently configured with `max_parallel_checks` `3`–`5` alongside dynamic `batch_size`.
* **Local queue latency & RSS:** No open benchmarks exist for closed post-2022 cores (`Unmeasured`; requires GitHub webhooks).
* **Enterprise pricing:** Commercial seat/repo pricing remains `Undisclosed` in this snapshot.

---

## Security Posture, CVEs, and User Pain Points

* **Closed core since mid-2022:** Blocks source auditing, self-hosted OSS forks, and permissive reuse.
* **GitHub SaaS lock-in:** Requires cloud webhooks and GitHub App installation—no offline work, local worktrees, or Jujutsu (`jj`) support.
* **Late post-push conflict feedback:** Semantic merge failures surface only after pushing PRs, stalling parallel local agent loops.
* **Wasted speculative CI minutes:** High `max_parallel_checks` burns runner minutes whenever the head PR fails.
* **Public SPDX mismatch:** Frozen repo still advertises `Apache-2.0` despite the active product core being proprietary.
* **CVE record:** No verified public CVE advisory appeared in this snapshot (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Proven speculative parallel checks, dynamic batching, and `Fail First` bisection keep `main` green under heavy PR traffic. |
| **Weaknesses** | Closed proprietary core since mid-2022; GitHub SaaS lock-in; zero local offline/worktree/Jujutsu support; wasted speculative CI on head failures. |
| **Opportunities** | Local parallel agent swarms need deterministic verify-before-merge queues running before any remote push. |
| **Threats** | Pure-Rust local queues (**Refinery** in `srx-vcs` + `srx-kernel`) run offline over CoW worktrees with shared `sccache` and zero SaaS fees. |

### Strategic Takeaways

* Replicate speculative queueing, dynamic batching, and `Fail First` bisection clean-room inside pure-Rust `MIT` **Refinery**.
* Keep merge gating strictly local-first before remote push so agents fix conflicts inside seconds without CI webhook delays.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Mergify (SaaS / Enterprise)** | Proprietary core (helpers `Apache-2.0`) | Remote GitHub App; zero offline `Airgap-Local` mode | Commercial pricing `Undisclosed`; GitHub webhook lock-in |
| **GitHub native merge queue** | Proprietary GitHub feature | Remote SaaS only; no local worktree DAG | Requires GitHub Enterprise/org tier |
| **Sharbh Refinery (`srx-vcs`)** | Pure-Rust **`MIT`** local engine | Local CoW worktrees + `sccache`; full `Airgap-Local` support | Zero license cost; eliminates wasted remote CI minutes |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Monorepo release lead** | Keep `main` green under high concurrent PR velocity without serial waits. | Moderate switching cost: translate `.mergify.yml` rules to Refinery policy TOML. |
| **Multi-agent ADE operator** | Verify and merge parallel local agent worktrees before pushing remotely. | Strong push away from remote webhook queues toward local Refinery queues. |
| **Compliance / OSS maintainer** | Audit the merge-queue code protecting protected branches. | Hard blocker in closed post-2022 Mergify; satisfied by auditable `MIT` `srx-vcs`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Mergify | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | GitHub App webhook tokens govern privileged merges to `main`. | Require signed local `VerificationEnvelope` and SSH-signed commits. |
| **Tampering** | Closed SaaS core prevents independent verification of merge checks. | Run auditable pure-Rust **Refinery** checks locally before push. |
| **Repudiation** | Remote queue logs sit outside local Git `ChangeId` attestations. | Record batch verdicts and bisect history in `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Third-party GitHub App receives broad repo metadata and check logs. | Keep verification local-first inside `Airgap-Local` mode. |
| **Denial of Service** | Flaky head PRs trigger repeated speculative CI rebuild storms. | Use `Fail First` bisection + local `sccache` + step caps in Refinery. |
| **Elevation of Privilege** | Over-scoped App permissions can bypass manual human approvals. | Enforce `Cedar` default-deny branch protection before landing. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Head PR fails and invalidates deep batch** | Medium | High | CI batch fail | Run `Fail First` bisection and cap `max_parallel_checks`. |
| **Semantic merge conflict misses pre-push** | High | Medium | Post-push break | Verify combined-wave rehearsal locally in **Refinery**. |
| **GitHub SaaS outage halts merges** | Medium | Low | Webhook timeout | Keep local **Refinery** verification working offline. |
| **License confusion from frozen `5.0.0` repo** | Low | Medium | Legal audit | Never depend on `Mergifyio/mergify` code; build clean-room `MIT`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering release leads and platform teams on high-velocity GitHub monorepos with concurrent human and agent pull-request traffic. |
| **Positioning & Messaging** | Automated GitHub merge-queue SaaS with speculative parallel checks, dynamic `batch_size`, and `Fail First` bisection to keep `main` green. |
| **Distribution & Acquisition Channels** | GitHub App marketplace listing, `docs.mergify.com`, enterprise direct sales, and legacy `Mergifyio/mergify` repo (`341` stars, frozen `5.0.0`). |
| **Pricing, Packaging & Monetization** | Closed proprietary SaaS and `Mergify Enterprise Server` with a free OSS tier and `Apache-2.0` helpers. Paid seat/repo rates remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Product-led GitHub App install with `.mergify.yml` (`queue_rules`, `max_parallel_checks`), then expansion into Enterprise Server and queue analytics. |
| **Ecosystem, Partnerships & Moats** | Deep GitHub API workflow lock-in, declarative `.mergify.yml` rulesets, prioritized hotfix queues, and monorepo scope partitioning. |
| **Retention, Expansion & Risks** | Mid-2022 closed-source split blocks compliance audits. GitHub webhook lock-in and wasted CI minutes on head PR failures push teams toward local checks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target multi-agent and monorepo teams hit by wasted remote CI runner minutes, closed-core audit blockers, and slow post-push conflict feedback.
* **Migration and proof-of-value:** Translate `.mergify.yml` `queue_rules` and `priority_rules` into `MIT` **Refinery** (`srx-vcs` + `srx-kernel`). Run over CoW Git/Jujutsu worktrees with shared `sccache`, `cargo-nextest`, `VerificationEnvelope`, and `srx-audit.db` (`ADR-0001`–`ADR-0008`, `FF-VCS-002`).
* **Counter-messaging:** Verify speculative batches and run `Fail First` bisection locally in `Airgap-Local` mode before remote push, with zero SaaS fees or webhook lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved speculative parallel checks, dynamic batching, and `Fail First` bisection keep `main` green under heavy concurrent human and agent PR traffic.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust Refinery queue (`Supersede`):** Clean-room implements sequential and speculative merge queues, batching, and automatic bisection inside **Refinery** (`srx-vcs` + `srx-kernel`) under `MIT`—operating locally over Git/Jujutsu CoW worktrees (`ADR-0001`, `ADR-0003`, `FF-VCS-002`).
* **Shared local build caches:** Invokes `sccache` (`CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS`), `cargo-nextest`, `cargo test --doc`, and affected-target DAG queries before pushing remotely (`ADR-0002`, `ADR-0006`).
* **`VerificationEnvelope` gates:** Enforces structured unit, doctest, static, and `Cedar` policy receipts automatically—working offline on air-gapped laptops (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on closed-source merge-queue cores removed from public repositories.
* Never require GitHub SaaS webhooks just to verify and integrate parallel local agent branches.
* Never leave local multi-agent worktrees without a deterministic verify-before-merge gate.

---

## Primary Sources

* [Mergifyio/mergify GitHub repository (legacy)](https://github.com/Mergifyio/mergify)
* [Mergify official merge queue documentation](https://docs.mergify.com/merge-queue/)
* [Mergify speculative checks and batching guide](https://docs.mergify.com/merge-queue/batches/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
