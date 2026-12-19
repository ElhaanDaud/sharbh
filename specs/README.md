# Sharbh Normative Crate Specifications Index

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Phase:** `/egm-draft` (Normative Specifications)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [README](../README.md) | [Master Design](../design/architecture.md) | [Feature Specs](../features/README.md) | [ADR Index](../adr/README.md) | [Design Index](../design/INDEX.md) | [Workspace Rules](../AGENTS.md)

This folder holds nine normative pure-Rust crate specifications for Sharbh. Each document defines crate boundaries, Rust traits, wire or storage contracts, security invariants, and verification gates.

---

## 1. Normative Specification Catalog

| Spec | Owned Crates and Binaries | Frozen ADRs | Primary Scope |
| :--- | :--- | :--- | :--- |
| [proto.md](./proto.md) | `srx-proto`, `srx-proto-sys`, `srx-wit` | `ADR-0004`, `ADR-0006`, `ADR-0007` | Framed `postcard` RPC, HMAC challenge-response, `SCM_RIGHTS` rings, typed `u64` offsets, `Oid`, `Sha384Digest`, `VerificationEnvelope`, `WASI 0.3` WIT. |
| [kernel.md](./kernel.md) | `srxd`, `srx-kernel`, `srx-store`, `srx-sys` | `ADR-0002`, `ADR-0003`, `ADR-0006`, `ADR-0007` | `<50 MB` kernel, Task DAG IR, `srx-kernel.db` + `srx-audit.db` DDL, `ConfigLayer`, leases, `HolisticCheckpoint`, 5 breakers, broker, inbox. |
| [sandbox.md](./sandbox.md) | `srx-sandbox`, `srx-sandbox-sys`, `srx-policy`, `srx-wasm` | `ADR-0007` | Three control axes, `Cedar` + `OPA` trait facade, OS confinement, local-CA egress proxy, `Argon2id` helper, `WASI 0.3`, `PtcRuntime` (`psychoscript`). |
| [pty.md](./pty.md) | `srx-pty`, `srx-oracle` | `ADR-0005`, `ADR-0007` | Persistent mux, `VtBackend`, `OSC 133`/`7501`/`7577`/`1337`, child reaping, `srx-oracle.db`, isolated oracle barrier. |
| [compute.md](./compute.md) | `srx-remote`, `srx-cluster`, `srx-telemetry`, `srx-mcp` | `ADR-0006`, `ADR-0007` | Routed `srx compute`, multi-arch pools, lazy K8s burst, 9 local-default traits, local telemetry, `srx-mcp` (`rmcp` + `DbIntrospect`). |
| [agent.md](./agent.md) | `srx-agent`, `srx-llm`, `srx-index`, `srx-onnx`, `srx-dream`, `srx-debug` | `ADR-0003`, `ADR-0006`, `ADR-0007` | Agent loop, `CAS` compression, `opencode-ai` transport, auth rotation, `srx-index.db` FTS5/SCIP, shared `srx-onnx` (`ort = "=2.0.0-rc.12"`), sleep-time, `DAP`/`DevTools`/`Profiler`. |
| [collab.md](./collab.md) | `srx-vcs`, `srx-collab`, `srx-voice`, `srx-relay` | `ADR-0001`, `ADR-0002`, `ADR-0003` | Git 3.0, CoW worktrees, `loro` CRDT, `TransferManifest`, `BEP 52`/`BEP 27`, `iroh` + blind-TLS 443, A/V, voice. |
| [surfaces.md](./surfaces.md) | `srx`, `srx-tui`, `srx-ui`, `srx-kit`, `srx-drive`, `srx-editor`, `srx-web`, `srx-mobile`, `srx-tablet`, `srx-tv`, `srx-design`, `srx-icons` | `ADR-0001`, `ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007` | Six interfaces, `srx-kit` headless models, `srx-drive` UDS harness, `ropey`, `gpui`, `Ratatui`, `MCP Apps`, `AccessKit`, `Lucide`. |
| [verify.md](./verify.md) | `srx-verify`, `srx-lint`, CI gates | `ADR-0003`, `ADR-0004`, `ADR-0007` | `VerifyLane 0/1/2`, `Bucket D`/`N`, `AssuranceRank`, `harper-core` STE-100 lint, `DEFERRED.md`, SBOM, `sigstore`. |

