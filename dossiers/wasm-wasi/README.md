# WebAssembly / WASI Component Model (`0.2` & `0.3`)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [WebAssembly/WASI](https://github.com/WebAssembly/WASI) | [wasi.dev](https://wasi.dev) | [wasmtime.dev](https://wasmtime.dev)
* **Access & License:** Open standard (**Apache-2.0 WITH LLVM-exception** for WASI specs/Wasmtime; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** **WIT** interface DSL + Canonical ABI + **`WASI 0.3.0`** native async (`async func`, `stream<T>`, `future<T>`) + **`wasmtime` `46+`** reference runtime
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `WebAssembly/WASI` | SPDX `NOASSERTION` | release `v0.3.3` | stars `5,865` | pushed `2026-12-08` | verified `2026-12-21` (`github-api`)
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
* **Dual-world runtime detection:** `wasmtime 46+` `wasmtime serve` runs both `WASI 0.3` service/middleware worlds and legacy `WASI 0.2` `wasi:http/proxy` worlds without experimental flags.
* **End of `wasi:io` polling glue:** Replaces manual `pollable`, `input-stream`, `output-stream`, and `start-*/finish-*` wrappers with native `async func`, `stream<T>`, and `future<T>`.
* **Host-export canonicalization rule:** Resolves symlinks and rejects `..` traversal before host I/O to prevent `CVE-2026-138334`-class sandbox escapes inside WIT bindings.
* **Fuel and epoch preemption:** Bounds guest CPU ticks and interrupts infinite loops inside isolated `srx-wasm` worker processes.
* **Mobile JIT constraint:** Respects iOS bans on writable+executable JIT pages by limiting JIT plugins to desktop/server profiles and interpreter modes.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ratified `WASI 0.3.0` (`2026-06-11`, `v0.3.3`) brings native async (`async func`, `stream<T>`, `future<T>`) to Component Model. | Heavy `wasmtime` + Cranelift host bloats core daemons past `<50 MB` idle RSS if linked in-process. |
| Capability-based isolation grants zero ambient access to host paths, sockets, clocks, or env vars. | Host-imported WIT functions remain the real trust boundary (`CVE-2026-138334` path traversal lesson). |
| `wasmtime 46+` supports dual `0.2`/`0.3` worlds cleanly across Rust, JS, Python, Go, and C# guests. | `wasi:io` (`0.2`) -> native async (`0.3`) migration forces dual-world shims during ecosystem transition. |
| Permissive `Apache-2.0 WITH LLVM-exception` standard (`5,863` stars) with composable `wasi:http` pipelines. | Mobile OS JIT bans (iOS) restrict high-speed native compilation outside desktop and server hosts. |

| Opportunities | Threats |
| :--- | :--- |
| Run untrusted third-party ADE plugins strictly inside disposable out-of-process `srx-wasm` workers. | Cranelift, GC, or async CVEs inside `wasmtime` require rapid patching and outer OS confinement. |
| Bind every WIT capability grant directly to Z3-checked `Cedar` policies and fuel/memory limits. | Embedding `wasmtime` inside core `srxd` or `srx-editor` destroys build speed and idle budgets. |
| Standardize first-party `srx:plugin` WIT interfaces for cross-language community extensions. | Native CLI tools (`cargo`, `git`, `python`) still need `Tier1MicroVm` / `Tier2OsSandbox` outside WASM. |
| Combine `stream<T>` backpressure with sub-millisecond in-process middleware chains for plugin hooks. | Uncanonicalized third-party host bindings allow path escapes even inside valid WASM sandboxes. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `WASI 0.3` + `wasmtime 46+` as Sharbh's `Foundation` plugin ABI inside isolated `srx-wasm` worker processes (`ADR-0002`, `ADR-0003`).
* **WO (Weaknesses + Opportunities):** Keep zero bytes of `wasmtime` inside `srxd`, `srx-pty`, or `srx-editor` while keeping dual `0.2`/`0.3` loader compatibility.
* **ST (Strengths + Threats):** Pair WIT capability handles with `Cedar` policies, canonicalized `realpath` checks, CPU fuel limits, and memory ceilings.
* **WT (Weaknesses + Threats):** Never trust host-export inputs unvalidated or execute native binaries outside `srx-sandbox` microVM/OS jails.

## Competitive Positioning and TCO

| Dimension | WASI `0.3` / `wasmtime 46+` | Direct Rivals (`firecracker` / native scripts) | Sharbh (`srx-wasm` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0 WITH LLVM-exception`; \$0 license, self-hosted disposable workers. | `firecracker`: Linux KVM microVMs. Native scripts: zero sandbox. | `MIT` core invoking out-of-process `srx-wasm` (`wasmtime 46+`) lazily. |
| **Idle Footprint** | `srx-wasm` cold start and peak RSS remain `Unmeasured` until `v0.1.0` benchmarks. | `firecracker`: `<5 MiB` VMM RSS (Linux only). | Zero `wasmtime` bytes in `<50 MB` idle `srxd`; spawned on demand only. |
| **Offline / Air-Gap** | 100% offline local component execution and pre-compiled caches. | Both run offline locally. | 100% offline plugin execution with pinned local `.wasm` digests. |
| **Extensibility** | WIT contracts, `async func`, `stream<T>`, `future<T>`, `wasi:http`, multi-language. | `firecracker`: arbitrary Linux binaries. | `srx:plugin` WIT interface complementing `MCP` and `ACP` v2. |
| **Governance / License** | `Apache-2.0 WITH LLVM-exception` (`WebAssembly/WASI`, `5,863` stars). | `firecracker`: `Apache-2.0`. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Language Plugin Author** | Ship one sandboxed extension written in Rust, JS, Python, or Go with native async streaming. | Must juggle `wasi:io` (`0.2`) and `0.3` toolchains during ecosystem migration. | Low: open standard WIT interfaces compile across compliant hosts. | First-party `srx:plugin` WIT contract with dual-world `0.2`/`0.3` support. |
| **ADE Platform Architect** | Execute untrusted community extensions without risking host files, env vars, or core RSS. | Linking `wasmtime` in-process bloats daemon size and risks host-export bugs. | Low: isolated worker IPC decouples plugins cleanly from `srxd`. | Out-of-process `srx-wasm` workers with fuel/epoch limits and `Cedar` grants. |
| **Security Auditor** | Verify every plugin holds strictly explicit capabilities and cannot hang CPU or escape dirs. | Must inspect both `wasmtime` patch levels and every host-imported function. | Low: explicit WIT imports make capability inventories readable statically. | `Cedar`-verified WIT grants plus canonicalized path guards on every export. |

## STRIDE Threat Model

| Threat Category | Attack Vector in WASI / Wasmtime | Current Mitigation (`v0.3.3` / `46+`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `.wasm` bundle impersonates a trusted plugin or requests broad WIT imports. | Capability-based imports declare required handles explicitly. | Pin SHA-256 plugin digests and display `Cedar` capability review before run. |
| **Tampering** | Guest passes `..` or symlinks to host WIT filesystem export (`CVE-2026-138334` class). | Spec relies on host-side capability validation and preopened dirs. | Canonicalize paths, use `openat2`, and reject escapes fail-closed in `srx-wasm`. |
| **Repudiation** | Plugin performs side effects through host calls without attributable trace records. | Host runtime owns all imported I/O calls directly. | Log every WIT capability grant and host call inside hash-chained `srx-audit`. |
| **Information Disclosure** | Ambient host env vars or broad preopened dirs leak secrets into guest memory. | Zero ambient host access unless host grants explicit handles. | Deny host env/secrets by default; grant scoped virtual handles via `Cedar`. |
| **Denial of Service** | Infinite loop or memory allocation spike hangs host event loop. | Wasmtime fuel metering, epoch interruption, and linear-memory caps. | Mandatory per-invocation fuel, wall-clock timeout, and worker RSS kill-switch. |
| **Elevation of Privilege** | Cranelift/GC/async bug escapes linear memory into host process. | Memory-safe Rust host + ongoing Bytecode Alliance security patches. | Run `wasmtime` inside disposable child `srx-wasm` wrapped by `Tier2OsSandbox`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Host-export path traversal (`CVE-2026-138334` class)** | Critical | Low | Guest reads/deletes host files outside preopened dir. | Canonical `realpath` containment assertion failure. | Reject escaping path fail-closed; enforce scoped `openat2` handles. |
| **Linking `wasmtime` bloats core `srxd` binary** | Medium | High | Exceeds `<50 MB` idle RSS and slows incremental Cargo builds. | CI binary-size check and `srxd --no-default-features` gate. | Keep `wasmtime` isolated strictly inside optional `srx-wasm` worker binary. |
| **Guest infinite loop burns CPU indefinitely** | Medium | High | Worker stalls and slows parallel IDE tasks. | Fuel exhaustion or epoch preemption interrupt trigger. | Kill disposable worker process cleanly and emit timeout diagnostic. |
| **Cranelift/runtime CVE exposes host worker** | Critical | Low | Untrusted plugin compromises `srx-wasm` worker process. | Upstream Bytecode Alliance advisory and version pin check. | Patch `wasmtime` promptly; outer `Tier2OsSandbox` contains blast radius. |
| **`wasi:io` `0.2` plugin fails `0.3` loader** | Low | High | Legacy plugin refuses to start after toolchain upgrade. | Component world mismatch error on instantiate. | Auto-detect `0.2` vs. `0.3` world transparently via dual-world loader. |
| **iOS JIT restriction blocks native plugin speed** | Low | Medium | Mobile companion cannot execute JIT-compiled plugins. | Target platform check (`target_os = "ios"`). | Run plugins remotely on desktop `srxd` or fall back to interpreter mode. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Language toolchain authors, platform architects, and ADE/edge runtime teams who need polyglot, capability-sandboxed third-party extensions (`Rust`, `JS`, `Python`, `Go`, `C#`). |
| **Positioning & Messaging** | Positions `WASI 0.3.0` (`v0.3.3`, `5,865` stars) and `wasmtime 46+` as the open capability-based standard replacing `wasi:io` polling with native `async func`, `stream<T>`, and `future<T>`. |
| **Distribution & Acquisition Channels** | Distributes via Bytecode Alliance specs (`wasi.dev`), `wasmtime` CLI/library releases (`wasmtime run` / `wasmtime serve`), and `wasm32-wasip2`/`wasm32-wasip3` compiler targets. |
| **Pricing, Packaging & Monetization** | Open standard and reference runtime under `Apache-2.0 WITH LLVM-exception` (`$0` license cost; GitHub classifier reports `NOASSERTION` on the spec repo). |
| **Sales Motion & Adoption Loop** | Drives adoption through zero-ambient-access WIT contracts and dual-world `wasmtime 46+` detection so legacy `0.2` components run seamlessly during `0.3` upgrades. |
| **Ecosystem, Partnerships & Moats** | Anchored by Bytecode Alliance governance, composable `wasi:http` service/middleware pipelines, and cross-language Canonical ABI bindings. |
| **Retention, Expansion & Risks** | Risks include bloating core daemons past `<50 MB` RSS if linked in-process, host-export path traversal (`CVE-2026-138334` class), and iOS JIT bans. |

### Sharbh Counter-GTM Playbook

* Adopt `WASI 0.3` and `wasmtime 46+` as Sharbh's `Foundation` plugin ABI (`ADR-0002`, `ADR-0003`, `FF-022`) behind `srx:plugin` WIT traits with clear `Apache-2.0 WITH LLVM-exception` attribution.
* Isolate `wasmtime` inside disposable out-of-process `srx-wasm` workers with zero bytes in `srxd`, `srx-pty`, or `srx-editor`. Enforce SHA-256 pins, fuel/epoch preemption, `Cedar` grants, and `openat2` path canonicalization.
* Wrap `wasmtime` cleanly instead of forking its Cranelift/GC engine prematurely. Confine native CLI binaries inside `Tier1MicroVm` / `Tier2OsSandbox` (`srx-sandbox`) and keep dual `0.2`/`0.3` compatibility.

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
