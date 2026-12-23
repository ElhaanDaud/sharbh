# Dragonfly

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dragonflydb/dragonfly](https://github.com/dragonflydb/dragonfly) *(`www.dragonflydb.io`)*
* **Access & License:** Source-available, **Dragonfly Source-Available License (`DSAL`)** (`LICENSE.md` — `100` vCPU Production Use cap across instances and affiliates)
* **Language / Stack:** **C++** multi-threaded Redis/Memcached replacement (`CMakeLists.txt`, `src/common`, `src/core`, `src/facade`, `src/redis`, `src/server`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Dragonfly** (`dragonflydb/dragonfly`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dragonflydb/dragonfly` | SPDX `NOASSERTION` | release `v2.2.1` | stars `32,090` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dragonfly` C++ server binary speaking Redis and Memcached wire protocols. |
| **TUI** | None | Headless in-memory data-store daemon. |
| **Desktop GUI** | None | Server daemon only. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Companion managed Dragonfly Cloud service at `www.dragonflydb.io`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`DSAL` `100`-vCPU Production Use cap:** `LICENSE.md` explicitly caps Production Use at `"a maximum of one hundred (100) vCPUs"` aggregated across all concurrent instances of a licensee and its affiliates.
* **Non-OSI source-available terms:** `LICENSE.md` replaces standard permissive/copyleft licenses with custom `DragonflyDB Ltd.` terms (Israel) classified as non-allowlisted under `AGENTS.md` Section 1.
* **Dual wire-protocol facade:** `src/facade/` and `src/redis/` decouple network protocol parsing from the shared-nothing multi-threaded core engine.
* **C++ CMake build graph:** Root and `src/` build files (`CMakeLists.txt`, `external_libs.cmake`, `GetGitRevisionDescription.cmake`) pull heavy C++ dependencies.

---

## Core Concepts and Technical Mechanisms

* **Multi-threaded cache daemon:** The `dragonfly` `C++` binary replaces single-threaded Redis event loops across multi-core server hardware (`v2.2.1`).
* **Shared-nothing core engine:** `src/core` and `src/server` partition keys across threads so worker loops avoid coarse global locks.
* **Decoupled wire-protocol facade:** `src/facade` and `src/redis` separate wire protocol decoders for `Redis` and `Memcached` from core storage.
* **Shared C++ utility primitives:** `src/common` supplies foundational `C++` data structures and helper primitives across server subsystems.
* **CMake build graph:** Root and `src/` build scripts use `CMakeLists.txt`, `external_libs.cmake`, and `GetGitRevisionDescription.cmake` for native compilation.
* **External C++ dependency chain:** `external_libs.cmake` pulls native `C++` libraries outside Sharbh's pure-Rust `Edition 2024` toolchain.
* **Custom `DSAL` license gate:** `LICENSE.md` (`NOASSERTION` SPDX) caps Production Use at 100 aggregate vCPUs across a licensee and all affiliates.
* **Commercial procurement divergence:** Unlike `BSD-3-Clause` Redis forks or `MIT` / `Apache-2.0` crates, `DSAL` restricts large-scale production use.
* **Standalone daemon deployment:** Dragonfly runs as an external network server process (`www.dragonflydb.io`) rather than an embedded in-process library.
* **Clean-room Sharbh cache target:** Sharbh builds embedded pure-Rust `MIT` caches and records durable receipts inside `srx-audit.db` (`ADR-0008`).
* **License-enforced CI gate:** Sharbh verifies zero `DSAL` or `C++` daemon linkage in `Cargo.toml` with `cargo deny` under `AGENTS.md` Section 1.
* **Why Sharbh disqualifies it:** Custom source-available `DSAL` terms with vCPU caps fail the `AGENTS.md` allowlist, so `dragonflydb/dragonfly` stays `Disqualified`.

```mermaid
flowchart LR
    Cache["Local Cache / State Concept"] --> Clean["Sharbh Clean-Room Rust Store (MIT)"]
    Df["dragonfly v2.2.1 (DSAL 100-vCPU Cap)"] -.->|"Disqualified Boundary (No Linkage)"| Gate["AGENTS.md License Gate"]
    Gate --> Study["Public Shared-Nothing Concepts Only"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.1` (`2026-12-16`, pushed `2026-12-22`, `32,090` stars, `DSAL`):** Continues active `v2.x` C++ server release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Source tree (`src/`):** `CMakeLists.txt`, `external_libs.cmake`, `GetGitRevisionDescription.cmake`, `common/`, `core/`, `facade/`, `redis/`, and `server/`.
* **License (`LICENSE.md`):** `Dragonfly Source-Available License (DSAL)` — `DragonflyDB Ltd.`, `100`-vCPU aggregate Production Use limit across affiliates.

---

## Developer Workflow Analysis

1. **Inspect `LICENSE.md` first:** Confirm custom `DSAL` terms and `100`-vCPU aggregate cap before evaluating reuse.
2. **Enforce Sharbh exclusion:** Exclude Dragonfly from Sharbh crates, bundled binaries, and runtime linkage.
3. **Study public concepts cleanly:** Observe shared-nothing thread-per-core design ideas without copying source code or C++ templates.
4. **Use permissive alternatives:** Rely on Sharbh's pure-Rust embedded caches locally and permissive `MIT`/`Apache-2.0` stores for external `Interop`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `32,090` stars on `dragonflydb/dragonfly`, release `v2.2.1`.
* **Throughput benchmarks:** `Unmeasured` inside Sharbh's harness (excluded by `DSAL` license boundary).

---

## Security Posture, CVEs, and User Pain Points

* **`DSAL` commercial compliance trap:** Large enterprises can exceed the `100` vCPU aggregate cap silently across affiliates and CI environments.
* **C++ memory-safety surface:** Native C++ network protocol parsing (`src/facade`, `src/redis`) carries memory-safety risk compared to pure-Rust implementations.
* **No embedded mode:** Requires operating a standalone daemon process rather than linking a small pure-Rust library crate.
* **User pain points:** Non-OSI license complicates enterprise procurement and open-source redistribution; separate heavy C++ build toolchain (`external_libs.cmake`).

---

## SWOT Analysis

* **Strengths:** Strong adoption (`32,090` stars), multi-threaded Redis/Memcached compatibility (`v2.2.1`), clean `src/facade` vs `src/core` separation.
* **Weaknesses:** Non-OSI `DSAL` license with `100`-vCPU Production Use cap; C++ memory-safety surface; requires external daemon ops.
* **Opportunities:** Reinforces value of pure-Rust thread-per-core caching architectures released under unrestricted `MIT`.
* **Threats:** Permissive open-source cache alternatives avoid `DSAL` vCPU tracking and commercial negotiations entirely.

---

## Competitive Positioning and TCO

| Dimension | Dragonfly (`v2.2.1`) | Sharbh Clean-Room Cache (`MIT`) |
| --- | --- | --- |
| Primary license | `DSAL` (`100`-vCPU cap) | Clean-room `MIT` core |
| Verdict in Sharbh | **`Disqualified`** | First-party `MIT` |
| Language | C++ (`CMakeLists.txt`) | Pure Rust (`Edition 2024`) |
| Production limit | `100` vCPUs aggregate | Zero commercial/vCPU cap |
| Deployment model | External server daemon | Embedded in-process library |
| Audit posture | Excluded from runtime | Native `srx-audit.db` |

* **Operational TCO:** Avoiding `DSAL` eliminates enterprise vCPU license counting across subsidiaries and keeps Sharbh 100% redistributable under `MIT`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legal compliance team:** Wants unambiguous `MIT`/`Apache-2.0` licensing free from `100`-vCPU Production Use caps.
* **Systems engineer:** Wants shared-nothing multi-threaded cache design lessons without copying C++ source code.
* **Platform operator:** Wants zero-daemon embedded caches locally and permissive external stores when scaling out.
* **Switching costs:** Low for apps using standard Redis/Memcached client APIs; zero for Sharbh because Sharbh excludes Dragonfly.

---

## STRIDE Threat Model

| Category | Risk in Dragonfly (`v2.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Exposed Redis/Memcached port without auth | Keep caches in-process or loopback-authenticated |
| **Tampering** | License terms violated by exceeding `100` vCPUs | Enforce `Disqualified` blocklist in CI |
| **Repudiation** | Ephemeral cache state hides action provenance | Persist durable receipts in `srx-audit.db` |
| **Information Disclosure** | Shared multi-tenant cache key collision | Isolate caches strictly per worktree |
| **Denial of Service** | C++ parser crash or unbounded memory use | Use pure-Rust bounded caches |
| **Elevation of Privilege** | Memory-safety exploit in C++ `src/facade` | Never link Dragonfly into Sharbh core |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Affiliate cluster crosses `100`-vCPU cap | `DSAL` license breach | Critical | License audit | Keep Dragonfly excluded from Sharbh |
| Unauthenticated Redis port exposed | Cache read/poisoning | High | Network audit | Use embedded in-process caches locally |
| C++ parser bug in `src/redis` | Crash or RCE risk | High | Advisory scan | Favor memory-safe pure-Rust design |
| Heavy C++ build breaks cross-compile | Packaging failure | Low | Build matrix | Keep zero C++ cache deps in core |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Backend platform engineers and DevOps teams running high-throughput Redis/Memcached workloads looking to consolidate cluster nodes. |
| **Positioning & Messaging** | Markets a modern multi-threaded Redis/Memcached replacement (`www.dragonflydb.io`, `v2.2.1`) under `DSAL` with free production use up to `100` vCPUs. |
| **Distribution & Acquisition Channels** | Distributed via `dragonflydb/dragonfly` (`32,090` stars, `v2.2.1`), Docker containers, Kubernetes operators, and Dragonfly Cloud SaaS. |
| **Pricing, Packaging & Monetization** | Source-available `DSAL` free up to `100` vCPUs aggregate across affiliates; larger production deployments require commercial licensing or Cloud. Pricing/ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption via drop-in Redis protocol compatibility, converting growing clusters above `100` vCPUs into commercial/Cloud contracts. |
| **Ecosystem, Partnerships & Moats** | Drop-in Redis/Memcached wire compatibility (`src/facade`, `src/redis`) and multi-core hardware efficiency drive migration from legacy caches. |
| **Retention, Expansion & Risks** | Non-OSI `DSAL` vCPU tracking, affiliate aggregation clauses, and C++ memory-safety concerns push OSS-strict teams toward permissive alternatives. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target compliance-sensitive teams avoiding `DSAL` `100`-vCPU aggregate caps and C++ daemon maintenance.
* **Migration path to pure-Rust `MIT` Sharbh:** Disqualify Dragonfly from linkage under `AGENTS.md` and ship embedded memory-safe pure-Rust local caching with zero daemon or vCPU restrictions.
* **Auditability & governance counter-messaging:** Guarantee unrestricted `MIT` core distribution verified by `cargo deny` with zero affiliate vCPU accounting (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Dragonfly Effective Today

* Delivers a high-throughput multi-threaded C++ replacement for Redis and Memcached (`32,090` stars, `v2.2.1`) with clean protocol/core separation (`src/facade`, `src/redis`).

### How Sharbh Outperforms or Uses It

* **License-clean `MIT` posture:** Sharbh disqualifies Dragonfly (`DSAL`) so downstream users never track aggregate `100`-vCPU caps across affiliates.
* **Memory-safe embedded core:** Uses pure-Rust embedded caches inside Sharbh with zero C++ daemon footprint.
* **Zero-external-ops default:** Eliminates running a separate cache server for local IDE and coding-agent workflows.

### Structural Weaknesses Sharbh Refuses to Inherit

* Adopting custom source-available licenses (`DSAL`) with affiliate vCPU usage caps.
* Linking C++ network-facing cache daemons inside a pure-Rust ADE core.
* Requiring manual vCPU license accounting for open-source developer tools.

---

## Primary Sources

* [dragonflydb/dragonfly Repository](https://github.com/dragonflydb/dragonfly)
* [Dragonfly `LICENSE.md` (`DSAL`)](https://github.com/dragonflydb/dragonfly/blob/main/LICENSE.md)
* [Dragonfly Official Website](https://www.dragonflydb.io/)

---

## Cross-References

* [SurrealDB Dossier](../surrealdb/README.md)
* [Meilisearch Dossier](../meilisearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
