# Miri

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [rust-lang/miri](https://github.com/rust-lang/miri)
* **Access & License:** Open-source, **Apache-2.0** (GitHub SPDX; dual **MIT** or **Apache-2.0** Rust project terms)
* **Language / Stack:** Rust nightly MIR interpreter (`rust-lang/miri`, distributed as a `rustup` component on macOS and Linux)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Miri`** (`rust-lang/miri`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rust-lang/miri` | SPDX `Apache-2.0` | stars `6,839` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Miri is the official Rust **Mid-level Intermediate Representation (`MIR`)** interpreter under `rust-lang/miri`. It executes unit and property tests step-by-step on `MIR` with shadow memory and pointer provenance to detect **undefined behavior (UB)** inside `unsafe` Rust code.

* **Shadow-memory UB detection:** Executes unit and `proptest` suites on `rustc` `MIR` to catch out-of-bounds reads, use-after-free, uninitialized memory, invalid discriminants, and leaks.
* **Stacked Borrows aliasing model:** Tracks per-byte borrow permissions in a linear stack to reject invalid reference and raw-pointer aliasing during retagging.
* **Tree Borrows state machine:** Offers `-Zmiri-tree-borrows` to model parent-child borrows, protectors, and `UnsafeCell` rules with roughly 54% fewer cited false positives.
* **Strict pointer provenance:** Preserves allocation IDs across integer-to-pointer casts under `-Zmiri-strict-provenance` so provenance violations fail loudly instead of hiding behind optimizer assumptions.
* **Data-race vector clocks:** Tracks per-byte happens-before vector clocks across spawned threads and `Acquire`, `Release`, `SeqCst`, and `Relaxed` atomics to detect data races.
* **Deterministic concurrency exploration:** Uses `-Zmiri-seed=<n>` and `-Zmiri-preemption-rate=<p>` to replay thread interleavings deterministically across `srx-verify` CI runs.
* **Default syscall isolation:** Blocks arbitrary host syscalls, filesystem writes, and network calls unless the operator passes `-Zmiri-disable-isolation` explicitly.
* **Symbolic alignment verification:** Enables `-Zmiri-symbolic-alignment-check` to catch unaligned pointer dereferences that succeed by accident on forgiving `x86_64` allocators but fail on `ARM64`.
* **Allocation backtraces and leak control:** Prints allocation and deallocation frames with `-Zmiri-backtrace=full` and toggles static leak suppression with `-Zmiri-ignore-leaks`.
* **Nightly sysroot instrumentation:** Installs via `rustup +nightly component add miri` and builds an instrumented standard-library sysroot before `cargo +nightly miri test` runs.
* **Runtime flags and FFI boundary:** Accepts interpreter tuning through `MIRIFLAGS` and `-Zmiri-retag-fields`, while external C/C++ FFI (`libz3`, `libonnxruntime`) requires stubs or `cargo-fuzz`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Invoked via `cargo +nightly miri test`, `cargo +nightly miri run`, or `cargo +nightly miri setup`. |
| TUI | None | Standard terminal diagnostics and backtraces; no interactive TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | Partial | Runs indirectly via editor terminal tasks or custom `rust-analyzer` check commands. |
| Web | Partial | Available inside Rust Playground for quick snippet UB checks externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **`MIRIFLAGS` variable:** Passes interpreter options such as `-Zmiri-tree-borrows`, `-Zmiri-strict-provenance`, and `-Zmiri-disable-isolation` to `cargo +nightly miri`.
* **Deterministic seed flag:** `-Zmiri-seed=<n>` and `-Zmiri-preemption-rate=<p>` reproduce concurrency interleavings deterministically across CI runs.
* **Backtrace flag:** `-Zmiri-backtrace=full` prints allocation and deallocation stack frames for use-after-free and leak diagnostics.
* **Leak checker toggle:** `-Zmiri-ignore-leaks` suppresses intentional static test leaks when auditing external dependencies.
* **Nightly sysroot setup:** `rustup +nightly component add miri` installs the matched `miri` binary and rebuilds an instrumented test sysroot on first run.
* **Alignment flag:** `-Zmiri-symbolic-alignment-check` rejects pointers whose byte addresses only pass alignment by coincidence.
* **Tag GC tuning:** `-Zmiri-retag-fields` and borrow-tag tracking flags tune precision versus memory use on large `unsafe` collection tests.

---

## Architecture

```mermaid
flowchart LR
  Leaf["Unsafe Leaf Crates (srx-sandbox-sys, queues)"] --> Verify["srx-verify Tier 1 Runner"]
  Verify --> CLI["cargo +nightly miri test (Out-of-Process)"]
  CLI --> SB["Stacked Borrows (Default)"]
  CLI --> TB["Tree Borrows (-Zmiri-tree-borrows Advisory)"]
  SB --> Env["VerificationEnvelope (UB Findings)"]
  TB --> Env
```

* Keeping `Miri` strictly out-of-process isolates stable production builds (`Edition 2024`, Rust `1.100.x`, rolling MSRV `1.92.0+`) from nightly `rustc` internals.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`pushed 2026-12-19`):** Official `rust-lang/miri` holds `6,834` GitHub stars under dual `MIT` or `Apache-2.0` Rust project terms (SPDX reports `Apache-2.0`).
* **Shadow-memory UB detection:** Executes unit and property tests on MIR catching OOB accesses, use-after-free, uninitialized reads, invalid discriminants, alignment faults, leaks, and data races.
* **Stacked & Tree Borrows:** Keeps Stacked Borrows as default and offers `-Zmiri-tree-borrows` (~54% fewer false positives in cited evaluations) as an advisory model.
* **Strict provenance and determinism:** Tracks integer-pointer allocation IDs and adds `-Zmiri-seed=<n>` / `-Zmiri-preemption-rate=<p>` for reproducible concurrency interleavings.
* **Sandboxed default execution:** Blocks arbitrary host syscalls, filesystem writes, and network calls unless `-Zmiri-disable-isolation` is explicitly enabled.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `MIRIFLAGS` / `-Zmiri-tree-borrows` | Env / CLI | Selects experimental Tree Borrows aliasing state machine. | Logged as advisory signal alongside default Stacked Borrows. |
| `-Zmiri-seed=<n>` / `-Zmiri-preemption-rate` | Determinism | Reproduces thread interleavings across CI runs. | Used in `srx-verify` Tier 1 leaf-crate concurrency checks. |
| `-Zmiri-strict-provenance` | Provenance | Rejects invalid integer-to-pointer cast provenance loss. | Enabled on `unsafe` queue and FFI leaf crates in CI. |
| `-Zmiri-symbolic-alignment-check` | Alignment | Catches coincidental allocator alignment bugs on `x86_64`. | Prevents hidden ARM64/strict-target alignment faults. |
| `-Zmiri-disable-isolation` | Escape hatch | Allows host syscalls/FFI when testing external stubs. | Disallowed by default; skipped FFI never marks verified. |

