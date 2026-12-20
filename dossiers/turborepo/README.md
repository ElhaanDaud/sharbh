# Turborepo

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [vercel/turborepo](https://github.com/vercel/turborepo)
* **Access & License:** Open-source, **MIT** (Vercel Remote Cache is optional commercial SaaS; HTTP remote cache protocol is self-hostable)
* **Language / Stack:** **Rust** core CLI and task DAG runner (migrated from Go) plus JS/TS workspace and Cargo `.d` dependency-info support
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Turborepo**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/turborepo` | SPDX `MIT` | release `v2.11.17` | stars `31,491` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Turborepo (`v2.11.17`) is Vercel's `MIT`-licensed Rust monorepo task runner executing content-addressed task DAGs with local and HTTP remote artifact caching across JS/TS and hybrid Cargo workspaces.

* **Content-addressed `turbo.json` DAG:** Hashes declared `inputs` (`$TURBO_DEFAULT$`, `.env*`), task flags, and upstream outputs (`^build`) to replay cached artifacts across parallel worktrees.
* **Signed remote cache:** Setting `remoteCache.signature: true` in `turbo.json` signs uploads with `TURBO_REMOTE_CACHE_SIGNATURE_KEY` to prevent cache-poisoning attacks in shared CI.
* **Cargo workspace awareness:** Reads Cargo `.d` dependency-info files to hash inputs/outputs accurately while skipping volatile incremental `target/` state.
* **Agent-friendly metadata:** Supports task-level `"description"` fields in `turbo.json`, version-matched `AGENTS.md` guidance (`agentGuidance: true` pointing at `node_modules/turbo/docs/README.md`), and `turbo docs "<topic>"`.
* **Official Agent Skill:** Ships `npx skills add vercel/turborepo` so coding agents read exact version-matched schema docs instead of stale web guesses.
* **Self-hostable HTTP cache protocol:** Any custom cache server implementing the open REST spec works offline or on-prem via `TURBO_API`, `TURBO_TOKEN`, and `TURBO_TEAM`.
* **Rust-rewritten core:** Multi-threaded native hashing and lockfile parsing replaced the original Go CLI for lower startup and graph latency.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `turbo run`, `turbo build`, `turbo prune`, `turbo ls`, `turbo query`, and `turbo docs`. |
| TUI | Full | Interactive terminal task UI showing per-package logs, status spinners, and live timings. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | JSON schema validation for `turbo.json` plus bundled `AGENTS.md` and Agent Skill packs. |
| Web | Partial | Commercial Vercel Remote Cache analytics dashboard externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Cache signing key:** `TURBO_REMOTE_CACHE_SIGNATURE_KEY` enforces HMAC artifact signing when `remoteCache.signature: true` is active.
* **CI auth variables:** `TURBO_TOKEN` and `TURBO_TEAM` configure non-interactive remote cache auth without running `turbo login`.
* **Local-only mode:** `--cache=local:` or `TURBO_REMOTE_CACHE_READ_ONLY` keeps offline worktrees from pushing artifacts remotely.
* **No official MCP binary:** No standalone first-party `turbo-mcp` ships (only reference examples under `examples/with-mcp-servers`).

---

## Architecture

```mermaid
flowchart LR
  Verify["srx-verify / Refinery"] --> Turbo["External turbo CLI (Rust DAG Runner, MIT)"]
  Turbo --> Hash["Input Hashing (turbo.json + Cargo .d Files)"]
  Hash --> Local["Local Disk Cache (Offline Default)"]
  Hash --> Proxy["Host Egress Proxy (Optional Self-Hosted HTTP Cache)"]
  Verify --> Rust["sccache + cargo-nextest + cargo test --doc"]
```

* Pairing `turbo` out-of-process with `sccache` and `cargo-nextest` gives hybrid monorepos fast DAG caching without trusting manual `turbo.json` input lists for hermeticity.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `31,491` GitHub stars, release `v2.11.17`, pushed `2026-12-20`, SPDX license `MIT` (`vercel/turborepo`).
* **Language stack:** Pure-Rust CLI core running natively on macOS and Linux.
* **Benchmark note:** Sharbh contains no measured cache-hit latency comparison between `turbo` Cargo caching and `sccache` + `CARGO_INCREMENTAL=0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-hermetic manual inputs:** Unlike `Buck2` or `Bazel`, omitted files or environment variables inside `turbo.json` trigger silent stale cache hits.
* **No official MCP server:** Relies on CLI invocations and version-matched `AGENTS.md` / Agent Skill files rather than a dedicated MCP daemon.
* **Cloud-default remote caching:** Managed defaults lean toward Vercel Cloud unless explicitly redirected to self-hosted HTTP caches.
* **Unsigned cache-poisoning risk:** Omitting `remoteCache.signature: true` allows tampered shared-CI cache entries to poison downstream builds.
* **Rust parity gap:** Hybrid repos still need `sccache` and `cargo-nextest` (+ `cargo test --doc`) for full compiler-level fidelity.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, `MIT`-licensed monorepo DAG runner with signed remote caching and clean Cargo `.d` awareness.
* Strong agent ergonomics via task descriptions, version-matched `AGENTS.md`, `turbo docs`, and official Agent Skill packs.

### How Sharbh Outperforms or Uses It
* **Opaque external CLI `Interop`:** `srx-verify` and Refinery invoke `turbo` out-of-process without embedding Turborepo internals in `srxd`.
* **Local-first and signed cache egress:** Defaults to local disk cache offline; routes optional self-hosted HTTP remote cache calls through the host egress proxy and `Cedar` policies.
* **Hybrid Rust pairing:** Delegates pure-Rust compilation and testing to `sccache` (`CARGO_INCREMENTAL=0` + `SCCACHE_BASEDIRS`) and `cargo-nextest` + `cargo test --doc`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No treating manual `turbo.json` input lists as hermetic sandboxing.
* No default remote-cache egress to third-party clouds without explicit user policy.
* No redundant wrapper MCP glue where `turbo` CLI + `AGENTS.md` already work cleanly.

---

## Primary Sources

* [vercel/turborepo GitHub repository](https://github.com/vercel/turborepo)
* [Turborepo official documentation](https://turborepo.dev/docs)
* [Turborepo remote caching guide](https://turborepo.dev/docs/core-concepts/remote-caching)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
