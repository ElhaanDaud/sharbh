# Earthly (`earthly/earthly`)

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [earthly/earthly](https://github.com/earthly/earthly) | [Earthly Lunar](https://earthly.dev)
* **Access & License:** **`MPL-2.0`** (weak file-level copyleft; upstream active Earthly Build development ended and **Earthly Cloud / Satellites shut down July 16, 2025**; community fork `EarthBuild/earthbuild` and pivot product Earthly Lunar companion `lunar-lib` also carry **`MPL-2.0`**)
* **Language / Stack:** **Go** CLI + BuildKit container wrapper executing `Earthfile` DSL; Earthly Lunar pivots to CI/CD SDLC compliance tracers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Earthly**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `earthly/earthly` | SPDX `MPL-2.0` | release `v0.8.16` | stars `12,056` | pushed `2026-10-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | `earthly` Go CLI (`v0.8.16`); Earthly Cloud / Satellites shut down July 16, 2025. |
| **TUI** | None | Streaming build logs only. |
| **Desktop GUI** | None | No desktop workspace ships. |
| **IDE** | Indirect | Syntax-highlighting plugins exist for `Earthfile` DSL inside VS Code. |
| **Web** | Pivoted | Earthly Cloud retired; `earthly.dev` pivoted toward **Earthly Lunar** SDLC compliance dashboards. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shutdown & company pivot (`2025-2026`):** Earthly Cloud and remote Satellites shut down July 16, 2025 as the company pivoted to **Earthly Lunar** (compliance guardrails and SDLC metadata tracking).
* **Community fork (`EarthBuild/earthbuild`):** Carries forward `Earthfile` builds under `MPL-2.0`; long-term maintenance cadence remains unverified as of December 2026.
* **`Earthfile` DSL:** Combined Dockerfile-style container isolation with Makefile-style targets, build args, and cross-repo imports atop BuildKit.
* **Disqualification rationale:** **`MPL-2.0`** file-level copyleft violates Sharbh's strict permissive `Cargo.toml` allowlist, compounded by upstream Earthly Cloud shutdown and BuildKit daemon dependency.

---

## Core Concepts and Technical Mechanisms

* **Hermetic containerized build targets:** Combined Dockerfile layer caching with Makefile DAG dependencies so local dev builds matched CI steps identically.
* **BuildKit orchestration wrapper:** Translated `Earthfile` targets into BuildKit LLB graphs running inside local or remote Docker/BuildKit daemons.
* **SDLC policy pivot (`Lunar`):** Shifted product focus from build execution toward passive compliance collectors and repository policy checks.

```mermaid
flowchart LR
    File["Earthfile DSL (MPL-2.0)"] --> Cli["earthly Go CLI (v0.8.16)"]
    Cli --> Bk["BuildKit / Docker Daemon"]
    Bk --> Cloud["Earthly Cloud / Satellites (Shut Down 2025-07-16)"]
    Cli -. "Fork" .-> Fork["EarthBuild (MPL-2.0)"]
    File -. "Company pivot" .-> Lunar["Earthly Lunar (SDLC Compliance)"]
```

---

## Empirical Metrics and Benchmarks

* **Historical adoption:** `12,056` GitHub stars (`earthly/earthly`, last release `v0.8.16`, pushed `2026-10-26`).
* **BuildKit overhead vs. native Cargo:** Container layer wrapping adds Docker/BuildKit daemon memory and startup latency versus native local `cargo` builds (`Unmeasured`).
* **Commercial continuity:** Earthly Cloud Satellites operated at `0%` uptime after July 16, 2025 retirement.

---

## Security Posture, CVEs, and User Pain Points

* **`MPL-2.0` copyleft exclusion:** Weak file-level copyleft conflicts with Sharbh's strict `MIT` core and permissive allowlist.
* **Retired cloud build infrastructure:** Teams built on Earthly Satellites lost managed remote caching and execution abruptly in July 2025.
* **Docker/BuildKit daemon requirement:** Running BuildKit inside privileged containers expands local attack surface and RAM overhead.
* **Ecosystem fragmentation:** Splitting between archived/maintenance-only `earthly`, community `EarthBuild`, and pivoted `Lunar` increases upgrade risk.

---

## Architectural Trade-offs and Limitations

* **Copyleft + EOL combination:** Excluded from both core dependencies and recommended `Interop` targets.
* **External Go/BuildKit stack:** Redundant alongside standard `cargo`, OCI/BuildKit direct, or `Argo`/`Tekton` cluster runners.
* **Non-standard DSL:** Custom `Earthfile` syntax adds onboarding cost over standard `Cargo.toml`, `devcontainer.json`, and Nix flakes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrated clean target-level caching parity between local developer runs and CI pipelines using declarative DAGs.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, installers, and recommended CI paths due to **`MPL-2.0`** licensing and the July 2025 Earthly Cloud shutdown (`ADR-0001`, `ADR-0006`).
* **Pure-Rust native automation (`cargo xtask` + Refinery):** Replaces external Go/DSL build wrappers with zero-dependency Rust `cargo xtask` and deterministic local Refinery gates (`ADR-0002`, `ADR-0003`, `FF-CI-002`).
* **Open CNCF burst targets (`srx-cluster`):** Pairs local builds with durable `Apache-2.0` cluster engines (`Argo`, `Tekton`, `k3s`) immune to single-vendor CI pivots (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link, bundle, or copy `MPL-2.0` build-runner code inside Sharbh.
* Never adopt proprietary-cloud-backed CI DSLs vulnerable to sudden SaaS shutdowns.
* Never mandate privileged Docker/BuildKit daemons for routine local Rust verification.

---

## Primary Sources

* [earthly/earthly Repository (`MPL-2.0`)](https://github.com/earthly/earthly)
* [earthly/earthly v0.8.16 Release](https://github.com/earthly/earthly/releases/tag/v0.8.16)
* [Earthly Lunar Official Site](https://earthly.dev)

---

## Cross-References

* [Buildkite Dossier](../buildkite/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
