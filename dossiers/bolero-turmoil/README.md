# bolero / turmoil

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [tokio-rs/turmoil](https://github.com/tokio-rs/turmoil)
* **Access & License:** Open-source, **MIT** (`tokio-rs/turmoil` and `camshaft/bolero`; optional `bolero-kani` invokes `Kani`/`CBMC`, which carries `BSD-4-Clause` externally)
* **Language / Stack:** Rust (`bolero` unified fuzz/property/model-check macro; `turmoil` `v0.7.2` single-threaded Tokio DST runtime with `turmoil::net` and `unstable-fs` `turmoil::fs::shim`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`bolero` / `turmoil`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tokio-rs/turmoil` | SPDX `MIT` | release `v0.7.2` | stars `1,357` | pushed `2026-12-07` | verified `2026-12-20` (`github-api`)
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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Converts flaky async network partitions, reconnect storms, and partial disk crashes into deterministic single-seed unit tests.
* `bolero` writes each verification harness once for replay under `cargo test` or coverage-guided fuzzers.
* Requires zero Docker, Python, or external cluster services for local multi-node fault testing.

### How Sharbh Outperforms or Uses It
* **Core `Foundation` in `srx-verify`:** Dev-dependency verifying `srx-kernel` lease recovery, `srx-collab` P2P retry state machines, Refinery merge-queue crash recovery, and `LlmTransport` failover ladders.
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
