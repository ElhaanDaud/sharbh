# Mergify

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Mergifyio/mergify](https://github.com/Mergifyio/mergify)
* **Access & License:** **Proprietary core engine** (removed from `Mergifyio/mergify` in mid-2022); commercial SaaS GitHub App / **Mergify Enterprise Server** (free OSS tier); auxiliary CLI helpers carry **`Apache-2.0`**
* **Language / Stack:** Closed-source backend service + **`.mergify.yml`** declarative rulesets + GitHub App APIs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Mergify**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Mergifyio/mergify` | SPDX `Apache-2.0` | release `5.0.0` | stars `341` | pushed `2023-09-07` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Mergify (`Mergifyio/mergify`) automates high-throughput GitHub pull-request landing through **speculative parallel merge queues**, **dynamic batching**, **automatic bisection**, and declarative **`.mergify.yml`** rules so concurrent human and AI PRs cannot break `main`.

* **Speculative parallel checks:** Tests queued PR `#2` optimistically against `main + PR #1` in parallel before PR `#1` finishes merging, cutting serial queue wait times.
* **Speculation depth (`max_parallel_checks`):** Caps how far ahead the queue runs speculative checks (e.g., depth `3` or `5`) to balance throughput against wasted CI compute on early failures.
* **Dynamic batching (`batch_size`):** Groups multiple PRs into one combined CI verification run and merges all passing PRs atomically when green.
* **Automatic batch bisection:** Splits failing batches automatically to isolate and evict only the offending pull request while letting healthy PRs land.
* **`Fail First` bisection optimization:** Prioritizes re-running the exact tests that failed inside the batch first to shorten eviction time and save runner minutes.
* **Declarative `.mergify.yml` config:** Configures `queue_rules`, `priority_rules`, `queue_conditions`, `merge_conditions`, and merge strategies (`merge`, `squash`, `rebase`, `merge-batch`).
* **Multiple prioritized queues:** Separates critical hotfixes from automated dependency bumps so urgent fixes jump ahead cleanly.
* **Monorepo scope partitioning:** Filters triggers and required checks to impacted sub-projects so unrelated crates or services avoid blocking each other.
* **Queue analytics dashboards:** Tracks queue wait times, batch efficiency, failure rates, and CI compute burn across high-velocity teams.
* **Mid-2022 closed-source split:** Pulled core merge-queue source out of public `Mergifyio/mergify` (`5.0.0` legacy repo frozen `2023-09-07`), leaving only SaaS/Enterprise Server plus small `Apache-2.0` helpers.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Auxiliary helpers | Minor `Apache-2.0` CLI/action helpers; core engine is remote SaaS/server. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No local desktop app. |
| IDE | Not shipped | No editor extension or local worktree integration. |
| Web | Primary (SaaS) | GitHub App dashboard, queue visualization, and analytics console. |
| Mobile | Not shipped | No native mobile app. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Repository config (`.mergify.yml`):** Key blocks include `queue_rules`, `priority_rules`, `batch_size`, `max_parallel_checks`, `queue_conditions`, and `merge_conditions`.
* **Merge methods:** Supports `merge`, `squash`, `rebase`, and `merge-batch` strategies per queue.
* **Legacy repo status:** Public `Mergifyio/mergify` reflects frozen `5.0.0` (`2023-09-07`), not the active proprietary SaaS engine.

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **Legacy repo baseline:** Public `Mergifyio/mergify` `5.0.0` holds `341` GitHub stars (last pushed `2023-09-07`).
* **Queue tuning knobs:** Commonly configured with `max_parallel_checks` of `3`–`5` alongside dynamic `batch_size` to reduce total CI minutes.
* **Measured local parity:** No open benchmarks exist for closed-source post-2022 Mergify cores (`unmeasured` local-worktree queue latency since Mergify requires GitHub webhooks).

---

## Architectural Trade-offs, Security & User Pain Points

* **Closed-source core since mid-2022:** Removing core source from `Mergifyio/mergify` blocks auditing, self-hosted OSS forks, and permissive code reuse.
* **GitHub SaaS lock-in:** Requires GitHub cloud APIs and App installation—zero offline operation, zero local Git worktrees, and zero Jujutsu (`jj`) support.
* **Late post-push feedback:** Catching semantic merge conflicts only after pushing remote PRs stalls fast parallel multi-agent loops running on local CoW worktrees.
* **Wasted speculative CI minutes:** High `max_parallel_checks` values burn expensive remote runner minutes whenever the head PR fails.
* **Public SPDX confusion:** Frozen `Mergifyio/mergify` still advertises `SPDX Apache-2.0` despite the active product core being proprietary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved speculative parallel checks, dynamic batching, and `Fail First` bisection keep `main` green under heavy concurrent human and agent PR traffic.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust Refinery queue (`Supersede`):** Clean-room implements sequential and speculative merge queues, batching, and automatic bisection directly inside **Refinery** (`srx-vcs` + `srx-kernel`) under `MIT`—operating locally over Git/Jujutsu CoW worktrees.
* **Shared local compilation caches:** Invokes `sccache` (`CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS`), `cargo-nextest`, `cargo test --doc`, and affected-target DAG queries before pushing anything to a remote forge.
* **`VerificationEnvelope` gates:** Enforces structured unit, doctest, static, and `Cedar` policy receipts automatically—working fully offline on air-gapped laptops.

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on closed-source merge-queue cores removed from public repositories.
* Requiring GitHub SaaS webhooks just to verify and integrate parallel local agent branches.
* Leaving local multi-agent worktrees without a deterministic verify-before-merge gate.

---

## Primary Sources

* [Mergifyio/mergify GitHub repository (legacy)](https://github.com/Mergifyio/mergify)
* [Mergify official merge queue documentation](https://docs.mergify.com/merge-queue/)
* [Mergify speculative checks and batching guide](https://docs.mergify.com/merge-queue/batches/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
