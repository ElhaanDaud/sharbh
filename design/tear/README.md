# Tear

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [anomalyco/tear](https://github.com/anomalyco/tear)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** core (`tear-pbt-core`) compiling to native static libs, C ABI, and WebAssembly (WASM); bindings for Rust (`cargo test`), TypeScript (Bun/Vitest/Jest), and Swift (Swift Testing/XCTest)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tear (`tear-pbt`)** (`anomalyco/tear`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/tear` | SPDX `MIT` | release `v0.4.0` | stars `2,144` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Tear (`anomalyco/tear`, `tear-pbt`) is a Rust-rooted toolkit for **deterministic simulation testing (DST)** and **model-based property-based testing (PBT)** designed to verify stateful, concurrent, and streaming systems (used to verify `opencode-ai` SSE/provider streams):

* **Whole-system deterministic simulation:** Acts as a centralized controller over simulated clocks, networks, and task scheduling across communicating peers (clients/servers, backends, async workers) to expose race conditions, check-then-act errors, and ordering inconsistencies predictably.
* **Cross-language Rust core (`tear-pbt-core`):** Compiles the simulation and shrinking engine to native libraries and WASM via a C ABI, allowing one behavioral model to check Rust daemons, TypeScript clients, or Swift companion apps under identical rules.
* **Witness / step shrinking:** Automatically minimizes failing action sequences and input payloads down to the shortest human-readable reproduction trace when an invariant breaks.
* **Exact replay tokens:** Every failure emits a compact deterministic replay token (e.g., `tpbt2_...` for property tests and `tpbt1_...` for model tests) bound to the exact seed and execution schedule so engineers reproduce flaky concurrency failures immediately locally or in CI.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Rust core engine (`tear-pbt-core`), fitting naturally as a dev-dependency inside `srx-verify` without Python or JVM toolchains.
* **Simulation boundary discipline:** Like `turmoil`, deterministic replay holds only when the system under test funnels timing, entropy, and I/O through Tear's controlled scheduler and transport hooks; any un-intercepted OS clock or background thread invalidates replay tokens.
* **Model maintenance cost:** Model-based PBT requires maintaining an abstract reference model alongside production code. Over-simplified models miss real edge cases; duplicated models drift when protocol semantics evolve.
* **Overlap with `turmoil` / `proptest`:** Sharbh must assign clear test scopes so teams do not fragment harnesses across overlapping DST engines without reason (e.g., `proptest` for pure data invariants, `turmoil` for Tokio TCP/FS cluster faults, `tear` for SSE/provider/protocol model-based sequences and cross-language replay tokens).
* **Licensing & supply-chain posture:** **MIT**, compatible with Sharbh's core Cargo allowlist.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines **model-based PBT**, **whole-system DST**, automatic **step shrinking**, and compact **replay tokens** (`tpbt1_...`/`tpbt2_...`) inside one MIT-licensed Rust core.
* Directly proven against real-world LLM **SSE/provider streaming** edge cases—chunk splits, dropped frames, retries, out-of-order tool-call deltas, and cancellation races.
* C ABI / WASM portability lets companion mobile or remote clients share the same contract models as the Rust host daemon.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Companion DST and model-based property verification crate inside `srx-verify` alongside `proptest`, `bolero`, and `turmoil`.
* **Targeted protocol suites:** Applied specifically to Sharbh's streaming LLM provider adapters (`srx-llm`), SSE/JSON-RPC reconnection logic, `EventBus` idempotency replays, and desktop/mobile companion sync state machines where exact token replay speeds up triage.
* **CI failure-token capture:** Verification envelopes attach failing `tpbt1_...`/`tpbt2_...` tokens directly to Sharbh test diagnostics so agents attempting bug fixes can replay the exact shrunk failing schedule in milliseconds inside Tier 0/1 verification lanes.
* **Zero runtime weight:** Strictly isolated to `[dev-dependencies]` and test harnesses—never shipped in `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Letting LLM SSE/streaming adapters go untested against dropped deltas, partial UTF-8 boundaries, retry duplication, and mid-stream barge-in cancellations.
* Printing non-reproducible random-seed failures instead of compact deterministic replay tokens.
* Duplicating identical model harnesses arbitrarily across `proptest`, `bolero`, `turmoil`, and `tear` without clear ownership per layer.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
