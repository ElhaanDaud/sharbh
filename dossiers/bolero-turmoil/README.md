# bolero / turmoil

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [tokio-rs/turmoil](https://github.com/tokio-rs/turmoil)
* **Access & License:** Open-source, **MIT** (`tokio-rs/turmoil` and `camshaft/bolero`; optional `bolero-kani` invokes `Kani`/`CBMC`, which carries `BSD-4-Clause` externally)
* **Language / Stack:** Rust (`bolero` unified fuzz/property/model-check macro; `turmoil` `v0.7.2` single-threaded Tokio DST runtime with `turmoil::net` and `unstable-fs` `turmoil::fs::shim`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`bolero` / `turmoil`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tokio-rs/turmoil` | SPDX `MIT` | release `v0.7.2` | stars `1,357` | pushed `2026-12-07` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`bolero` and `turmoil` (`v0.7.2`) lift Sharbh's verification beyond isolated unit tests into multi-engine fuzzing and Deterministic Simulation Testing (`DST`) of distributed async Rust state machines.

* **Single-threaded DST (`turmoil`):** Runs multiple virtual hosts inside one OS thread under a seeded PRNG, removing scheduler noise, wall-clock drift, and external OS entropy.
* **Simulated networking (`turmoil::net`):** Provides drop-in replacements matching `tokio::net` (`TcpListener`, `TcpStream`, UDP) with internal simulated DNS resolution across virtual hostnames.
* **Fault and partition injection:** Programmatically injects `sim.partition()`, `sim.repair()`, message drops, latency bounds (`min_message_latency`, `max_message_latency`), host crashes, and restarts.
* **Filesystem crash simulation (`unstable-fs`):** Ships `turmoil::fs::shim` to verify durability and crash-consistency of storage engines under abrupt restarts.
* **Deterministic seed replay:** Failing CI runs print an RNG seed that reproduces the exact async task interleaving locally in milliseconds.
* **Ecosystem compatibility:** Works cleanly with Tokio-based crates including `tonic` (`gRPC`) and `axum` (`HTTP`) inside full-stack multi-node simulations.
* **Unified harness macro (`bolero`):** Compiles one `check!`/`fuzz!` target across `libFuzzer`, `AFL++`, `honggfuzz`, `proptest`/random engines, and optional `Kani` (`bolero-kani`).
* **Stable corpus replay:** Under standard `cargo test`, `bolero` replays saved failing corpora deterministically without nightly Rust or sanitizer toolchains.
* **Conditional facade pattern:** Projects gate `#[cfg(feature = "turmoil")] pub use turmoil::net::*;` against `tokio::net::*` so production binaries keep zero simulation overhead.
* **Dev-only boundary:** Both crates stay isolated under `[dev-dependencies]` so zero test harnesses ship inside `srxd`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Executed through `cargo test`, `cargo nextest`, or `cargo bolero test` fuzz runners. |
| TUI | None | Standard test runner and seed diagnostics output. |
| Desktop GUI | None | Headless verification libraries only. |
| IDE | Partial | Integrates with rust-analyzer and IDE test runners via standard `#[test]` functions. |
| Web | None | No web dashboard. |
| Mobile | None | Testing libraries for backend/core crates. |
| Tablet | None | No tablet surface. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Feature flags:** `turmoil` exposes `unstable-fs` (filesystem crash shim) and optional `io_uring` simulation flags; production builds keep the `turmoil` feature disabled.
* **Seed reproduction:** `TURMOIL_SEED` or `Builder::new().simulation_duration(...)` pins exact virtual time horizons and RNG sequences inside CI.
* **`bolero` engine matrix:** `cargo bolero test --engine libfuzzer|afl|honggfuzz|kani` switches backends without rewriting test harnesses.
* **`bolero-kani` exclusion:** Sharbh excludes `bolero-kani` from default workspace Cargo features because `CBMC` carries `BSD-4-Clause` terms incompatible with core `MIT` release packaging.

---

## Architecture

```mermaid
flowchart LR
  Harness["srx-verify Test Harness (bolero check! / turmoil Builder)"] --> Sim["Single-Thread Seeded Tokio Scheduler"]
  Sim --> Net["turmoil::net (Partitions / Drops / Latency)"]
  Sim --> FS["turmoil::fs::shim (Crash Consistency)"]
  Sim --> Hosts["Virtual Nodes (srx-kernel / srx-collab / LlmTransport)"]
  Hosts --> Seed["Failing RNG Seed or Corpus Replay"]
```

* Funnelling network, clock, and storage operations through trait-abstracted facades turns rare distributed races into reproducible single-seed CI failures.

---

## Release Notes and Feature Evolution

* **`v0.7.2` (verified `2026-12-07`, `1,357` stars):** Advances single-threaded Tokio Deterministic Simulation Testing (`DST`) under `MIT` licensing alongside `camshaft/bolero`.
* **Filesystem crash simulation (`unstable-fs`):** Adds `turmoil::fs::shim` to test storage durability and recovery across simulated hard crashes.
* **Simulated network faults (`turmoil::net`):** Models TCP/UDP drops, latency bounds, DNS, `sim.partition()`, and `sim.repair()` inside one deterministic OS thread.
* **Unified `bolero` harness:** Compiles one `check!`/`fuzz!` target across `libFuzzer`, `AFL++`, `honggfuzz`, and random engines (excluding `bolero-kani` CBMC).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `TURMOIL_SEED` | Environment | Fixes PRNG seed for exact async interleaving replay | Printed on every failing `srx-verify --dst` run |
| `unstable-fs` feature | Cargo build | Enables `turmoil::fs::shim` crash simulation | Dev-only feature in `srx-verify` tests |
| `#[cfg(feature = "turmoil")]` | Facade pattern | Swaps `tokio::net::*` for `turmoil::net::*` | Zero overhead in default production builds |
| `cargo bolero test --engine` | CLI | Selects `libfuzzer`, `afl`, or `honggfuzz` | Excludes `kani` (`BSD-4-Clause` CBMC) |
| `Builder::simulation_duration` | Rust API | Caps virtual simulation time horizon | Prevents runaway CI fault loops |

---

## Developer Workflow Analysis

1. **Deterministic local repro:** A developer hits a rare reconnect race; CI prints `TURMOIL_SEED` and replays the exact failure locally in milliseconds.
2. **Partition and crash sweep:** `srx-verify` injects `sim.partition()`, packet loss, and abrupt host restarts across `srx-kernel` and `srx-collab` virtual nodes.
3. **Storage durability check:** `turmoil::fs::shim` verifies Refinery merge-queue and WAL recovery without killing real OS processes.
4. **Multi-thread complement:** Because `turmoil` is single-threaded, CI pairs DST runs with multi-threaded `loom`/stress tests.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,357` GitHub stars, release `v0.7.2`, pushed `2026-12-07`, license `MIT` (`tokio-rs/turmoil`).
* **Single-thread speedup:** Running virtual hosts inside one thread eliminates real TCP timeouts and OS scheduling waits, letting CI explore thousands of fault schedules rapidly.
* **Benchmark note:** Sharbh contains no internal comparison measuring `turmoil` vs `tear` simulation throughput on `srx-collab`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Single-threaded blind spot:** Cannot catch multi-core mutex deadlocks, CPU contention, or weak atomic memory-ordering bugs (`Ordering::Relaxed` vs `Acquire`/`Release`).
* **Tokio coupling and `UDS` gap:** Tied strictly to Tokio, and skips Unix Domain Sockets (`UDS`) by default—directly affecting local `srxd` / `srx-pty` IPC testing unless bridged through internal stream traits.
* **Silent determinism leaks:** Any dependency reading `std::time::Instant::now()`, OS entropy, or un-shimmed sockets breaks RNG replay silently.
* **`bolero` platform friction:** `AFL++` targets Linux primarily; `libFuzzer` needs nightly Rust and LLVM setup that frictions on macOS.
* **`BSD-4-Clause` CBMC trap:** Enabling `bolero-kani` introduces `Kani`/`CBMC` external expectations outside Sharbh's `MIT` license allowlist.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Deterministic single-seed Tokio DST (`v0.7.2`, `1,357` stars, `MIT`); simulates network partitions, latency, DNS, and fs crashes with zero Docker; `bolero` unifies fuzz engines. |
| **Weaknesses** | Single-threaded blind spot misses multi-core races and atomic ordering bugs; lacks native `UDS` simulation; `bolero-kani` pulls `BSD-4-Clause` `CBMC` expectations. |
| **Opportunities** | Turns flaky `srx-kernel`, `srx-collab`, Refinery, and `LlmTransport` failover bugs into fast reproducible CI tests. |
| **Threats** | Silent determinism leaks via `std::time::Instant::now()` or OS entropy; macOS friction on `AFL++`/`libFuzzer`; false confidence on multi-core deadlocks. |

### Strategic Takeaways

* **SO:** Gate `srx-kernel`, `srx-collab`, and `LlmTransport` state machines with deterministic `turmoil` seeds in CI (`ADR-0006`).
* **WO:** Bridge `UDS`, clocks, and RNG behind traits so `srxd` local IPC simulates deterministically alongside TCP/HTTP.
* **ST:** Exclude `bolero-kani` from default workspace features so `BSD-4-Clause` `CBMC` never touches `MIT` core builds.
* **WT:** Pair single-threaded `turmoil` DST with multi-threaded stress and `loom` lanes for full concurrency coverage.

---

## Competitive Positioning and TCO

| Dimension | `bolero` / `turmoil` (`v0.7.2`) | Alternatives (Docker Chaos, `FoundationDB`-style custom DST, `proptest`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT`); zero cluster infra cost | Docker chaos slow and flaky; custom DST costly | Fast single-thread CI fault testing |
| **Idle Footprint** | `0 MB` in production (`dev-dependencies`) | Docker requires multi-GB daemon | Zero bytes in release `srxd` |
| **Offline / Air-Gap** | `100%` offline virtualized clock and net | Real net tests depend on sockets/CI | Seeded local replay anywhere |
| **Extensibility** | Works with `tokio`, `tonic`, `axum`, `bolero` | `proptest` lacks async network sim | Combined `turmoil` + `proptest` + `loom` |
| **Governance / License** | `MIT` (excluding `bolero-kani` / `CBMC`) | Custom internal code high upkeep | `MIT` core, zero `BSD-4-Clause` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Distributed Systems Engineer** | Repro rare partition and retry races | Flaky integration tests fail randomly | Low behind `net`/clock trait facades | Single `TURMOIL_SEED` instant replay |
| **Storage / Refinery Maintainer** | Verify crash consistency on restarts | Killing real processes is slow and nondeterministic | Low via `turmoil::fs::shim` | Fast virtual crash tests in CI |
| **License Compliance Owner** | Avoid `BSD-4-Clause` contamination | `bolero-kani` pulls `CBMC` expectations | Low; keep feature disabled | Strict Cargo feature boundary |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | N/A (in-memory single-thread simulation) | `Cargo.lock` pins crate versions | Compromised registry release |
| **Tampering** | Determinism broken by `Instant::now()` / OS RNG | Trait-abstracted clock and entropy checks | Unaudited transitive crate syscall |
| **Repudiation** | Flaky failure discarded without seed | Always print and archive `TURMOIL_SEED` | Unlogged manual local runs |
| **Information Disclosure** | Simulated test accidentally touches real network | `turmoil::net` facade replaces sockets | Un-shimmed `UDS` or HTTP client |
| **Denial of Service** | Unbounded virtual time horizon hangs CI | Explicit `Builder::simulation_duration` cap | High seed count slows nightly |
| **Elevation of Privilege** | Test harness or `bolero-kani` leaks to prod | Dev-only deps + feature exclusion gate | Misconfigured CI feature flags |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Real `Instant::now()` breaks replay** | Medium | Medium | Nondeterministic CI failure | Dual-run identical-seed check | Route clocks through trait facade |
| **Multi-core race escapes DST** | High | Medium | Production deadlock/data race | Multi-thread stress + `loom` lane | Add targeted concurrency test |
| **`UDS` IPC bypassed in sim** | Medium | Medium | Untested `srxd` local IPC | Stream trait coverage audit | Bridge `UDS` via internal facade |
| **Accidental `bolero-kani` enable** | Medium | Low | `BSD-4-Clause` policy breach | `cargo-deny` + feature gate | Disable feature immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Distributed-systems Rust engineers, storage/consensus maintainers, and Tokio service authors needing deterministic fault-injection testing and unified fuzz-harness CI pipelines. |
| **Positioning & Messaging** | Zero-Docker single-threaded Tokio Deterministic Simulation Testing (`turmoil` `v0.7.2`) paired with `bolero`'s write-once `check!`/`fuzz!` harness across `libFuzzer`, `AFL++`, and `honggfuzz`. |
| **Distribution & Acquisition Channels** | Official `tokio-rs/turmoil` (`1,357` stars, `v0.7.2`) and `camshaft/bolero` repositories, `crates.io` dev-dependencies, `docs.rs`, and `cargo bolero test` CLI workflows. |
| **Pricing, Packaging & Monetization** | Free permissive `MIT` Rust crates (`$0`). Zero cluster or SaaS infrastructure fees (optional `bolero-kani` invokes external `Kani`/`CBMC` under `BSD-4-Clause` terms). |
| **Sales Motion & Adoption Loop** | Teams gate `turmoil::net` and `turmoil::fs::shim` behind `#[cfg(feature = "turmoil")]` facades, reproduce flaky async races via single `TURMOIL_SEED` values, and share CI fuzz corpora. |
| **Ecosystem, Partnerships & Moats** | Official `Tokio` project stewardship, drop-in compatibility with `tonic` (`gRPC`) and `axum` (`HTTP`), and unified `bolero` replay inside plain `cargo test`. |
| **Retention, Expansion & Risks** | Single-threaded scheduling misses multi-core mutex/atomic bugs, default `turmoil` skips `UDS` simulation, and enabling `bolero-kani` introduces `BSD-4-Clause` `CBMC` compliance risk. |

### Sharbh Counter-GTM Playbook

* Adopt `turmoil` (`v0.7.2`) and `bolero` as trusted `MIT` `[dev-dependencies]` `Foundation` inside `srx-verify` with full upstream attribution. Test `srx-kernel`, `srx-collab`, `Refinery`, and `LlmTransport` failover under `TURMOIL_SEED` (`ADR-0006`).
* Hedge single-thread and `UDS` gaps behind trait-abstracted stream, clock, and entropy facades. Pair DST with `loom` stress lanes, and block `bolero-kani` (`BSD-4-Clause`) via `cargo-deny` feature gates.
* Explain why Sharbh wraps rather than forks prematurely. `turmoil::net` and `turmoil::fs::shim` match Tokio semantics cleanly, keeping upstream velocity while preserving zero-byte production `srxd` footprints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Converts flaky async network partitions, reconnect storms, and partial disk crashes into deterministic single-seed unit tests.
* `bolero` writes each verification harness once for replay under `cargo test` or coverage-guided fuzzers.
* Requires zero Docker, Python, or external cluster services for local multi-node fault testing.

### How Sharbh Outperforms or Uses It
* **Core `Foundation` in `srx-verify` (`ADR-0006`):** Dev-dependency verifying `srx-kernel` lease recovery, `srx-collab` P2P retry state machines, Refinery merge-queue crash recovery, and `LlmTransport` failover ladders.
* **Trait-abstracted `UDS`, clocks, and entropy:** Wraps IPC streams (bridging `UDS` explicitly), clocks, and randomness behind first-party traits so transitive crates cannot leak `std::time::Instant` into simulation tests.
* **Paired with `loom` and multi-thread stress lanes:** Compensates for `turmoil`'s single-thread model by pairing DST with multi-threaded stress tests and `proptest` / `tear`.
* **Strict `bolero-kani` isolation:** Core workspace builds never pull `bolero-kani` or `BSD-4-Clause` `CBMC` expectations.

### Structural Weaknesses Sharbh Refuses to Inherit
* No claim that single-threaded `turmoil` proves absence of multi-core memory-ordering races.
* No `BSD-4-Clause` `CBMC` dependency inside default Cargo features or release archives.
* No direct `std::time::Instant` or raw `UDS` syscalls inside simulated protocol state machines.

---

## Primary Sources

* [tokio-rs/turmoil GitHub repository](https://github.com/tokio-rs/turmoil)
* [turmoil crate documentation on docs.rs](https://docs.rs/turmoil/latest/turmoil/)
* [camshaft/bolero GitHub repository](https://github.com/camshaft/bolero)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