---

## Developer Workflow Analysis

1. **Isolate `unsafe` leaf crates:** Sharbh concentrates `unsafe` code inside small leaf crates (platform FFI, ring buffers, lock-free queues) so MIR interpretation stays fast.
2. **Install matched nightly lane:** Dedicated CI jobs run `rustup +nightly component add miri` without touching Sharbh's stable production `cargo build` (`1.100.x`, MSRV `1.92.0+`).
3. **Run dual aliasing checks:** Execute unit and `proptest` suites under default Stacked Borrows and log advisory `-Zmiri-tree-borrows` results into `VerificationEnvelope`.
4. **Cover FFI boundaries separately:** Pair Miri with `cargo-fuzz` (ASan/TSan over C/C++ FFI) and optional `Verus` or `Kani` proofs so skipped FFI never hides UB.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `6,834` GitHub stars, pushed `2026-12-19`, SPDX license `Apache-2.0` (`rust-lang/miri`).
* **Aliasing model difference:** Tree Borrows evaluations cite roughly 54% fewer false-positive rejections than Stacked Borrows across tested Rust codebases.
* **Execution overhead:** Step-by-step MIR interpretation runs orders of magnitude slower than native binaries, limiting practical runs to focused leaf-crate test suites.

---

## Architectural Trade-offs, Security & User Pain Points