---

## 2. Workspace Dependency DAG and Isolation Walls

```mermaid
flowchart TD
    Proto["srx-proto (no_std+alloc), srx-wit"]
    ProtoSys["srx-proto-sys (Windows/OS FFI leaf)"]
    Policy["srx-policy (Cedar, TrustRank, OPA trait facade)"]
    Core["srx-kernel, srx-store, srx-sys (Zero LLM, K8s, UI)"]
    Daemon["srxd (under 50 MB idle RSS)"]
    Sandbox["srx-sandbox facade, srx-sandbox-sys"]
    Wasm["srx-wasm (WASI 0.3, PTC)"]
    Pty["srx-pty, srx-oracle (Crash-Isolated OS Peers)"]
    Vcs["srx-vcs (Git 3.0 library)"]
    Collab["Lazy Workers: srx-collab, srx-voice, srx-relay"]
    Mcp["srx-mcp (rmcp 3.15.x + DbIntrospect)"]
    Onnx["srx-onnx (single ort =2.0.0-rc.12 pin)"]
    Agent["srx-agent, srx-llm, srx-index, srx-dream, srx-debug"]
    Compute["srx-remote, srx-cluster (K8s Wall), srx-telemetry"]
    Lint["srx-lint (pure leaf, harper-core)"]
    Verify["srx-verify (VerifyLane 0, 1, 2)"]
    Libs["Shared Libs: srx-editor (wasm32), srx-kit (wasm32), srx-icons, srx-design (desktop)"]
    Drive["srx-drive (dev/CI UDS harness, excluded from release)"]
    Apps["6 Surfaces (7 Crates): srx, srx-tui, srx-ui, srx-web, srx-mobile, srx-tablet, srx-tv"]

    ProtoSys --> Proto
    Policy --> Proto
    Core --> Proto
    Core --> Policy
    Daemon --> Core
    Daemon --> Sandbox
    Sandbox --> Proto
    Sandbox --> Policy
    Wasm --> Proto
    Wasm --> Policy
    Daemon -.->|"IPC"| Wasm
    Agent -.->|"IPC"| Wasm
    Pty --> Proto
    Vcs --> Proto
    Collab -.->|"IPC"| Daemon
    Collab --> Onnx
    Mcp --> Proto
    Mcp --> Policy
    Agent --> Proto
    Agent --> Mcp
    Agent --> Onnx
    Agent -.->|"IPC"| Daemon
    Agent -.->|"IPC"| Sandbox
    Agent -.->|"IPC"| Pty
    Agent --> Vcs
    Compute --> Proto
    Compute --> Policy
    Compute -.->|"IPC"| Daemon
    Verify --> Proto
    Verify --> Lint
    Verify -.->|"IPC"| Sandbox
    Verify -.->|"IPC"| Pty
    Libs --> Proto
    Drive --> Proto
    Drive --> Libs
    Apps --> Proto
    Apps --> Libs
    Apps -.->|"IPC"| Daemon
    Apps -.->|"IPC"| Compute
```

Note: `srxd` links only the `srx-sandbox` supervisor facade (`srx-proxy` and `srx-kdf` deps stay behind `required-features` bin flags). `wasmtime`, `argon2`, `rustls`, `Firecracker`, and `OPA` Rego execution never enter `cargo tree -p srxd --no-default-features`. Only opt-in `srx-editor` uses `srx-lint`; `srx-design` stays desktop-only and invokes `srx-debug` over `srx-proto` IPC. Dashed arrows denote IPC; solid arrows denote Cargo edges.

---

## 3. Workspace Build Baseline

