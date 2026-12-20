# wasmCloud

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [wasmCloud/wasmCloud](https://github.com/wasmCloud/wasmCloud)
* **Access & License:** CNCF Incubating (November 2024), **Apache-2.0**
* **Language / Stack:** Rust host runtime (`wasmtime` + Cranelift JIT) linked over a NATS **`wRPC` lattice** for WebAssembly Component Model (`WASI` 0.2 / 0.3) workloads
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`wasmCloud`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wasmCloud/wasmCloud` | SPDX `Apache-2.0` | release `v2.14.0` | stars `2,520` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`wasmCloud` (`v2.14.0`) is a CNCF Incubating (`Apache-2.0`) distributed WebAssembly orchestrator built in Rust over `wasmtime` and NATS `wRPC` lattices for edge, multi-cloud, and Kubernetes clusters.

* **Component Model first:** Executes polyglot `WASI` Preview 2 (and expanding Preview 3) components defined with WIT interfaces (`wasi:http`, `wasi:keyvalue`, `wasi:blobstore`, `wasi:filesystem`, `wasi:clocks`).
* **Location-transparent `wRPC` lattice:** Routes typed WIT RPC calls across hosts over NATS so components invoke capability providers identically locally or across clusters.
* **NATS supercluster topology:** Uses NATS gateways and leaf nodes for flat multi-region discovery, load balancing, and failover without manual IP wiring.
* **Declarative deployment (`wadm` / K8s):** Reconciles component scaling and capability links declaratively via `wadm` manifests or Kubernetes operators.
* **`wasmtime` execution core:** Uses Bytecode Alliance `wasmtime` with Cranelift compilation, strict memory isolation, and store-reuse optimizations (`proxy_handler_reuse`) on hot HTTP paths.
* **Shared `srx-wit` heritage:** Aligns cleanly with Sharbh's local `srx-wasm` runtime (`wasmtime 48.0.x` LTS) and Bytecode Alliance WIT schemas.
* **Optional burst role:** Targets only components tagged `async-distributable` when solo local execution expands onto shared cluster nodes.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `wash` CLI builds, signs, pushes, starts, links, and inspects Wasm components and local lattices. |
| TUI | Partial | Terminal watch logs and lattice inspection commands; no full-screen IDE TUI. |
| Desktop GUI | None | No native standalone desktop app. |
| IDE | Partial | Integrates with standard Rust/Go/JS IDE toolchains plus `wash` tasks. |
| Web | Partial | Optional web dashboard UIs for lattice visualization and component deployment. |
| Mobile | None | No mobile host or IDE client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Store reuse optimization:** `proxy_handler_reuse` keeps `wasmtime` stores warm between incoming HTTP requests to avoid per-call allocation overhead.
* **NATS lattice env vars:** Host connection strings, lattice prefixes, and NKey/JWT credentials isolate multi-tenant `wRPC` namespaces.
* **CVE-floor assertion:** `srx-cluster` refuses remote component dispatch unless the target `wasmCloud` host attests a patched `wasmtime` version meeting Sharbh's `48.0.x` LTS security baseline.
* **Artifact signing:** Supports signed OCI/Wasm digests compatible with `sigstore` offline and SLSA verification bundles.

---

## Architecture

```mermaid
flowchart LR
  Plugin["srx-wit Wasm Component (MIT / Apache-2.0)"] --> Local["srx-wasm (Local wasmtime 48.0.x LTS, Zero NATS)"]
  Plugin --> Gate["async-distributable + CVE-Floor Gate"]
  Gate --> Cluster["srx-cluster (async-nats + Sigstore Verify)"]
  Cluster --> Lattice["wasmCloud wRPC Lattice (NATS Supercluster)"]
  Lattice --> Host["Remote wasmCloud Host (wasmtime + Providers)"]
```

* Local plugins execute directly inside disposable `srx-wasm` processes with zero broker latency; only explicitly distributable jobs burst onto `wasmCloud`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,520` GitHub stars, release `v2.14.0`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`wasmCloud/wasmCloud`).
* **Governance tier:** CNCF Incubating project (accepted November 2024).
* **Benchmark note:** Sharbh contains no measured `wRPC` hop latency comparison between local in-process `srx-wasm` calls and remote NATS-backed `wasmCloud` lattice execution.

---

## Architectural Trade-offs, Security & User Pain Points

* **NATS broker overhead:** Running a `nats-server` lattice on a single developer laptop adds unnecessary memory, port, and scheduling weight for local plugins.
* **`wasmtime` CVE floor skew:** Remote `wasmCloud` hosts running unpatched older `wasmtime` builds expose Cranelift sandbox escape vulnerabilities unless gated by version attestation.
* **Distributed failure semantics:** Network partitions, NATS reconnects, and `wRPC` timeouts turn fast deterministic local calls into retryable distributed RPCs.
* **Capability drift risk:** Granting broad remote HTTP, KV, or filesystem provider links breaks least-privilege invariants enforced locally by `Cedar`.
* **Operational complexity:** Deploying `wadm`, NATS superclusters, and host key rotation demands cluster platform staffing beyond solo ADE defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Runs polyglot capability-sandboxed `WASI` 0.2/0.3 components across heterogeneous edge and cluster nodes under CNCF Incubating `Apache-2.0` governance.
* Reuses NATS infrastructure already supported by Sharbh's optional `ClusterEventBus` (`async-nats`).

### How Sharbh Outperforms or Uses It
* **Write once in `srx-wit`, burst optionally:** Plugins execute locally inside `srx-wasm` (`wasmtime 48.0.x` LTS, `fuel`, linear-memory caps, CAS FD loading) with zero NATS tax; only `async-distributable` components burst to `wasmCloud` through `srx-cluster`.
* **CVE-floor and signature gates:** Blocks remote dispatch to any `wasmCloud` host lacking attested patched `wasmtime` builds, and verifies `sigstore` / SLSA digests before execution.
* **Least-privilege parity:** Maps `Cedar` capability policies onto remote provider link grants so burst execution cannot escalate permissions.

### Structural Weaknesses Sharbh Refuses to Inherit
* No NATS `wRPC` lattice required to execute local IDE plugins offline.
* No unverified remote `wasmtime` hosts allowed to silently downgrade sandbox patch floors.
* No implicit conversion of synchronous local plugin calls into flaky distributed RPCs.

---

## Primary Sources

* [wasmCloud/wasmCloud GitHub repository](https://github.com/wasmCloud/wasmCloud)
* [wasmCloud official documentation](https://wasmcloud.com/docs/)
* [wRPC specification and repository](https://github.com/bytecodealliance/wrpc)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 17.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
