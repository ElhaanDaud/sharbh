# Tear

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [anomalyco/tear](https://github.com/anomalyco/tear)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust core (`tear-cli`, `tear-host`, `tear-protocol`, `tear-pbt-core`) compiling to native static libs, C ABI, and `WASM`; bindings for Rust, TypeScript (`*.tear.ts` via Bun/Vitest/Jest), Swift, and Kotlin
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tear (`tear-pbt`)** (`anomalyco/tear`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/tear` | SPDX `MIT` | release `v0.4.0` | stars `2,144` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Tear (`v0.4.0`) is an MIT-licensed, Rust-rooted toolkit from `anomalyco` for Deterministic Simulation Testing (`DST`) and Model-Based Property-Based Testing (`PBT`) of real concurrent, networked, and streaming applications—without replacing them with mocks.

* **Real-app deterministic simulation:** Drives real processes, backends, browsers, or mobile apps through thousands of randomized, reproducible interleavings to expose check-then-act races, lost updates, and double-claims.
* **Host-centric `v0.4` model:** Organizes trials around named test `hosts` (`TestInfo` lists hosts directly instead of abstract round lists), streaming act replies alongside recorded commands.
* **Wire Protocol `v4`:** Canonical framing lives in `crates/tear-protocol/src/wire.rs` and matches across Rust, TypeScript, Swift, and Kotlin hosts via `WireConformanceTest`.
* **Prioritized host transport fallback:** Selects IPC channels in strict order: `TEAR_CHANNEL_FDS`, `TEAR_CHANNEL_ADDR`, `TEAR_SOCKET`, then `stdio`.
* **Cross-language Rust core (`tear-pbt-core`):** Compiles the simulation and shrinking engine to native libs, C ABI, and `WASM` so Rust daemons and companion clients share identical models.
* **Automatic step shrinking:** Minimizes failing action traces and payloads down to the shortest counterexample sequence when an invariant breaks.
* **Compact replay tokens:** Emits deterministic tokens (such as `tpbt1_...` for model tests and `tpbt2_...` for property tests) and `--replay <token>` flags for instant bug reproduction.
* **Frame-by-frame recording viewer (`tear view`):** Saves execution traces with `--record rec` so engineers or coding agents step through failing interleavings visually.
* **Mobile simulator/device dialing:** Allows iOS and Android apps to dial into Tear trials over loopback TCP sockets (`--listen`).
* **LLM SSE streaming heritage:** Proven directly against streaming provider edge cases including chunk splits, dropped frames, out-of-order tool-call deltas, and cancellation races.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Rust `tear-cli` runs trials, `--replay`, `--record`, `--listen`, and `tear view` inspection. |
| TUI | Partial | Interactive trace inspection via `tear view` and structured CLI failure tokens. |
| Desktop GUI | None | No standalone desktop ADE; uses CLI/viewer traces. |
| IDE | Partial | Integrates with `cargo test`, Bun/Vitest/Jest, and Swift Testing/XCTest runners. |
| Web | Partial | Drives browser components inside simulation trials; no mandatory hosted cloud dashboard. |
| Mobile | Partial | iOS and Android apps connect into trials over `--listen` loopback TCP sockets. |
| Tablet | Partial | Shares iOS/Android test-host support. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Transport env vars:** `TEAR_CHANNEL_FDS`, `TEAR_CHANNEL_ADDR`, and `TEAR_SOCKET` override default `stdio` framing when spawning multi-process or sandboxed hosts.
* **Replay and recording flags:** `--replay <token>` reproduces exact failing schedules; `--record rec` persists recordings for `tear view` stepping.
* **Mobile loopback flag:** `--listen` opens a loopback socket so simulator or physical phone builds attach cleanly.
* **Protocol conformance:** Cross-language host bindings verify compatibility against `crates/tear-protocol/src/wire.rs` via `WireConformanceTest`.

---

## Architecture

```mermaid
flowchart LR
  Model["Model / PBT Spec (Rust / TS *.tear.ts / Swift)"] --> Core["tear-cli / tear-pbt-core (Rust Engine)"]
  Core --> Wire["Protocol v4 (FDS / ADDR / SOCKET / stdio)"]
  Wire --> H1["Real Rust Host (srx-llm / srxd)"]
  Wire --> H2["Companion Host (TS / Swift / Kotlin)"]
  Core --> Shrink["Automatic Step Shrinking"]
  Shrink --> Tok["Replay Token (tpbt1_ / tpbt2_) + tear view"]
```

* Separating the Rust simulation engine from language-native hosts lets one behavioral model verify Rust daemons, web UIs, and mobile clients under identical deterministic rules.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,144` GitHub stars, release `v0.4.0`, pushed `2026-12-19`, license `MIT`.
* **Core focus:** Built specifically for stateful concurrency and streaming protocols rather than microbenchmarks.
* **Benchmark note:** Sharbh contains no internal run-speed comparison between `tear`, `turmoil`, and `proptest`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Simulation boundary discipline:** Determinism breaks silently whenever target code bypasses Tear's controlled clock, network, or entropy hooks.
* **Reference-model maintenance:** Model-based `PBT` adds maintenance overhead; overly thin models miss bugs, while duplicated models drift across protocol updates.
* **Overlap with `turmoil` and `proptest`:** Teams must partition scopes clearly (`proptest` for pure data invariants, `turmoil` for Tokio TCP/FS faults, `tear` for streaming/protocol model sequences and cross-language replay).
* **Pre-1.0 protocol evolution:** `v0.4.0` already reshaped `TestInfo` and reply hooks around Protocol `v4`; pin exact versions in CI.
* **Dev-only boundary:** Strictly isolated to `[dev-dependencies]` and test harnesses—never linked into production `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines real-app `DST`, model-based `PBT`, automatic step shrinking, `tear view` stepping, and compact replay tokens in one `MIT` Rust core.
* Cross-language C ABI/`WASM` and Protocol `v4` bindings keep desktop, web, and mobile companion contracts aligned.
* Directly battle-tested on messy LLM SSE streaming failures (partial chunks, retries, cancellation races).

### How Sharbh Outperforms or Uses It
* **Companion `Foundation` in `srx-verify`:** Complements `proptest`, `bolero`, and `turmoil` with clear layer ownership.
* **Targeted streaming and sync suites:** Exercises `srx-llm` SSE provider adapters, `JSON-RPC` reconnect loops, `EventBus` idempotency replays, and desktop/mobile companion sync state machines.
* **Agent-friendly replay tokens:** Attaches failing `tpbt1_...`/`tpbt2_...` tokens straight inside `VerificationEnvelope` diagnostics so fixing agents replay shrunk failures in milliseconds.

### Structural Weaknesses Sharbh Refuses to Inherit
* No untested LLM SSE adapters vulnerable to dropped deltas, partial UTF-8 splits, or cancellation races.
* No non-reproducible random-seed failures printed without compact replay tokens.
* No duplicated overlapping model harnesses spread blindly across four test frameworks.

---

## Primary Sources

* [anomalyco/tear GitHub repository](https://github.com/anomalyco/tear)
* [anomalyco/tear v0.4.0 release notes](https://github.com/anomalyco/tear/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
