# MoonBit

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [moonbitlang/moonbit-docs](https://github.com/moonbitlang/moonbit-docs)
* **Access & License:** **Apache-2.0** core standard libraries; **Source-Available** compiler (non-OSI license — cannot be linked or embedded into Sharbh's core)
* **Language / Stack:** Statically-typed multi-target language compiling to compact WebAssembly (WASM/WASI), JS, and native code
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MoonBit** (`moonbitlang/*`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moonbitlang/moonbit-docs` | SPDX `NOASSERTION` | release `v1.0.0-rc2` | stars `2,607` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

MoonBit is designed for fast compilation, small WebAssembly binaries, and strict static checking suited to sandboxed cloud/edge and LLM-generated plugin workloads:

* **Compact WASM/WASI output:** Emits markedly smaller WebAssembly binaries than GC-less full-runtime languages, making cold-start instantiation fast inside `wasmtime` hosts.
* **Strict static typing & diagnostics:** Clear type errors, exhaustive pattern matching, and deterministic formatting reduce syntax/logic failure rates in LLM-generated code.
* **Multi-target backend:** Emits WASM, JavaScript, and native outputs from one toolchain.

### Critical License Boundary Hazard

> **Mixed License Trap:** MoonBit's core libraries are **Apache-2.0**, but the **MoonBit compiler itself is Source-Available** (non-OSI).
>
> Under Sharbh's `AGENTS.md` Section 1 clean-room rule and Section 17.2 external binary policy:
> * **Never** link, vendor, or copy MoonBit compiler source code or prebuilt compiler binaries into Sharbh's `MIT` core or release archives.
> * Invoke the compiler strictly as an **externally user-installed CLI** (`srx doctor`) if enabled.

---

## Architectural Trade-offs & Limitations

* **Non-OSI compiler license:** Blocks redistribution, embedded compilation inside Sharbh's workspace, and permissive forkability.
* **Smaller ecosystem than Rust:** Fewer audited security, crypto, and systems libraries than `crates.io`.
* **External build dependency:** Requires separate user-managed installation of `moon` CLI outside Cargo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small WASM artifact sizes and strict compiler feedback make MoonBit a practical target language for AI-authored sandboxed WASI extensions and edge functions.
* Apache-2.0 standard library permits clean consumption of compiled guest artifacts when produced externally.

### How Sharbh Outperforms or Uses It
* **External WASI guest compiler (`Interop` only):**
  * Developers with `moon` installed externally can author Sharbh plugins or workspace projects targeting WASI and execute the compiled `.wasm` modules inside **`srx-wasm` (`wasmtime 48.0.x` LTS)** under `fuel`, linear-memory caps, and `Cedar` capability grants—zero compiler source or binary bundled.
  * **First-party plugin path stays 100% OSI permissive:** Sharbh recommends **Rust -> `wasm32-wasip2` / `WASI 0.3`** (and `psychoscript` MIT for zero-build JS PTC scripts) as primary plugin toolchains so contributors stay fully inside `MIT OR Apache-2.0` tooling offline.
  * **Non-Cargo SBOM enforcement:** Any optional MoonBit `.wasm` guest enters CAS storage with content hash + external attribution metadata under Section 17.2.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles or links a **Source-Available** compiler into Sharbh's `MIT` distribution.
* Never gates Sharbh's plugin ecosystem, WASI runtime, or offline developer workflows on MoonBit availability.
* Never executes compiled guest `.wasm` modules without `wasmtime` `fuel`, memory limits, and capability attenuation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 17.2, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
