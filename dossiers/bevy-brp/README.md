# Bevy BRP / `bevy_brp_mcp`

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [bevyengine/bevy](https://github.com/bevyengine/bevy)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (`bevyengine/bevy` `bevy_remote` and `natepiano/bevy_brp` `bevy_brp_mcp`; verify secondary community helper crates individually before use)
* **Language / Stack:** Pure Rust (`bevy_remote` `JSON-RPC 2.0` over HTTP/WebSocket via `RemoteHttpPlugin`, default TCP `:15702`, optional render subapp `:15703`), `MCP` bridge (`bevy_brp_mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bevy BRP / `bevy_brp_mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bevyengine/bevy` | SPDX `Apache-2.0` | release `v0.20.1` | stars `50,631` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bevy Remote Protocol (`BRP`, `bevy_remote` inside `bevy` `v0.20.1`) exposes a running Bevy Entity-Component-System (`ECS`) world over `JSON-RPC 2.0` HTTP/WebSockets. Companion `bevy_brp_mcp` bridges those live inspection, mutation, and lifecycle endpoints straight to `MCP`-compatible coding agents.

* **Live `ECS` queries:** Inspects running entities, attached components, and global engine resources without recompiling or restarting the game binary.
* **Hot-state mutation:** Spawns, despawns, inserts, removes, or updates component properties and physics/layout resources live while the app runs.
* **Reflection schema discovery (`discover_format`):** Queries Bevy reflection metadata so agents emit valid typed JSON payloads for custom user components.
* **App discovery and launching:** `bevy_brp_mcp` scans workspaces for Bevy binaries/examples, compiles via `cargo`, launches instances, and shuts them down cleanly.
* **Centralized log visibility:** Streams runtime logs from managed Bevy processes back to the coding agent for faster crash triage.
* **Screenshot visual verification:** Optional `bevy_brp_extras` hooks capture window screenshots so multimodal agents verify rendered frames directly.
* **Synthetic input simulation:** Injects keyboard and mouse inputs into running apps to automate movement, UI, and gameplay regression loops.
* **Transport-agnostic `JSON-RPC 2.0`:** Uses async request/ID matching cleanly over HTTP (default TCP `:15702`; render subapp `:15703`) or WebSockets.
* **Pure-Rust dual-permissive stack:** Runs natively on macOS and Linux with zero Node.js, Python, or `.NET` runtimes.
* **Dev-feature gating:** Compiled behind debug/dev Cargo features (`RemotePlugin` + `RemoteHttpPlugin`) so unauthenticated control ports never ship in release builds.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Driven via `cargo` builds and `bevy_brp_mcp` `stdio` server subprocesses. |
| TUI | None | Headless JSON-RPC / MCP protocol bridge. |
| Desktop GUI | Partial | Connects to live Bevy desktop windows; Bevy itself lacks a full standalone GUI scene editor. |
| IDE | Partial | Integrates with `Claude Code`, `Cursor`, `Zed`, and `Sharbh` over `MCP`. |
| Web | Partial | Bevy targets `WASM`/WebGL, though local HTTP `BRP` server plugins primarily target native desktop runs. |
| Mobile | None | No native mobile BRP host tooling documented here. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Default loopback ports:** `RemoteHttpPlugin` binds TCP `:15702` by default, with optional render-subapp inspection on `:15703`.
* **Required Bevy plugins:** Target games must add `RemotePlugin::default()` and `RemoteHttpPlugin::default()` (gated behind `#[cfg(debug_assertions)]` or a dedicated `brp` feature flag).
* **Helper ecosystem:** `bevy_brp_extras` adds screenshots and input injection; other community crates (`bevy_fairy`, `mcp-bevy-buddy`, `bevy-manual-mcp`) require individual SPDX checks before adoption.
* **Release-safety check:** Confirm release profiles strip `RemoteHttpPlugin` or bind strictly to `127.0.0.1` instead of `0.0.0.0`.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent / Sharbh srx-mcp"] --> Gate["AgentPolicyGate (Cedar Read vs Mutate)"]
  Gate --> MCP["bevy_brp_mcp (Rust stdio MCP Server)"]
  MCP --> HTTP["JSON-RPC 2.0 HTTP (127.0.0.1:15702 / :15703)"]
  HTTP --> App["Running Bevy App (bevy_remote + Reflection)"]
  App --> ECS["Live ECS Entities / Components / Resources"]
  App --> Shot["Optional Screenshot / Synthetic Input (bevy_brp_extras)"]
```

* Gating `BRP` mutations behind `Cedar` lets agents read `ECS` state and logs freely while requiring explicit approval before launching apps or injecting inputs.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `50,631` GitHub stars, release `v0.20.1`, pushed `2026-12-20`, SPDX `Apache-2.0` (`bevyengine/bevy`).
* **Local runtime cost:** Pure-Rust `JSON-RPC 2.0` bridge adds negligible overhead relative to the running Bevy `wgpu` application itself.
* **Benchmark note:** Sharbh contains no measured screenshot-loop latency or token-cost benchmark run against `bevy_brp_mcp`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Unauthenticated localhost mutation port:** Binding mutating `JSON-RPC` on `:15702`/`:15703` exposes live app state to any local process or untrusted agent unless tightly scoped.
* **Dev-feature integration tax:** Target binaries must opt into `RemotePlugin` + `RemoteHttpPlugin`; forgetting feature guards risks leaking debug endpoints into release builds.
* **No standalone visual scene editor:** Unlike Unity or Godot, Bevy focuses on code-first ECS plus runtime inspection rather than full GUI scene authoring.
* **Helper crate SPDX gap:** Secondary community crates (`bevy_brp_extras`, `bevy_fairy`, `mcp-bevy-buddy`) must be audited individually rather than assuming `MIT OR Apache-2.0`.
* **Out-of-domain for `srxd`:** Game-engine dependencies belong strictly outside Sharbh's core ADE daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual `MIT OR Apache-2.0` native Rust stack with zero Node.js, Python, or `.NET` requirements on macOS and Linux.
* Direct `JSON-RPC 2.0` bridge into live `ECS` state, reflection schemas, logs, screenshots, and synthetic inputs.
* Fits offline local-first game, simulation, and `wgpu` UI development without proprietary cloud accounts.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` target:** Runs `bevy_brp_mcp` and target Bevy games strictly out-of-process—never embedding Bevy or `bevy_remote` inside `srxd`.
* **Policy-gated mutation boundary:** Separates read-only `ECS` inspection from mutating component edits, app launches, and synthetic input injection via `Cedar` and `AgentPolicyGate`.
* **Release-safety verification:** `VerificationEnvelope` checks can assert `RemoteHttpPlugin` stays gated behind dev/debug features and bound strictly to loopback.
* **Unified visual evidence:** Captures screenshots and `ECS` assertions straight into Sharbh review panes alongside `cargo-nextest` results.

### Structural Weaknesses Sharbh Refuses to Inherit
* No unauthenticated localhost mutation ports left open outside explicit authorization policy.
* No game-engine crates linked into Sharbh's `<50 MB` idle `srxd`.
* No blind trust in secondary community helper licenses without individual SPDX verification.

---

## Primary Sources

* [bevyengine/bevy GitHub repository](https://github.com/bevyengine/bevy)
* [bevy_remote crate documentation on docs.rs](https://docs.rs/bevy_remote/latest/bevy_remote/)
* [bevy_brp_mcp crate on crates.io](https://crates.io/crates/bevy_brp_mcp)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
