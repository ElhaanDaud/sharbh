# Dependabot

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dependabot/dependabot-core](https://github.com/dependabot/dependabot-core)
* **Access & License:** `dependabot/dependabot-core` **MIT** (owned by GitHub); hosted GitHub Dependabot service **Proprietary**
* **Language / Stack:** **Ruby** (`dependabot-core`), typically containerized per package ecosystem updater
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dependabot (`dependabot-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dependabot/dependabot-core` | SPDX `MIT` | release `v0.409.0` | stars `5,911` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dependabot automates outdated and vulnerable dependency updates across 30+ package ecosystems using declarative `dependabot.yml` rules.

* **Ecosystem Updater Coverage:** Handles Cargo, npm, Bundler, pip, Maven, Go, Docker, GitHub Actions, and other manifests via isolated per-ecosystem Ruby updaters.
* **Security & Lockfile PR Workflows:** Pairs version resolution with advisory databases to open targeted update pull requests and rebase stale bumps.
* **Dual Delivery Model:** Available zero-config inside GitHub's proprietary hosted service or self-hosted via the `MIT`-licensed `dependabot-core` engine.

---

## Architectural Trade-offs & Limitations

* **Heavy Ruby + Container-per-Ecosystem Footprint:** Running Ruby plus separate ecosystem containers makes local embedding impractical inside a lightweight pure-Rust ADE.
* **GitHub-Centric UX:** Zero-config automation is tightly coupled to GitHub PRs and advisories; running `dependabot-core` standalone outside GitHub requires substantial orchestration glue.
* **Forge-Only Workflow:** Operates around remote pull-request cycles rather than local-first Git worktree verification lanes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broad `MIT`-licensed updater library spanning 30+ package managers, backed by GitHub's widely adopted `dependabot.yml` standard.
* Predictable automated security patching for teams already operating on GitHub.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh never embeds Ruby or `dependabot-core` containers into `srxd`. Teams can consume Dependabot PRs via `srx-vcs` or invoke containerized `dependabot-core` CLI jobs optionally inside isolated CI/worker lanes.
* **Local Rust vulnerability checks first:** For Rust workspaces, Sharbh's local verification lanes can run native Rust advisory/license audits (such as `cargo-deny` / `cargo-audit` patterns) locally offline without spinning up Ruby containers or pushing PRs to GitHub.
* **Policy-gated upgrades:** Dependency bump branches pass through Sharbh's local Refinery (`sccache` + `cargo-nextest` + `cargo test --doc` + `VerificationEnvelope`) before merge, catching breaking transitive updates locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Ruby interpreters or container-per-ecosystem updater stacks inside Sharbh's core `MIT` binary.
* Coupling dependency-update hygiene strictly to hosted GitHub PR pipelines.
* Accepting automated dependency bumps without full local build/test/license verification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
