# WebAssembly / WASI Component Model (`0.2` & `0.3`)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [WebAssembly/WASI](https://github.com/WebAssembly/WASI) | [wasi.dev](https://wasi.dev) | [wasmtime.dev](https://wasmtime.dev)
* **Access & License:** Open standard (**Apache-2.0 WITH LLVM-exception** for WASI specs/Wasmtime; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** **WIT** interface DSL + Canonical ABI + **`WASI 0.3.0`** native async (`async func`, `stream<T>`, `future<T>`) + **`wasmtime` `46+`** reference runtime
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `WebAssembly/WASI` | SPDX `NOASSERTION` | release `v0.3.3` | stars `5,863` | pushed `2026-12-08` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wasmtime run` executes WASI `0.2` and `0.3` components out of the box (`wasmtime 46+`). |
| **TUI** | Indirect | Hosts sandboxed TUI/CLI plugins compiled to `wasm32-wasip2` / `wasm32-wasip3`. |
| **Desktop GUI** | Indirect | Powers isolated third-party ADE plugins inside disposable `srx-wasm` worker processes. |
| **IDE** | Indirect | Language-agnostic plugin ABI across Rust, JS, Python, Go, and C# guests. |
| **Web** | Full | `wasmtime serve` runs `wasi:http` service/middleware worlds; browsers execute core WASM natively. |
| **Mobile** | Partial | Embedded/interpreter modes run where JIT is restricted (iOS). |
| **Tablet** | Partial | Same iOS/Android constraints as mobile. |
| **TV** | Minimal | Optional sandboxed plugin execution only. |

### Hidden Flags, Environment Variables, and Wrappers

* **WASI `0.3.0` ratification (June 11, 2026):** Baked native async execution directly into the Component Model Canonical ABI (`v0.3.3` latest patch).
* **Death of `wasi:io` workarounds:** Replaces manual `pollable`, `input-stream`/`output-stream`, and `start-*/finish-*` state machines with first-class `async func`, `stream<T>`, and `future<T>` primitives.
* **Dual-world detection:** `wasmtime 46+` `wasmtime serve` detects WASI `0.3` service/middleware worlds or falls back to WASI `0.2` `wasi:http/proxy` automatically without experimental flags.

---

## Core Concepts and Technical Mechanisms

* **Capability-based security model:** Guest components possess *zero* ambient access to filesystem paths, sockets, clocks, or env vars. Every resource arrives explicitly as a typed host-granted handle.
* **Native async (`WASI 0.3`):** Solves the WASI `0.2` "sandwich problem" by owning scheduling and wake-up propagation inside the host event loop, letting multi-component pipelines (`Client -> Middleware -> Worker -> Host`) stream data with backpressure and zero dropped wake-ups.
* **First-class WIT primitives:** Translates `async func`, `stream<T>`, and `future<T>` directly into Rust `async fn`, JS `Promise`, and Python coroutines via bindings generators.
* **Refactored `wasi:http` worlds:** Organizes HTTP pipelines into composable service and middleware components chaining cleanly with sub-millisecond in-process overhead.
* **Cross-language ABI:** Any language compiling to the Component Model links safely behind linear-memory isolation and strict WIT type contracts.

```mermaid
flowchart LR
    Guest["Untrusted Plugin (Rust / JS / Python / Go)"] --> Wit["WIT Interface (async func / stream / future)"]
    Wit --> Abi["WASI 0.3 Canonical ABI"]
    Abi --> Host["srx-wasm Worker (wasmtime 46+)"]
    Host --> Gate["AgentPolicyGate (Cedar Capability Checks)"]
```

---

## Release Notes and Feature Evolution

* **`WASI 0.3.0` ratification (`2026-06-11`) & `v0.3.3` (verified `2026-12-08`, `5,863` stars):** Adds native async execution to the Component Model Canonical ABI.
* **`wasmtime 46+` dual-world support:** `wasmtime serve` detects WASI `0.3` service/middleware worlds or WASI `0.2` `wasi:http/proxy` without experimental flags.
* **End of `wasi:io` polling glue:** Replaces manual `pollable` and `start-*/finish-*` wrappers with `async func`, `stream<T>`, and `future<T>`.
* **Security hardening lessons:** Real-world plugin host bugs (`CVE-2026-138334`) drive strict canonicalized path exports across all WIT host bindings.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `wasmtime run` / `wasmtime serve` | CLI | Runs WASI `0.2`/`0.3` components and HTTP service/middleware worlds | Out-of-process `srx-wasm` worker invocation |
| `wasm32-wasip2` / `wasm32-wasip3` | Build target | Selects WASI `0.2` polling or WASI `0.3` native-async ABI | Dual-world plugin loader in `srx-wasm` |
| WIT `async func` / `stream<T>` / `future<T>` | Contract | Maps native async streams directly to Rust/JS/Python coroutines | First-party `srx:plugin` WIT interface |
| Fuel / epoch preemption | Runtime | Bounds guest CPU ticks and interrupts infinite loops | Mandatory per-invocation limit in `srx-wasm` |
| Canonicalized path exports | Host ABI | Resolves symlinks and rejects `..` escapes before host I/O | `Cedar` + realpath guard (`CVE-2026-138334` class) |

---

## Developer Workflow Analysis

1. **Multi-language plugin authoring:** Third-party authors compile Rust, JS, Python, or Go plugins to `wasm32-wasip3` against strict WIT contracts.
2. **Fail-closed capability grant:** Developers inspect requested filesystem, socket, and env capabilities approved by `Cedar` before plugin activation.
3. **Disposable worker execution:** `srx-wasm` executes guest code inside an isolated child process with fuel metering and memory ceilings.
4. **Zero-downtime `0.2` migration:** Legacy `wasm32-wasip2` components continue to run via dual-world detection while plugins adopt native async `0.3`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `5,863` GitHub stars (`WebAssembly/WASI`, `v0.3.3`, pushed `2026-12-08`); `WASI 0.3.0` ratified `2026-06-11`.
* **Runtime footprint:** Exact cold-start latency, fuel-metering overhead, and peak RSS of `srx-wasm` (`wasmtime 46+`) remain `Unmeasured` until `v0.1.0` plugin worker benchmarks run.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Strong linear-memory and capability isolation for untrusted plugin code. *Caveat:* Host-imported functions remain the true trust boundary — uncanonicalized paths in host exports bypass WASM sandboxing (see Zellij `CVE-2026-138334`).
* **CVEs and advisories:** Track runtime CVEs specifically inside **`wasmtime`** (Cranelift/GC/async edge cases) rather than the spec repo alone. Patch `wasmtime` promptly and confine it inside disposable `srx-wasm` worker processes.
* **Binary size and compile time (pain point):** Linking `wasmtime` + Cranelift directly into `srxd` bloats the core daemon far past `<50 MB` idle RSS and slows rebuilds.
* **Ecosystem transition (pain point):** Migrating plugins from `wasi:io` (`0.2`) to native async (`0.3`) requires dual-world shims during the transition period.
* **JIT ban on iOS (pain point):** Mobile platforms disallow writable+executable JIT pages, restricting native desktop plugins to server/desktop/interpreter profiles.

---

## Architectural Trade-offs and Limitations

* **Heavy host runtime:** Must live in an isolated out-of-process `srx-wasm` worker — never inside `srxd --no-default-features` or `srx-editor`.
* **Not an OS replacement for native tools:** Arbitrary native binaries (`cargo`, `git`, `python`) still require `Tier1MicroVm` / `Tier2OsSandbox` (`srx-sandbox`).
* **Host-export bug surface:** Every WIT host import must enforce strict path canonicalization, byte caps, fuel limits, and `Cedar` checks.
* **`0.2` vs `0.3` split:** Plugins targeting older toolchains still emit `0.2` components requiring fallback handling.

---

## How Sharbh Surpasses or Uses This

### What Makes WASI 0.3 Effective Today

* Ratified `2026-06-11` with `wasmtime 46+` default support, eliminating `wasi:io` polling boilerplate via native `async func`, `stream<T>`, and `future<T>`.
* Delivers clean capability-based sandboxing for third-party multi-language ADE plugins with zero ambient host access.

### How Sharbh Outperforms or Uses It

* **`Foundation` plugin ABI (`srx-wasm`):** Keeps `wasmtime` strictly isolated inside disposable `srx-wasm` worker processes (`ADR-0002`, `ADR-0003`, `FF-022`), zero bytes linked into `srxd`, `srx-pty`, or `srx-editor`.
* **Capability-mapped `Cedar` + fuel limits:** Grants every plugin explicit least-privilege WIT handles backed by `Cedar` policies, CPU fuel/epoch preemption, memory caps, and canonicalized path checks (blocking `CVE-2026-138334`-class traversal). Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding `wasmtime` directly inside core daemons (`Zellij`) or editor syntax engines (`RSCode`).
* Exposing uncanonicalized host filesystem exports to untrusted guest plugins.
* Running guest plugins without CPU fuel limits or memory ceilings.

---

## Primary Sources

* [WebAssembly WASI GitHub Repository](https://github.com/WebAssembly/WASI)
* [WASI 0.3.0 Announcement (`wasi.dev`)](https://wasi.dev)
* [Bytecode Alliance — Wasmtime 46 & WASI 0.3](https://bytecodealliance.org)
* [WASI Releases (`v0.3.3`)](https://github.com/WebAssembly/WASI/releases)

---

## Cross-References

* [Zellij Dossier](../zellij/README.md)
* [wasmCloud Dossier](../wasmcloud/README.md)
* [Cedar Policy Dossier](../cedar-policy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
