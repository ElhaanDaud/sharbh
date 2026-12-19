# Sharbh Normative Crate Specifications Index

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Phase:** `/egm-draft` (Normative Specifications)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [README](../README.md) | [Feature Specs](../features/README.md) | [ADR Index](../adr/README.md) | [Design Index](../design/INDEX.md) | [Workspace Rules](../AGENTS.md)

This folder holds nine normative pure-Rust crate specifications for Sharbh. Each document defines crate boundaries, Rust traits, wire or storage contracts, security invariants, and verification gates.

---

## 1. Normative Specification Catalog

| Spec | Owned Crates and Binaries | Frozen ADRs | Primary Scope |
| :--- | :--- | :--- | :--- |
| [proto.md](./proto.md) | `srx-proto`, `srx-wit` | `ADR-0004`, `ADR-0006`, `ADR-0007` | Framed `postcard` RPC, peer auth, `SCM_RIGHTS` rings, typed offsets, dual OIDs, envelopes, `WASI 0.3` WIT. |
| [kernel.md](./kernel.md) | `srxd`, `srx-kernel`, `srx-store` | `ADR-0002`, `ADR-0003`, `ADR-0006`, `ADR-0007` | `<50 MB` kernel, Task DAG IR, 4 SQLite WAL DBs, leases, `HolisticCheckpoint`, 5 breakers, broker, inbox. |
| [sandbox.md](./sandbox.md) | `srx-sandbox`, `srx-policy`, `srx-wasm` | `ADR-0007` | Three control axes, `Cedar` + `OPA`, OS confinement, local-CA egress proxy, `Argon2id` helper, `WASI 0.3`. |
| [pty.md](./pty.md) | `srx-pty`, `srx-oracle` | `ADR-0005` | Persistent mux, `VtBackend`, `OSC 133`/`7501`/`7577`, child reaping, isolated oracle barrier. |
| [compute.md](./compute.md) | `srx-remote`, `srx-cluster`, `srx-telemetry` | `ADR-0006`, `ADR-0007` | Routed `srx compute`, multi-arch pools, lazy K8s burst, 9 local-default traits, local telemetry. |
| [agent.md](./agent.md) | `srx-agent`, `srx-llm`, `srx-index`, `srx-dream`, `srx-debug` | `ADR-0003`, `ADR-0006` | Agent loop, `CAS` compression, `opencode-ai` transport, auth rotation, FTS5/SCIP, sleep-time, `DAP` debug. |
| [collab.md](./collab.md) | `srx-vcs`, `srx-collab`, `srx-voice` | `ADR-0002`, `ADR-0003` | Git 3.0, CoW worktrees, `loro` CRDT, `BEP 52`/`BEP 27`, `iroh` + blind-TLS 443, A/V, voice. |
| [surfaces.md](./surfaces.md) | `srx`, `srx-tui`, `srx-ui`, `srx-editor`, `srx-web`, `srx-mobile`, `srx-tablet`, `srx-tv`, `srx-design`, `srx-icons` | `ADR-0001`, `ADR-0004` | Six first-party interfaces, `ropey`, `gpui`, `Ratatui`, `MCP Apps`, `srx-design`, `AccessKit`, `Lucide`. |
| [verify.md](./verify.md) | `srx-verify`, `srx-lint`, CI gates | `ADR-0003` | Three verification lanes, `Bucket D`/`N`, `harper-core` STE-100 lint, `DEFERRED.md`, SBOM, `sigstore`. |

---

## 2. Workspace Dependency DAG and Isolation Walls

```mermaid
flowchart TD
    Proto["srx-proto and srx-wit (Zero LLM, K8s, UI, SQLite)"]
    Kernel["srxd, srx-kernel, srx-store (under 50 MB, Zero LLM, K8s, UI)"]
    Sandbox["srx-sandbox, srx-policy, srx-wasm (Cedar, OPA, WASI 0.3)"]
    Pty["srx-pty and srx-oracle (Crash-Isolated OS Peers)"]
    Vcs["srx-vcs, srx-collab, srx-voice"]
    Agent["srx-agent, srx-llm, srx-index, srx-dream, srx-debug"]
    Compute["srx-remote, srx-cluster, srx-telemetry (K8s Crate Wall)"]
    Verify["srx-verify and srx-lint"]
    Surfaces["6 Surfaces: srx, tui, ui, web, mobile, tablet, tv"]

    Surfaces --> Proto
    Kernel --> Proto
    Sandbox --> Proto
    Pty --> Proto
    Vcs --> Proto
    Agent --> Proto
    Compute --> Proto
    Verify --> Proto
    Kernel --> Sandbox
    Kernel --> Vcs
    Surfaces --> Kernel
    Agent --> Kernel
    Verify --> Kernel
    Compute --> Kernel
    Pty --> Kernel
```

---

## 3. Workspace Build Baseline

* **Toolchain:** Rust Edition `2024`, Cargo resolver `3`, latest stable `1.100.x`, rolling MSRV `1.92.0+`.
* **Safety and TLS:** Set `#![deny(unsafe_code)]` outside allowlisted FFI glue crates. Use `rustls` only and forbid `openssl-sys` via `cargo tree`.
* **License allowlist:** Permit only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception` (plus `CC-BY-4.0` for docs and external weights with attribution).
* **Compile-time walls:** CI runs `cargo tree --no-default-features` and `--all-features` on `srx-proto`, `srxd`, `srx-kernel`, `srx-store`, and `srx-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, `spiffe`, `openssl-sys`, LLM, or UI crates may enter those trees.
* **Sensible defaults:** Every binary starts safely with zero `.srx/` files, zero Docker, and zero cloud accounts. Project configs never weaken security.

---

## 4. EGM Cold-Review Audit Ledger

Wave 2 runs seven cold-context EGM Goldfish auditors against all nine specifications and records reconciled `P0`/`P1` findings here.