* **Dynamic path coverage only:** Executes only paths reached by tests; cannot prove universal UB absence across all symbolic inputs like `Verus` or `Kani`.
* **FFI blind spot:** Cannot interpret arbitrary C/C++ FFI calls (`libz3`, `libonnxruntime`, OS sandbox syscalls), requiring stubs, `-Zmiri-disable-isolation`, or native ASan/TSan lanes.
* **Nightly coupling risk:** Depends on a pinned nightly `rustc` release whose internal MIR representation changes frequently.
* **Experimental Tree Borrows:** `-Zmiri-tree-borrows` is not yet Rust's finalized aliasing specification, so passing Tree Borrows alone does not guarantee permanent soundness.
* **CI wall-clock cost:** Running `cargo miri` across full workspaces hits timeouts and encourages developers to skip checks.

---

## SWOT Analysis

* **Strengths:** Authoritative `rust-lang` UB detector (`6,834` stars), dual `MIT`/`Apache-2.0`, offline `rustup` install, strict provenance, and seeded deterministic concurrency checks.
* **Weaknesses:** Dynamic path coverage only, C/C++ FFI blind spot (`libz3`, `libonnxruntime`, syscalls), nightly `rustc` MIR coupling, and slow workspace-wide execution.
* **Opportunities:** Gives Sharbh fast Tier 1 UB auditing over isolated `unsafe` leaf crates while keeping stable builds untouched.
* **Threats:** Skipping C-FFI boundaries silently creates false safety confidence, and scattering `unsafe` into `srxd`/UI triggers slow timeouts that tempt developers to skip Miri.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Skipped/stubbed FFI paths can masquerade as fully verified runs. | Record explicit FFI-stub caveats inside `VerificationEnvelope`. |
| Tampering | Memory UB (`UAF`/aliasing) silently corrupts buffers in release builds. | Run Stacked Borrows + advisory Tree Borrows on every leaf crate. |
| Repudiation | Local manual `miri` runs omit seed and nightly toolchain metadata. | Hash `-Zmiri-seed`, nightly date, and flags inside `srx-audit.db`. |
| Information Disclosure | `-Zmiri-disable-isolation` lets buggy tests read host files or env. | Keep isolation enabled by default inside `srx-verify` CI lanes. |
| Denial of Service | Running Miri across full workspaces stalls CI past timeout limits. | Scope Miri strictly to small isolated `unsafe` leaf crates. |
| Elevation of Privilege | Mixing nightly `rustc` driver internals into stable `srxd` builds. | Invoke `cargo +nightly miri` strictly out-of-process in Tier 1 CI. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Miri (`rust-lang/miri`) | ASan / TSan (`cargo-fuzz`) | Sharbh Tiered (`Miri` + `fuzz` + `Verus`) |
| --- | --- | --- | --- |
| License | `MIT` / `Apache-2.0` | `MIT` / `Apache-2.0` | Core `MIT` (out-of-process CI) |
| Aliasing / provenance | Stacked & Tree Borrows | Not modeled at byte level | Full provenance + native sanitizers |
| C/C++ FFI coverage | Blind (requires stubs) | Full native sanitizer reach | Paired `Miri` + ASan/TSan fuzzing |
| Toolchain requirement | Pinned nightly `rustup` | Nightly fuzz lane only | Stable `1.100.x` production builds |
| Air-gap / offline mode | Fully offline via `rustup` | Fully offline after install | Fully offline CI verification |
| Operating cost / TCO | Slow on huge crates | Moderate fuzz CPU cost | Fast via isolated `unsafe` leaf crates |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **`unsafe` Rust engineer:** Needs immediate detection of subtle provenance, alignment, and aliasing UB invisible to native sanitizers.
* **CI operator:** Needs deterministic concurrency seeds (`-Zmiri-seed`) and fast runtimes scoped strictly to leaf crates.
* **Security team:** Needs honest separation between Miri-verified safe Rust and stubbed C-FFI boundaries inside `VerificationEnvelope`.
* **Switching friction and migration:** Running Miri in a dedicated nightly CI lane adopts UB detection with zero disruption to stable `cargo build`.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| False UB-free claim | C-FFI calls stubbed out during Miri test | Native FFI UB ships undetected | Critical | Pair Miri with `cargo-fuzz` ASan/TSan and mark stubs explicitly. |
| Nightly break noise | Upstream MIR change breaks pinned CI lane | Stalled PR checks across repo | Medium | Pin nightly date in CI lane; isolate from stable `cargo build`. |
| Unchecked `unsafe` sprawl | `unsafe` blocks spread into `srxd`/UI crates | Miri runs time out and get skipped | High | Restrict `unsafe` to small Miri-tested leaf crates only. |
| Hardware-masked alignment | Bug passes accidentally on `x86_64` heap | Crash or UB on strict ARM64 hosts | High | Enable `-Zmiri-symbolic-alignment-check` in Tier 1 CI runs. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems maintainers, unsafe-crate authors, and security verification teams who audit FFI, allocator, and lock-free concurrency code. |
| **Positioning & Messaging** | Official Rust MIR interpreter (`rust-lang/miri`) that detects undefined behavior via shadow memory, pointer provenance, Stacked Borrows, and `-Zmiri-tree-borrows`. |
| **Distribution & Acquisition Channels** | Official `rust-lang/miri` GitHub (`6,839` stars), `rustup +nightly component add miri`, `cargo +nightly miri test`, and Rust Playground Web snippets. |
| **Pricing, Packaging & Monetization** | Free open-source Rust component (`Apache-2.0` SPDX; dual `MIT` or `Apache-2.0` Rust project terms, `$0`) with zero commercial monetization. |
| **Sales Motion & Adoption Loop** | Zero-cost `rustup` install runs existing unit and `proptest` suites under Miri. CI teams then pin nightly lanes with `-Zmiri-seed` flags. |
| **Ecosystem, Partnerships & Moats** | First-party `rustc` MIR fidelity, Tree Borrows (~54% fewer cited false positives), and offline `rustup` packaging with zero external SMT dependencies. |
| **Retention, Expansion & Risks** | Slow workspace-wide interpretation, nightly `rustc` MIR churn, dynamic path limits, and C/C++ FFI blind spots (`libz3`, `libonnxruntime`) cause CI timeouts. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Run `Miri` (`cargo +nightly miri`) out-of-process inside `srx-verify` Tier 1 CI lanes (`specs/verify.md`, `specs/kernel.md`) scoped to isolated `unsafe` leaf crates (`srx-sandbox-sys`, queues).
* **Zero-lock-in land-and-expand:** Keep production `cargo build` on stable Rust `1.100.x` (`Edition 2024`, MSRV `1.92.0+`). Log Stacked Borrows, Tree Borrows, and `-Zmiri-seed` in `VerificationEnvelope` / `srx-audit.db`, and pair C-FFI boundaries with `cargo-fuzz` and optional `Verus`/`Kani`.
* **Boundary messaging:** Never link nightly `rustc` MIR internals into `srxd` or UI crates, and never report stubbed C-FFI paths as Miri-verified safety.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Authoritative first-party Rust UB interpreter maintained alongside `rustc` under permissive `Apache-2.0` / `MIT` terms.
* Catches subtle provenance and Stacked/Tree Borrows aliasing bugs that native ASan and Valgrind miss.
* Installs offline via `rustup` without external C++, OCaml, or SMT solver toolchains.