* **Toolchain:** Rust Edition `2024`, Cargo resolver `3`, latest stable `1.100.x`, rolling MSRV `1.92.0+`.
* **Safety and TLS:** Pure-Rust core crates set `#![forbid(unsafe_code)]`. Narrow `#![deny(unsafe_code)]` FFI leaves apply to `srx-proto-sys` (Windows gaps), `srx-sandbox-sys`, `srx-sys`, and `srx-onnx`. They also cover `srx-mobile` (`#[unsafe(no_mangle)]` `extern "C"` shims), `srx-ui` OS bridges, and optional `srx-pty` `ghostty-vt`. Use `rustls` only and forbid `openssl-sys` via `cargo tree`.
* **License allowlist:** Permit only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception`. Allow `CC-BY-4.0` for docs and external weights with attribution. Allow `Unicode-3.0` strictly for transitive data-table crates with `NOTICE` attribution. `MPL-2.0` (`UniFFI`, `cbindgen`) is forbidden.
* **Compile-time walls:** CI runs `cargo tree --no-default-features` and `--all-features` on `srx-proto`, `srxd`, `srx-kernel`, `srx-store`, and `srx-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, `spiffe`, `openssl-sys`, LLM, or UI crates may enter those trees.
* **Sensible defaults:** Every binary starts safely with zero `.srx/` files, zero Docker, and zero cloud accounts. Project configs at committed `HEAD` never weaken user security.

---

## 4. EGM Cold-Review Audit Ledger

Wave 2 ran seven cold-context EGM Goldfish auditors against all nine specifications. All deduplicated `P0` and `P1` findings were reconciled before publication:

| Auditor | Focus | Key Reconciled Findings | Status |
| :--- | :--- | :--- | :--- |
| `egm-comprehension` | Cold-reader clarity | Expanded `ADE`; added Shared Glossary and Acronyms table; separated `SandboxTier 1/2/3` from `VerifyLane 0/1/2`. | Reconciled |
| `egm-style` | ASD-STE100 Issue 9 | Removed decorative adverbs (`cleanly`, `graceful`, `physically`); standardized `AirgapLocal`/`LanVpnMesh`/`InternetRelay`; fixed `agent.md` fence tag. | Reconciled |
| `egm-design` | Architecture and security | Fixed `PR_SET_PDEATHSIG(SIGKILL)` handover kill bug; capped handshake frames at `4 KiB`; replaced raw `ReconnectSecret` with HMAC-SHA256 challenge-response; fixed `Cedar` schema holes; disabled `BEP 14` in `AirgapLocal`; fixed `MCP Apps` CSP; replaced `ade.*`/`Ade::Peer` with `srx.*`/`Srx::Peer`. | Reconciled |
| `egm-zoom-out` | Minimalism and reuse | Deduplicated `VerificationEnvelope`, `PolicyEngine`, `LocalIpcTransport`, `ConfigLayer`, and `SessionManifest` vs `TransferManifest`; split mutable tables out of `srx-audit.db`. | Reconciled |
| `egm-implementation-readiness` | Actionable contracts | Defined `RpcEnvelope`, `ClientHello`, `ServerHello`, `Reject`, `Ready`; fixed `IpcFd` on `LocalIpcTransport`; fixed `N-1` `postcard` `ext_bytes`; assigned single DDL owners and `*_ns: i64` UTC timestamps; derived `thiserror::Error` on all errors. | Reconciled |
| `egm-codebase-details` | Exact types and licenses | Removed `MPL-2.0` `UniFFI` in favor of pure `extern "C"` shims; removed `#[derive(Eq)]` from `f32` `StylusPoint`/`StylusStroke`; fixed `u64` offsets, `[u8; 32]` `Oid`, `[u8; 16]` IDs, `subtle::ConstantTimeEq`, `Sha384Digest`, and `PtcRuntime` ownership in `adr/sandbox.md`. | Reconciled |
| `egm-structural` | DAG, headers, and tables | Fixed `specs/README.md` DAG (removed `Pty --> Kernel`, added missing edges and crates); synced `Frozen ADRs` column; normalized H1 titles and subheadings; removed stale `not yet authored` text in `kernel.md`; fixed `adr/README.md`. | Reconciled |

---

## 5. Shared Glossary and Acronyms

