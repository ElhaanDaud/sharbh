# Turborepo

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [vercel/turborepo](https://github.com/vercel/turborepo)
* **Access & License:** **MIT** *(Vercel Remote Cache is an optional managed SaaS; HTTP remote cache protocol is also self-hostable)*
* **Language / Stack:** **Rust** core CLI and task runner (migrated from Go) + JS/TS workspace package tooling
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Turborepo**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/turborepo` | SPDX `MIT` | release `v2.11.17` | stars `31,491` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Turborepo is Vercel's `MIT`-licensed monorepo task runner written in Rust, designed for deterministic DAG execution and artifact caching across JS/TS (and hybrid Cargo) workspaces.

* **Content-Addressed `turbo.json` Task DAG:** Hashes declared task inputs, env vars, and upstream dependency outputs to replay cached build/lint/test artifacts across parallel Git worktrees locally or over a self-hostable HTTP remote cache protocol.
* **Agent-Friendly Metadata & Guidance:** Supports task-level `"description"` fields in `turbo.json` for agent comprehension, version-matched `AGENTS.md` guidance (`agentGuidance: true`), `turbo docs "<topic>"`, and an official Agent Skill (`npx skills add vercel/turborepo`).
* **Hybrid Cargo Support:** Includes experimental/native structural support for Cargo workspaces alongside JS/TS packages.

---

## Architectural Trade-offs & Limitations

* **Task-Level vs Hermetic Caching:** Unlike Buck2 or Bazel, Turborepo caches task outputs based on manual `turbo.json` declarations rather than compiler-level hermetic sandboxing; omitted inputs or env vars cause stale cache hits.
* **No Official First-Party MCP Server:** As of December 2026, Vercel does not maintain an official standalone `turbo-mcp` binary (only monorepo examples under `examples/with-mcp-servers`).
* **Optional Managed Cloud Defaults:** Remote caching defaults to Vercel's managed SaaS unless explicitly configured to target a self-hosted HTTP remote cache endpoint.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, `MIT`-licensed CLI delivering fast, low-overhead DAG task caching for JS/TS and hybrid monorepos.
* Practical agent ergonomics via `turbo.json` task descriptions, version-matched `AGENTS.md` guidance, and a self-hostable HTTP remote cache protocol.

### How Sharbh Outperforms or Uses It
* **Opaque external CLI `Interop`:** For JS/TS or hybrid workspaces adopting Turborepo, Sharbh invokes `turbo` out-of-process from `srx-verify` and Refinery — zero Turborepo crate internals enter `srxd`.
* **Self-hosted / policy-gated remote cache:** Outbound remote cache traffic traverses Sharbh's host credential-injecting egress proxy and `Cedar` policies, defaulting to local-only disk caching when offline or targeting a self-hosted HTTP cache rather than Vercel Cloud.
* **Paired with Rust-native tools:** Hybrid repos still delegate Rust compilation/testing to `sccache` (`CARGO_INCREMENTAL=0` + `SCCACHE_BASEDIRS`) and `cargo-nextest` (+ `cargo test --doc`) for compiler-level fidelity.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on manual `turbo.json` input lists as a substitute for hermetic compiler caching or OS sandboxing.
* Defaulting remote cache egress to a third-party cloud provider without explicit user policy.
* Inventing wrapper-specific MCP glue when the underlying `turbo` CLI + `AGENTS.md` contract works cleanly out-of-process.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
