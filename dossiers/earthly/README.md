# Earthly (`earthly/earthly`)

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [earthly/earthly](https://github.com/earthly/earthly) | [Earthly Lunar](https://earthly.dev)
* **Access & License:** **`MPL-2.0`** (weak file-level copyleft; upstream active Earthly Build development ended and **Earthly Cloud / Satellites shut down July 16, 2025**; community fork `EarthBuild/earthbuild` and pivot product Earthly Lunar companion `lunar-lib` also carry **`MPL-2.0`**)
* **Language / Stack:** **Go** CLI + BuildKit container wrapper executing `Earthfile` DSL; Earthly Lunar pivots to CI/CD SDLC compliance tracers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Earthly**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `earthly/earthly` | SPDX `MPL-2.0` | release `v0.8.16` | stars `12,056` | pushed `2026-10-26` | verified `2026-12-21` (`github-api`)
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

* **Shutdown & company pivot (`2025–2026`):** Earthly Cloud and remote Satellites shut down July 16, 2025 as the company pivoted to **Earthly Lunar** (compliance guardrails and SDLC metadata tracking).
* **Community fork (`EarthBuild/earthbuild`):** Carries forward `Earthfile` builds under `MPL-2.0`; long-term maintenance cadence remains unverified as of December 2026.
* **`Earthfile` DSL:** Combined Dockerfile-style container isolation with Makefile-style targets, build args, and cross-repo imports atop BuildKit.
* **Disqualification rationale:** **`MPL-2.0`** file-level copyleft violates Sharbh's strict permissive `Cargo.toml` allowlist, compounded by upstream Earthly Cloud shutdown and BuildKit daemon dependency.

---

## Core Concepts & Technical Mechanisms

Earthly (`earthly/earthly`, `12,056` stars, `MPL-2.0`) paired a Go CLI and BuildKit wrapper with the `Earthfile` DSL for local-to-CI build parity before Earthly Cloud / Satellites shut down July 16, 2025 and the company pivoted to Earthly Lunar.

* **Hermetic containerized targets:** Combined Dockerfile layer caching with Makefile DAG dependencies so local runs mirrored CI steps identically.
* **BuildKit LLB wrapper:** Translated `Earthfile` targets into BuildKit LLB graphs running inside local or remote Docker/BuildKit daemons.
* **Cross-repo `Earthfile` imports:** Allowed sharing common build targets and args across multiple repositories.
* **Earthly Cloud / Satellites (retired):** Managed remote build caching and execution shut down permanently on `2025-07-16`.
* **Company pivot (`Earthly Lunar`):** Shifted product focus away from build execution toward SDLC compliance collectors (`lunar-lib`, `MPL-2.0`).
* **Community fork (`EarthBuild/earthbuild`):** Preserves `Earthfile` compatibility externally under `MPL-2.0` with unverified long-term cadence.
* **`MPL-2.0` copyleft exclusion:** Weak file-level copyleft fails Sharbh's strict permissive `MIT`/`Apache-2.0`/`BSD`/`ISC`/`Unlicense`/`CC0-1.0` allowlist.
* **Privileged BuildKit dependency:** Requiring Docker/BuildKit daemons expands local attack surface and idle RAM overhead.
* **Custom DSL onboarding tax:** Non-standard `Earthfile` syntax adds learning friction over `Cargo.toml`, `devcontainer.json`, and Nix flakes.
* **Pure-Rust replacement path:** Sharbh runs zero-dependency `cargo xtask` + Refinery locally (`FF-CI-002`) with optional `Apache-2.0` CNCF `srx-cluster` (`Argo`, `Tekton`, `k3s`).

```mermaid
flowchart LR
    File["Earthfile DSL (MPL-2.0)"] --> Cli["earthly Go CLI (v0.8.16)"]
    Cli --> Bk["BuildKit / Docker Daemon"]
    Bk --> Cloud["Earthly Cloud / Satellites (Shut Down 2025-07-16)"]
    Cli -. "Fork" .-> Fork["EarthBuild (MPL-2.0)"]
    File -. "Company pivot" .-> Lunar["Earthly Lunar (SDLC Compliance)"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.16` (verified `2026-12-20`, `12,056` stars):** Final maintenance-era `MPL-2.0` tag (`earthly/earthly`, pushed `2026-10-26`).
* **Cloud retirement (`2025-07-16`):** Earthly Cloud and remote Satellites shut down permanently, stranding remote-cache workflows.
* **Ecosystem split:** Diverged into archived/maintenance-only `earthly`, community fork `EarthBuild/earthbuild` (`MPL-2.0`), and commercial pivot `Earthly Lunar`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Earthfile` | Build DSL | Targets, args, container steps | Pure-Rust `cargo xtask` (`crates/srx-xtask`) |
| `earthly` Go CLI | Runner | Wraps BuildKit LLB graphs | Local Refinery + `cargo nextest` |
| Earthly Satellites | Remote cache | **Shut down `2025-07-16`** | Optional CNCF `Argo`/`Tekton`/`k3s` |
| `EarthBuild` | Fork | Community `MPL-2.0` fork | Excluded (`MPL-2.0`) |
| `Earthly Lunar` | Pivot | SDLC compliance tracers (`lunar-lib`) | Built-in `srx-audit.db` + `DSSE` |

---

## Developer Workflow Analysis

1. **Legacy `Earthfile` loop:** Developer wrote containerized DAG targets in `Earthfile` and ran `earthly +target` locally via Docker/BuildKit.
2. **Remote cache cutoff:** Teams depending on Earthly Satellites lost managed cloud caching when shutdown hit on July 16, 2025.
3. **Migration churn:** Adopters split between `EarthBuild`, raw BuildKit/Dockerfiles, or native language build tools.
4. **Sharbh approach:** Uses pure-Rust `cargo xtask` and deterministic local Refinery gates (`FF-CI-002`), bursting optionally to vendor-neutral `Apache-2.0` CNCF engines (`Argo`, `Tekton`, `k3s`).

---

## Empirical Metrics and Benchmarks

* **Historical adoption:** `12,056` GitHub stars (`earthly/earthly`, release `v0.8.16`, pushed `2026-10-26`, SPDX `MPL-2.0`).
* **BuildKit overhead vs. native Cargo:** Container layer wrapping adds Docker/BuildKit daemon memory and startup latency versus native local `cargo` builds (`Unmeasured`).
* **Commercial continuity:** Earthly Cloud Satellites operated at `0%` uptime after July 16, 2025 retirement.

---

## Security Posture, CVEs, and User Pain Points

* **`MPL-2.0` copyleft exclusion:** Weak file-level copyleft conflicts with Sharbh's strict `MIT` core and permissive allowlist.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `earthly/earthly` `v0.8.16` as of `2026-12-20`.
* **Retired cloud build infra (pain point):** Teams lost managed remote caching and Satellites abruptly on `2025-07-16`.
* **Privileged BuildKit attack surface (pain point):** Running container builders locally increases daemon privilege exposure and RAM cost.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Showed clean local-to-CI target parity with declarative DAGs (`12,056` stars); strong historical BuildKit ergonomics. |
| **Weaknesses** | `MPL-2.0` copyleft license; Earthly Cloud/Satellites shut down `2025-07-16`; fragmented across `earthly`/`EarthBuild`/`Lunar`; privileged BuildKit daemon tax; custom DSL. |
| **Opportunities** | Keeping deterministic local-to-CI parity directly inside pure-Rust `cargo xtask` + Refinery + optional `Apache-2.0` CNCF `srx-cluster`. |
| **Threats** | Single-vendor CI startups pivoting abruptly and stranding proprietary DSL pipelines. |

### Strategic Takeaways

* **SO:** Put every build, test, doc-sync, and check step in pure-Rust `cargo xtask` so local and CI runs execute the identical binary (`FF-CI-002`).
* **WO:** Eliminate privileged local BuildKit daemons for everyday Rust builds and checks.
* **ST:** Burst heavy pipelines only to vendor-neutral `Apache-2.0` CNCF engines (`Argo`, `Tekton`, `k3s`).
* **WT:** Exclude `MPL-2.0` forks and pivoted proprietary build DSLs from Sharbh dependencies.

---

## Competitive Positioning and TCO

| Dimension | `Earthly` (`v0.8.16`, `MPL-2.0`) | `EarthBuild` Fork | `Sharbh` (`cargo xtask` + Refinery) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MPL-2.0` (Cloud EOL) | `MPL-2.0` (excluded) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Go CLI + BuildKit/Docker | Go CLI + BuildKit | Zero daemon for local checks | Native Rust speed |
| **Offline / Air-Gap** | Local Docker required | Local Docker required | Full `AirgapLocal` default | Zero Docker needed |
| **Continuity** | Pivoted to `Lunar` | Unverified community fork | Vendor-neutral `xtask` + CNCF | Long-term durable |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **CI/CD Engineer** | Keep local checks identical to CI pipelines. | `Earthfile` EOL + Satellites shutdown. | Medium; migrate custom DSL targets. | Identical `cargo xtask` commands. |
| **Compliance Lead** | Avoid copyleft build-runner dependencies. | `MPL-2.0` on `earthly`/`EarthBuild`/`lunar-lib`. | Zero; excluded from Cargo graph. | Pure `MIT` automation crate. |
| **Rust Maintainer** | Run fast inner-loop checks without Docker. | Privileged BuildKit daemon weight. | Low; native `cargo` + `sccache`. | Zero-Docker local Refinery. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged remote build cache artifact poisons CI. | TLS + cache auth (retired cloud). | Sign artifacts with `sigstore` + `DSSE`. |
| **Tampering** | Compromised cross-repo `Earthfile` import. | Pinned ref discipline. | Explicit SHA pinning + `srx-sandbox`. |
| **Repudiation** | Disputed CI vs local build divergence. | BuildKit logs only. | Reproducible `cargo xtask` + `srx-audit.db`. |
| **Information Disclosure** | Build args or secrets leak into image layers. | `--secret` mount flags. | Zero raw secrets; `srx-proxy --broker`. |
| **Denial of Service** | Cloud Satellite retirement halts remote builds. | Manual migration to self-host. | Local-first `cargo xtask` + CNCF `srx-cluster`. |
| **Elevation of Privilege** | Privileged BuildKit container escapes to host. | Rootless mode when configured. | Avoid Docker/BuildKit for local Rust builds. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cloud remote cache shuts down (`2025-07-16`)** | Critical | High | Broken CI caching & pipelines | Connection error | Native local cache + `Apache-2.0` CNCF burst. |
| **`MPL-2.0` crate slips into workspace** | Critical | Low | License boundary breach | `cargo-deny` | Strict SPDX allowlist in CI. |
| **Privileged BuildKit fails on hardened host** | Medium | Medium | Local builds blocked | Daemon error | Zero-Docker `cargo xtask` default. |
| **`EarthBuild` fork loses maintainers** | Medium | Medium | Unpatched Go/BuildKit CVEs | Stale commits | Avoid fork; use standard Cargo/CNCF. |
| **DSL lock-in slows repo onboarding** | Low | High | Contributor friction | PR delays | Standard `Cargo.toml` + `xtask`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historically targeted CI/CD engineers who wanted identical local and pipeline runs via `Earthfile` containers. Now targets compliance buyers via **Earthly Lunar**. |
| **Positioning & Messaging** | Positioned `earthly` (`v0.8.16`, `MPL-2.0`) as Makefile-meets-Dockerfile reproducible CI before it retired Earthly Cloud and shifted `earthly.dev` toward **Earthly Lunar** SDLC guardrails. |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`earthly/earthly`, `12,056` stars, pushed `2026-10-26`), the `earthly` Go CLI, and community fork `EarthBuild/earthbuild` (`MPL-2.0`). |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` CLI (`v0.8.16`); managed **Earthly Cloud / Satellites** shut down on `2025-07-16` (`0%` uptime), while commercial **Earthly Lunar** fees stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Previously pulled teams from local `earthly +target` runs into paid remote Satellite caches until the `2025-07-16` shutdown broke that funnel. |
| **Ecosystem, Partnerships & Moats** | Relied on `Earthfile` cross-repo imports and BuildKit LLB caching, now split across maintenance-era `earthly`, `EarthBuild` (`MPL-2.0`), and `Earthly Lunar` (`lunar-lib`, `MPL-2.0`). |
| **Retention, Expansion & Risks** | Suffered severe trust loss from the `2025-07-16` Satellite shutdown, plus `MPL-2.0` copyleft exclusion, privileged BuildKit daemon weight, and custom `Earthfile` lock-in. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Displace `MPL-2.0` build runners (`earthly`, `EarthBuild`, `lunar-lib`) and eliminate vendor-pivot risk exposed by the July 16, 2025 Earthly Cloud shutdown.
* **Migration to `MIT` Rust crates:** Replace custom `Earthfile` targets and privileged BuildKit daemons with pure-Rust `cargo xtask` (`crates/srx-xtask`) and local `Refinery` gates (`FF-CI-002`). Burst heavy runs optionally to `Apache-2.0` CNCF `srx-cluster` runners (`Argo`, `Tekton`, `k3s`).
* **Auditability and governance counter-messaging:** Guarantee identical local-to-CI binary behavior under `MIT` licensing, `sigstore` + `DSSE` signed receipts in `srx-audit.db`, and `srx-proxy --broker` secret isolation (`ADR-0001`–`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Showed clean target-level caching parity between local developer runs and CI pipelines using declarative DAGs.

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
