# bolero / turmoil

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [tokio-rs/turmoil](https://github.com/tokio-rs/turmoil)
* **Access & License:** **MIT** (`camshaft/bolero` `v0.13.x` line up to `v0.13.7`; `tokio-rs/turmoil`) *(note: optional **`bolero-kani`** backend invokes `Kani`/`CBMC`, which carries a **`BSD-4-Clause`** external dependency)*
* **Language / Stack:** **Rust** (`bolero` unified harness macro; `turmoil` single-threaded Tokio deterministic simulation testing runtime with `turmoil-net` / `turmoil-fs` / optional `turmoil-io_uring`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`bolero` / `turmoil`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tokio-rs/turmoil` | SPDX `MIT` | release `v0.7.2` | stars `1,357` | pushed `2026-12-07` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`bolero` and `turmoil` raise Sharbh's testing beyond isolated pure functions into multi-engine fuzzing and **deterministic simulation testing (DST)** of distributed async Rust state machines:

* **`bolero` (unified fuzz / property / model-check harness):** Exposes `check!` / `fuzz!` harness macros that compile the exact same property target across multiple execution engines: `libFuzzer`, `AFL++`, `honggfuzz`, `proptest`/random generators, and `Kani` (`bolero-kani`). When run under standard `cargo test`, it replays saved failing corpora deterministically without needing nightly sanitizers.
* **`turmoil` (Tokio DST runtime):** Runs multiple virtual hosts on a **single OS thread** under a seeded PRNG, controlling task scheduling, simulated clocks, network partitions, packet drops, latency jitter (`turmoil-net`), and filesystem faults/crashes (`turmoil-fs`, optional `turmoil-io_uring`). Reproducing a rare distributed race condition requires only re-running the failing RNG seed.

---

## Architectural Trade-offs & Limitations

* **`bolero` backend portability:** The `AFL++` engine is primarily Linux-oriented and weak on macOS; `libFuzzer` inherits nightly Rust and macOS LLVM setup friction. Enabling **`bolero-kani`** brings in **Kani/CBMC**, whose `CBMC` backend is **`BSD-4-Clause`** (advertising clause)—incompatible with Sharbh's strict `MIT` distributed artifacts.
* **`turmoil` single-thread & Tokio coupling:** Runs strictly on a single thread, so it cannot catch true multi-core CPU contention, lock-free memory ordering bugs (`Ordering::Relaxed` vs `Acquire`/`Release`), or blocking synchronous syscalls. It is Tokio-specific.
* **Unix Domain Socket (UDS) gap & determinism leaks:** `turmoil` skips **Unix Domain Sockets (UDS)** by default, which matters directly for Sharbh's local `srxd` / `srx-pty` IPC. Determinism silently breaks whenever any transitive dependency reads `std::time::Instant::now()`, host OS entropy, or un-shimmed OS sockets/files directly.
* **Exact version check:** Latest `tokio-rs/turmoil` crate patch tag as of Dec 2026 is unverified.
* **Licensing & supply-chain posture:** Core `bolero` and `turmoil` crates are **MIT**; optional `bolero-kani` remains excluded from bundled Cargo features.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **`bolero`:** Write a verification harness once and execute it under random/shrunk property replay in `cargo test`, coverage-guided fuzzers (`libFuzzer`/`AFL++`/`honggfuzz`), or optional model checking.
* **`turmoil`:** Turns non-deterministic async race conditions, reconnect loops, network partitions, and partial filesystem writes into reproducible single-seed CI failures.
* Zero external Python/Docker/cluster services required to simulate multi-node failure modes locally.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Standard DST and fuzzing harness inside `srx-verify` (dev-dependencies only), verifying `srx-kernel` leases, `srx-collab` P2P/mailbox retry state machines, Refinery merge-queue crash recovery, and `LlmTransport` failover logic.
* **Trait-abstracted transport & clock:** Sharbh wraps IPC streams (bridging UDS behavior explicitly because `turmoil` skips UDS by default), clocks, and entropy behind internal traits so simulation tests inject virtual sockets/clocks without leaking determinism breaks to `std::time::Instant`.
* **Hard `bolero-kani` isolation:** Core workspace builds never depend on `bolero-kani`; users who independently install `Kani` (`CBMC` `BSD-4-Clause`) run bounded model checks strictly out-of-process.
* **Seed-pinned CI artifacts:** Failing DST seeds emit exact reproducible commands and are checked alongside `loom` / multi-threaded stress tests to compensate for `turmoil`'s single-threaded model.

### Structural Weaknesses Sharbh Refuses to Inherit
* Assuming single-threaded `turmoil` runs prove freedom from memory-ordering bugs or multi-core mutex deadlocks.
* Allowing `bolero-kani` to pull `BSD-4-Clause` CBMC expectations into Sharbh's default Cargo graph or release artifacts.
* Calling `std::time::Instant` or real OS UDS paths directly inside simulated protocol state machines.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
