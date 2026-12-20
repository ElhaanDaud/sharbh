# Bevy BRP / bevy_brp_mcp

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [bevyengine/bevy](https://github.com/bevyengine/bevy)
* **Access & License:** Bevy (`bevy_remote`) and `natepiano/bevy_brp` (`bevy_brp_mcp`) **MIT OR Apache-2.0** *(secondary community crates `bevy_brp_extras`, `bevy_fairy`, `mcp-bevy-buddy`, `bevy-manual-mcp` exact SPDX licenses unverified)*
* **Language / Stack:** **Rust** (`bevy_remote` JSON-RPC 2.0 over HTTP via `RemoteHttpPlugin`, default TCP `:15702`; optional render subapp on `:15703`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bevy BRP / `bevy_brp_mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bevyengine/bevy` | SPDX `Apache-2.0` | release `v0.20.1` | stars `50,631` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bevy Remote Protocol (BRP) exposes a live Entity-Component-System (ECS) runtime over JSON-RPC 2.0 HTTP, and `bevy_brp_mcp` translates those endpoints into MCP tools for coding agents.

* **Live ECS Introspection & Mutation:** Agents query, spawn, destroy, and mutate entities, components, and resources inside a running Bevy application without restarting or recompiling for every parameter tweak.
* **Lifecycle & Log Visibility:** `bevy_brp_mcp` adds app launching, discovery across running instances, build tracking, and runtime log reading.
* **Visual & Input Verification:** Optional `bevy_brp_extras` hooks add screenshot capture and synthetic keyboard input injection so agents can verify rendering and interaction loops.
* **Native Rust Ecosystem:** Both `bevy_remote` and `bevy_brp_mcp` are written in pure Rust under dual `MIT OR Apache-2.0` licensing, running identically on macOS and Linux with zero Node, Python, or .NET runtimes.

---

## Architectural Trade-offs & Limitations

* **Feature-Gated Target Requirement:** The target Bevy game or graphics binary must compile with `RemotePlugin` and `RemoteHttpPlugin` enabled (typically gated behind a dev/debug Cargo feature to avoid shipping an unauthenticated HTTP control port in release builds).
* **Loopback Security Exposure:** Exposing mutating JSON-RPC over localhost TCP (`:15702` / `:15703`) requires scoping access so untrusted agents or local processes cannot arbitrarily mutate running app state.
* **No Mature Standalone Scene Editor:** Unlike Unity or Godot, Bevy lacks an official standalone visual scene editor, leaving BRP responsible for runtime inspection rather than full GUI authoring.
* **Unverified Helper Crate Licenses:** Before any optional use of `bevy_brp_extras` or secondary community MCP helpers, their exact SPDX licenses require independent verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual-licensed `MIT OR Apache-2.0` native Rust protocol with zero external language runtimes on macOS and Linux.
* Direct HTTP JSON-RPC 2.0 bridge into live ECS state, letting agents inspect entities/components, tweak values live, read logs, and trigger screenshots/inputs.
* Fits local-first offline game, simulation, and GPU-UI development cycles without cloud accounts or proprietary editors.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` target:** Sharbh keeps `bevy_brp_mcp` and the target Bevy game strictly out-of-process as an external HTTP/JSON-RPC/MCP target — never embedding Bevy or `bevy_remote` into `srxd`.
* **Policy-gated mutation boundary:** Every BRP/MCP call traverses Sharbh's explicit MCP boundary under `Cedar` policies and `AgentPolicyGate`, letting developers allow read-only ECS inspection while gating component mutations, app launches, or synthetic input injection.
* **Release-safety hygiene:** Sharbh's `VerificationEnvelope` can remind or assert that BRP/HTTP plugins remain restricted to dev/debug profiles and bound strictly to loopback rather than `0.0.0.0`.
* **Structured verification artifacts:** Screenshots and ECS assertion outputs captured over BRP flow directly into Sharbh's unified visual review and test-evidence panes alongside `cargo-nextest` results.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unauthenticated localhost mutation ports exposed outside explicit authorization policies.
* Compiling game-engine runtime dependencies directly into Sharbh's `<50 MB` idle `srxd` or core crates.
* Assuming secondary community helper crates share `MIT OR Apache-2.0` terms without verifying each SPDX license file.
* Sharbh keeps solo non-Bevy workflows completely unaffected when no Bevy project or BRP server is present.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