| Term | Definition |
| :--- | :--- |
| `ADE` | Agentic Development Environment; Sharbh integrates terminal, editor, VCS, agent loop, verification, and collaboration. |
| `EGM` | Elephant-Goldfish Model; stateful builder paired with cold-context reviewers. |
| `KAIROS` | Sleep-time background memory and index consolidation worker (`srx-dream`). |
| `Refinery` | Automated local merge queue that re-verifies candidate branches before integration. |
| `Bucket D` / `Bucket N` | Epistemic split between deterministic proofs (`Bucket D`) and probabilistic LLM outputs (`Bucket N`). |
| `two-halves` | Detector liveness check requiring one clean control pass and one planted positive detection. |
| `HolisticCheckpoint` | Two-phase commit linking VCS snapshot, DB branch, flat-log offset, and memory snapshot. |
| `hello tax` | Idle background prompt tokens sent on every LLM request before user input (`ADEMark` metric). |
| `PTC` | Programmatic Tool Calling; short-lived batched multi-tool scripts run via `srx-wasm` (`psychoscript`). |
| `CaMeL` | Capability-mediated LLM isolation separating privileged planner and quarantined reader contexts. |
| `SoD` | Separation of Duties; quorum rule requiring independent actors across author and approver roles. |
| `SBPL` | Seatbelt Profile Language used by macOS sandbox confinement (`srx-sandbox`). |
| `BEL` / `ST` | Terminal escape terminators (`0x07` and `ESC \`) for `OSC` sequences. |
| `ESBT` | Event-Sourced Binary Trace format for deterministic replay debugging. |
| `Zeta2` | Next-generation prompt-cache-aware edit prediction model format supported by `srx-llm`. |
| `VVAH` | Vulnerability Verification Agentic Harness executed read-only inside `srx-verify` `VerifyLane 2`. |
| `omo` | Oh-My-OpenAgent lineage (`SUL-1.0`, excluded source; clean-room concepts only). |
| `Rattle` | AI-targeted systems language supported as an optional `Interop` compiler target. |
| `Pantograph` | `leanprover/Pantograph` (`Apache-2.0`) Lean 4 machine-to-machine proof-search REPL used out-of-process in `VerifyLane 2`. |
| `OpenClaw` | External agent orchestrator (`MIT`, optional `Interop` target). |
| `SandboxTier 1/2/3` | OS confinement axis (`Tier1MicroVm`, `Tier2OsSandbox`, `Tier3WorktreeOnly`). |
| `VerifyLane 0/1/2` | Risk-tiered verification latency lanes (`Lane0` `<200 ms`, `Lane1` seconds, `Lane2` async). |

---

## 6. Unified Configuration File Map

Security, sandbox, egress, and budget keys follow the canonical `ConfigLayer` lattice defined in [kernel.md](./kernel.md): `BuiltIn (0) < UserGlobal (1) < TrustedRepoHead (2) < Cli (3)`. Repository configs load strictly from committed Git `HEAD` and obey tighten-only monotonicity against `UserGlobal`.

| File Path | Owner Spec | Scope | Untrusted Repo Rule |
| :--- | :--- | :--- | :--- |
| `~/.config/srx/config.toml` | [kernel.md](./kernel.md) | User-global defaults (`telemetry.otlp.enabled`, IPC, budgets) | Operator-owned (`0600`) |
| `.srx/config.toml` (at `HEAD`) | [kernel.md](./kernel.md) | Shared repo preferences and tighten-only limits | Tighten-only for security |
| `.srx/policy.toml` (at `HEAD`) | [sandbox.md](./sandbox.md) | Repo `Cedar` overlay rules (`forbid` / `@advice` only) | Cannot loosen `UserGlobal` |
| `.srx/compute.toml` (at `HEAD`) | [compute.md](./compute.md) | Repo compute routing hints and platform constraints | Tighten-only; no host bypass |
| `.srx/pty.toml` (at `HEAD`) | [pty.md](./pty.md) | Repo terminal integration and `OSC` rules | Tighten-only |
| `.srx/oracle.toml` | [pty.md](./pty.md) | Holdout suite paths and probe caps | Operator-owned; repo blocked |
| `.srx/ste-glossary.toml` (at `HEAD`) | [verify.md](./verify.md) | Project ASD-STE100 Technical Names and Verbs | Additive terms only |
| `$XDG_STATE_HOME/srx/ui-state.v1.json` | [surfaces.md](./surfaces.md) | Machine-local desktop geometry (`0600`, max `1 MiB`) | Never in `.srx/` |
| `$XDG_STATE_HOME/srx/captures/*.srxcap` | [surfaces.md](./surfaces.md) | Opt-in metadata-only UI capture (`0600`, `50 MiB` cap) | Never in `.srx/` |
