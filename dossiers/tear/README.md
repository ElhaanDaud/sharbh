# Tear

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [anomalyco/tear](https://github.com/anomalyco/tear)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust core (`tear-cli`, `tear-host`, `tear-protocol`, `tear-pbt-core`) compiling to native static libs, C ABI, and `WASM`; bindings for Rust, TypeScript (`*.tear.ts` via Bun/Vitest/Jest), Swift, and Kotlin
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tear (`tear-pbt`)** (`anomalyco/tear`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/tear` | SPDX `MIT` | release `v0.4.0` | stars `2,172` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.4.0` (verified `2026-12-19`, `2,144` stars):** Advances `anomalyco/tear` (`MIT`) to a host-centric simulation model (`TestInfo` lists named hosts directly).
* **Wire Protocol `v4`:** Canonical framing in `crates/tear-protocol/src/wire.rs` validated across Rust, TypeScript (`*.tear.ts`), Swift, and Kotlin via `WireConformanceTest`.
* **Prioritized IPC fallback:** Selects host transport in order: `TEAR_CHANNEL_FDS`, `TEAR_CHANNEL_ADDR`, `TEAR_SOCKET`, then `stdio`.
* **Replay tokens & viewer:** Ships compact `tpbt1_...`/`tpbt2_...` replay tokens, `--replay <token>`, `--record rec`, `--listen`, and `tear view` stepping.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `TEAR_CHANNEL_FDS` / `ADDR` / `SOCKET` | Environment | Overrides default `stdio` IPC channel order | Used in sandboxed multi-process trials |
| `--replay <token>` (`tpbt1_`/`tpbt2_`) | `tear-cli` | Reproduces exact shrunk interleaving locally | Embedded inside `VerificationEnvelope` |
| `--record rec` + `tear view` | `tear-cli` | Saves trace for frame-by-frame visual inspection | Debugging view for SSE/sync races |
| `--listen` | `tear-cli` | Opens loopback socket for iOS/Android hosts | Tests companion mobile sync clients |
| `[dev-dependencies]` isolation | Cargo layout | Keeps test core out of production binaries | Zero bytes inside release `srxd` |

---

## Developer Workflow Analysis

1. **Real-app SSE stress:** `srx-verify` drives actual `srx-llm` SSE provider code through chunk splits, dropped frames, and cancellation races.
2. **Automatic step shrinking:** On invariant failure, `tear-pbt-core` shrinks the action trace down to the shortest counterexample sequence.
3. **One-token agent repro:** Failing CI attaches `tpbt1_...` or `tpbt2_...` inside `VerificationEnvelope` so fixing agents replay the bug in milliseconds.
4. **Cross-surface parity:** Rust daemons, TypeScript UIs, and mobile clients share identical Protocol `v4` behavioral models.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust `MIT` core (`v0.4.0`, `2,144` stars); real-app DST + model-based PBT; automatic step shrinking; compact replay tokens; cross-language C ABI/`WASM` bindings (`Rust`, `TS`, `Swift`, `Kotlin`). |
| **Weaknesses** | Pre-1.0 protocol churn (`v0.4.0` reshaped `TestInfo`); reference models need upkeep; determinism breaks if code bypasses controlled clocks/entropy; overlaps `turmoil`/`proptest` if unscoped. |
| **Opportunities** | Targets messy `srx-llm` SSE streaming, `JSON-RPC` reconnects, and desktop/mobile companion sync contracts under one `MIT` engine. |
| **Threats** | Duplicated model harnesses across four test tools; silent nondeterminism leaks; unpinned pre-1.0 wire breaks in CI. |

### Strategic Takeaways

* **SO:** Scope `tear` to streaming/protocol model sequences and cross-language sync (`ADR-0006`) inside `srx-verify`.
* **WO:** Partition test lanes clearly: `proptest` for pure data, `turmoil` for Tokio TCP/fs, `tear` for real-app SSE and companion protocol sequences.
* **ST:** Pin exact `tear` Protocol `v4` revisions in CI and enforce `WireConformanceTest` across companion bindings.
* **WT:** Attach `tpbt1_`/`tpbt2_` replay tokens directly inside `VerificationEnvelope` diagnostics and isolate crates under `[dev-dependencies]`.

---

## Competitive Positioning and TCO

| Dimension | `Tear` (`v0.4.0`) | Alternatives (`turmoil`, `proptest`, mock-only integration tests) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT`); cuts flaky integration upkeep | Mocks hide real SSE/sync races | Real-app DST with replay tokens |
| **Idle Footprint** | `0 MB` in production (`dev-dependencies`) | Same dev-only isolation | Zero bytes in release `srxd` |
| **Offline / Air-Gap** | `100%` offline loopback/IPC trials | Same local execution | Deterministic offline CI |
| **Extensibility** | Rust, TS, Swift, Kotlin, C ABI, `WASM` | `turmoil` Tokio-only; `proptest` pure data | Layered `proptest`+`turmoil`+`tear` |
| **Governance / License** | `MIT` (`anomalyco/tear`) | `MIT` / `Apache-2.0` | `MIT` core (`Cargo.lock` pinned) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Streaming Protocol Engineer** | Catch partial UTF-8 and cancel races in SSE | Mock tests miss real framing bugs | Low; drives real `srx-llm` host | `tpbt1_`/`tpbt2_` shrunk replay |
| **Cross-Platform Client Dev** | Keep Rust, Web, and Mobile sync aligned | Separate ad-hoc test suites drift | Low via Protocol `v4` conformance | Shared `tear-pbt-core` model |
| **Autonomous Fix Agent** | Reproduce CI race failures deterministically | Unrepeatable flaky logs stall fixes | Zero; `--replay <token>` built in | Embedded `VerificationEnvelope` token |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process connects to `--listen` port | Bind loopback only inside test sandbox | Shared multi-user CI host access |
| **Tampering** | Altered clock/RNG breaks deterministic replay | Controlled hooks + conformance tests | Unshimmed transitive syscall |
| **Repudiation** | Flaky CI run fails without reproducible token | Archive `tpbt1_`/`tpbt2_` + `--record` | Purged ephemeral CI logs |
| **Information Disclosure** | Recorded trace captures sensitive dev tokens | Synthetic test fixtures only | Developer records real API session |
| **Denial of Service** | Massive trial horizon stalls CI runner | Bounded trial count and step caps | Long nightly fuzz sweeps |
| **Elevation of Privilege** | Test harness accidentally linked into `srxd` | Strictly `[dev-dependencies]` isolated | Misconfigured workspace features |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Pre-1.0 protocol bump breaks hosts** | Medium | High | Companion test suites | `WireConformanceTest` in CI | Pin version; update bindings together |
| **Thin reference model misses race** | High | Medium | Escaped SSE/sync bug | Code review + coverage audit | Strengthen model state invariants |
| **Uncontrolled clock breaks `--replay`** | Medium | Medium | Non-reproducible failure | Double-replay CI check | Route time/RNG through host hooks |
| **Overlapping harnesses waste CI time** | Low | Medium | Slower PR checks | Layer ownership guideline | Keep pure/Tokio/model lanes distinct |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets systems, streaming-protocol, and cross-platform SDK engineers needing deterministic simulation testing (`DST`) and model-based `PBT` over real apps. |
| **Positioning & Messaging** | Positions as an `MIT` Rust-rooted simulation engine (`v0.4.0`, `2,172` stars) catching real concurrency, mobile sync, and LLM `SSE` streaming races without mocks. |
| **Distribution & Acquisition Channels** | Distributes via `anomalyco/tear` on `GitHub`, Rust `Cargo` crates (`tear-cli`, `tear-pbt-core`), C ABI/`WASM` artifacts, and `TS`/`Swift`/`Kotlin` host bindings. |
| **Pricing, Packaging & Monetization** | Ships `$0` open-source under `MIT` (`Undisclosed` commercial support from `anomalyco`). |
| **Sales Motion & Adoption Loop** | Teams write `Rust` or `*.tear.ts` behavioral models, hit a failing schedule, copy the `tpbt1_`/`tpbt2_` token, and replay it locally with `tear view`. |
| **Ecosystem, Partnerships & Moats** | Built on `Wire Protocol v4` (`WireConformanceTest`) driving real `Rust`, `TypeScript`, `Swift`, and `Kotlin` hosts over `FDS`/`ADDR`/`SOCKET`/`stdio` and `--listen`. |
| **Retention, Expansion & Risks** | Expands via cross-language companion sync suites; risks include pre-1.0 `TestInfo` protocol churn, silent clock/entropy leaks, and overlap with `proptest`/`turmoil`. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Adopt `anomalyco/tear` (`MIT`) strictly inside `[dev-dependencies]` for `srx-verify` (`ADR-0006`) with full upstream attribution, keeping `0` bytes inside production `srxd` binaries.
* **Permissive fallback & supply-chain governance:** Pin `tear-protocol` `v4` revisions in `Cargo.lock` and verify cross-language bindings via `WireConformanceTest`. Keep the `MIT` codebase ready to fork if upstream breaks `TestInfo`.
* **Clear wrapper boundary:** Scope `tear` to `srx-llm` `SSE` streaming, `JSON-RPC` reconnects, and mobile sync while `proptest` and `turmoil` cover data and Tokio faults. Embed `tpbt1_`/`tpbt2_` tokens in `VerificationEnvelope` without premature forks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines real-app `DST`, model-based `PBT`, automatic step shrinking, `tear view` stepping, and compact replay tokens in one `MIT` Rust core.
* Cross-language C ABI/`WASM` and Protocol `v4` bindings keep desktop, web, and mobile companion contracts aligned.
* Directly battle-tested on messy LLM SSE streaming failures (partial chunks, retries, cancellation races).

### How Sharbh Outperforms or Uses It
* **Companion `Foundation` in `srx-verify` (`ADR-0006`):** Complements `proptest`, `bolero`, and `turmoil` with clear layer ownership.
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
