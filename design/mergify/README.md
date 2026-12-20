# Mergify

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Mergifyio/mergify](https://github.com/Mergifyio/mergify)
* **Access & License:** **Proprietary** closed-source core engine (removed from `Mergifyio/mergify` in mid-2022); delivered as commercial SaaS GitHub App / Enterprise Server (free tier for open-source repos); auxiliary CLI tools, browser extensions, and helper actions carry **Apache-2.0**
* **Language / Stack:** Closed-source backend service (core implementation language not publicly verified post-2022 removal); GitHub-centric rulesets and API integrations
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Mergify**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Mergifyio/mergify` | SPDX `Apache-2.0` | release `5.0.0` | stars `341` | pushed `2023-09-07` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Mergify automates high-throughput pull-request landing by managing speculative, batched merge queues so concurrent human and AI PRs cannot silently break `main`.

* **Speculative Parallel Merge Queues:** Evaluates queued PRs optimistically against predicted merge commits stacked ahead of them, cutting linear wait time when earlier PRs pass.
* **Dynamic Batching & Bisection:** Groups multiple PRs into single CI verification batches to lower compute cost, automatically bisecting and evicting offending PRs when a batch fails.
* **Monorepo Scoping & Merge Protections:** Filters queue triggers and required checks to impacted scopes so unrelated sub-projects do not block each other.

---

## Architectural Trade-offs & Limitations

* **Closed-Source Core Since 2022:** Although auxiliary helpers are `Apache-2.0`, the core merge-queue engine was pulled from public source in mid-2022, disqualifying any auditing or permissive code reuse.
* **GitHub SaaS Lock-In:** Requires GitHub cloud APIs and GitHub App installation, offering zero support for local-first Git worktrees, offline development, or non-GitHub VCS backends (such as local `jj`).
* **Late Post-Push Feedback Loop:** Catching semantic conflicts only after pushing PRs to a remote GitHub forge slows down multi-agent parallel loops operating on local APFS/Linux CoW worktrees.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved that speculative parallel evaluation, dynamic batching, and automatic batch bisection are essential to keep `main` green under high-volume concurrent PR traffic (especially multi-agent fleets).
* Scopes queue checks to affected monorepo targets rather than blocking on unrelated packages.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust Refinery merge queue:** Sharbh clean-room implements sequential and speculative merge queues, batching, and automatic bisection directly inside **Refinery** (`srx-vcs` + `srx-kernel`) operating locally over Git/Jujutsu worktrees — eliminating GitHub SaaS lock-in and closed-source dependencies.
* **Shared local compilation & test caches:** Refinery invokes `sccache` (with `CARGO_INCREMENTAL=0` and `SCCACHE_BASEDIRS`), `cargo-nextest` (plus `cargo test --doc`), and affected-target DAG queries natively on local CoW worktrees before anything is ever pushed to a remote forge.
* **Unified `VerificationEnvelope` & policy gate:** Every queued agent change carries cryptographic/structured evidence (unit tests, doctests, static checks, optional Strobe benchmarks, and `Cedar` policy passes) so Refinery refuses unverified merges automatically.
* **Offline-first operation:** Works identically on air-gapped laptops, solo multi-agent swarms, or enterprise clusters without waiting on a third-party GitHub App webhook queue.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source core merge-queue engines removed from public auditability.
* Requiring GitHub SaaS webhooks and remote PR round-trips just to integrate parallel local agent branches.
* Leaving local multi-agent worktrees without a deterministic local merge gate.
* All design inside Refinery is clean-room from public queueing/bisection theory; zero Mergify source or proprietary schemas are used.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
