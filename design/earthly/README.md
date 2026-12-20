# Earthly

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [earthly/earthly](https://github.com/earthly/earthly)
* **Access & License:** **MPL-2.0** *(weak file-level copyleft; upstream active maintenance ended and Earthly Cloud/Satellites shut down on July 16, 2025; community fork `EarthBuild/earthbuild` is `MPL-2.0`, maintenance cadence unverified through Dec 2026; pivot product Earthly Lunar companion `lunar-lib` is `MPL-2.0`)*
* **Language / Stack:** Go CLI + BuildKit wrapper using `Earthfile` DSL; Lunar uses CI/CD compliance tracers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Earthly**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `earthly/earthly` | SPDX `MPL-2.0` | release `v0.8.16` | stars `12,056` | pushed `2026-10-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Earthly combined Dockerfile-style syntax with Makefile-style DAG targets (`Earthfile`) atop BuildKit to run repeatable containerized builds with local and remote layer caching. After pivoting to Earthly Lunar, the team shifted toward injecting CI/CD tracers for centralized SDLC compliance monitoring of human and AI-generated code.

---

## Architectural Trade-offs & Limitations

* **Sunset Upstream (July 16, 2025):** Active maintenance on `earthly/earthly` stopped and Earthly Cloud (including Satellites) shut down on July 16, 2025, leaving the original repository read-only/unmaintained.
* **Incompatible `MPL-2.0` Copyleft:** Both `earthly/earthly`, community fork `EarthBuild/earthbuild`, and `lunar-lib` carry `MPL-2.0` licensing, which conflicts with Sharbh's strict `MIT` core incorporation policy.
* **BuildKit VM & Governance Pivot:** Earthly required a container/BuildKit runtime locally, and Earthly Lunar targets centralized SaaS governance rather than local-first developer builds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically demonstrated readable, target-composable `Earthfile` DAGs wrapping BuildKit caching with lower boilerplate than raw shell-heavy CI YAML.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Sunset upstream on July 16, 2025, combined with `MPL-2.0` copyleft incompatible with Sharbh's `MIT` core boundary.
* **No direct integration or bundling:** Sharbh excludes Earthly, `EarthBuild`, and `lunar-lib` from its Cargo graph, release archives, and default workflows. Projects requiring programmable containerized CI can opt into active `Apache-2.0` Dagger (`Interop`) or local `srx-verify` + `VerificationEnvelope` gates instead.

### Structural Weaknesses Sharbh Refuses to Inherit
* Discontinued upstream build tools and shut-down cloud runner dependencies.
* `MPL-2.0` file-level copyleft contamination inside a strict `MIT OR Apache-2.0` core.
* Unverified sustainability of community forks (`EarthBuild`) treated as core infrastructure.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
