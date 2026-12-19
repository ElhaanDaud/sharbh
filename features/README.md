# Sharbh Feature Specifications Index

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Feature Matrix](./matrix.md) | [README](../README.md) | [Design Index](../design/INDEX.md) | [ADR Index](../adr/README.md) | [Iconography](../design/ICONOGRAPHY.md) | [arXiv Research](../research/README.md)

This folder defines every Sharbh product capability. Each specification maps user-facing features to pure-Rust binaries, frozen ADRs, security boundaries, and verification lanes.

---

## Feature Catalog

| Document | Primary Owner | Frozen ADRs | Scope |
| :--- | :--- | :--- | :--- |
| [matrix.md](./matrix.md) | All crates | `ADR-0001`–`0007` | Master cross-ADE matrix, token-saving matrix, auth-rotation matrix, and binary ownership table. |
| [tokens.md](./tokens.md) | `ade-agent-worker`, `ade-pty-shim`, `ade-index-worker` | `ADR-0003`, `ADR-0006` | Six-stage context compression, lossless `CAS`, prefix stabilization, and `ADEMark` budgets. |
| [auth.md](./auth.md) | `ade-sandbox` proxy, `ade-llm-worker` | `ADR-0006` | OS-keyring vault, `sticky-cache` pinning, quarantine state machine, and intent fallback ladders. |
| [terminal.md](./terminal.md) | `ade-pty-shim` | `ADR-0005` | Workspace-group mux, `N-1` skew, `prepareHandover`, `OSC 133`/`7501`/`7577`, and `VtBackend`. |
| [editor.md](./editor.md) | `ade-ui`, `ade-tui`, `ade-editor-core` | `ADR-0001`, `ADR-0004` | Morphing panes, `gpui` desktop, `Ratatui` SSH baseline, `ropey`, and `AccessKit`. |
| [orchestration.md](./orchestration.md) | `ade-daemon` (`ade-kernel`) | `ADR-0006`, `ADR-0007` | Task DAG IR, single-active leases, EGM cold review, advisory sidecar, and 5 SQLite breakers. |
| [security.md](./security.md) | `ade-sandbox`, `ade-wasm-worker` | `ADR-0007` | Three control axes, `Cedar` + `OPA`, local-CA egress proxy, SSRF guards, and `WASI 0.3`. |
| [verification.md](./verification.md) | `ade-sf-worker`, `ade-oracle` | `ADR-0003` | Risk-tiered verification lanes, separate-namespace holdouts, formal proofs, and `ade-ste-lint`. |
| [vcs.md](./vcs.md) | `ade-vcs` | `ADR-0002` | Git 3.0 (`SHA-1`/`SHA-256`), `gix` reads, CoW worktrees, `HolisticCheckpoint`, and Refinery. |
| [collaboration.md](./collaboration.md) | `ade-collab-worker`, `ade-voice-worker`, `ade-vcs` | `ADR-0002`, `ADR-0003` | Zero-SaaS Git docs/issues/boards, `BEP 52` BitTorrent v2 swarming, `iroh` A/V, and voice. |
| [surfaces.md](./surfaces.md) | `ade`, `ade-tui`, `ade-ui`, `ade-web`, `ade-mobile-core` | `ADR-0001`, `ADR-0002`, `ADR-0004` | All five first-party interfaces: CLI, GUI, Web (`wasm32`), Mobile, and Tablet. |
| [compute.md](./compute.md) | `ade-llm-worker`, `ade-cluster-bridge` | `ADR-0006` | Local inference engines, `llguidance`, distillation, and 9 local-default traits for K8s burst. |
| [workloads.md](./workloads.md) | `ade-daemon`, `ade-vcs`, `ade-sandbox`, `ade-oracle` | `ADR-0001`–`0007` | De-facto ADE host for `trinity`, `mycelium`, and `yantra` software factories. |

---

## Feature Architecture Map

```mermaid
flowchart TD
    UI["5 Surfaces (CLI, GUI, Web, Mobile, Tablet)"] --> Kernel["ade-daemon Kernel and Task DAG"]
    Term["Terminal, Mux, and PTY Filter"] --> Kernel
    Kernel --> Token["Six-Stage Token Optimization"]
    Kernel --> Auth["Host Proxy and Auth Rotation"]
    Kernel --> Sec["Security, Cedar Policy, and WASI 0.3"]
    Kernel --> Ver["Verification Lanes and ade-oracle"]
    Kernel --> Vcs["Git 3.0, CoW Worktrees, and Refinery"]
    Kernel --> Collab["Git Docs, Issues, BEP 52 Swarm, A/V, Voice"]
    Auth --> Local["Local LLM Engines and Cluster Burst"]
```

---

## Next Stage

After review of these feature specifications, Sharbh moves to `/egm-draft` to write normative crate trait signatures and RPC schemas.