### How Sharbh Outperforms or Uses It
* **Out-of-process Tier 1 `Interop`:** `srx-verify` invokes `cargo +nightly miri` externally inside dedicated CI lanes (`ADR-0007`, `ADR-0009`) without tying Sharbh's stable `cargo build` to nightly `rustc`.
* **Leaf-crate isolation:** Sharbh concentrates `unsafe` code inside small leaf crates (platform FFI, ring buffers, lock-free queues) so Miri stays fast and actionable.
* **Dual aliasing audit:** Runs unit and `proptest` suites under default Stacked Borrows and logs advisory `-Zmiri-tree-borrows` results for comparison.
* **Layered verification pairing:** Pairs Miri with `cargo-fuzz` (ASan/TSan over FFI boundaries) and optional `Verus` or `Kani` proofs for synchronous unsafe invariants (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit
* No production daemon or UI build dependency on nightly `rustc` or Miri compiler-driver APIs.
* No misreporting of skipped or stubbed C-FFI boundaries as Miri-verified safety.
* No scattering of `unsafe` blocks across high-level `srxd` or UI crates outside Miri-tested leaf modules.

---

## Primary Sources

* [rust-lang/miri GitHub repository](https://github.com/rust-lang/miri)
* [Miri README and flags reference](https://github.com/rust-lang/miri#running-miri)
* [Tree Borrows documentation](https://perso.crans.org/vanille/treebor/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Shulini ADR](../../adr/0009-shulini.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
