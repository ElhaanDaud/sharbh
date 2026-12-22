# Bevy BRP / `bevy_brp_mcp`

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [bevyengine/bevy](https://github.com/bevyengine/bevy)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (`bevyengine/bevy` `bevy_remote` and `natepiano/bevy_brp` `bevy_brp_mcp`; verify secondary community helper crates individually before use)
* **Language / Stack:** Pure Rust (`bevy_remote` `JSON-RPC 2.0` over HTTP/WebSocket via `RemoteHttpPlugin`, default TCP `:15702`, optional render subapp `:15703`), `MCP` bridge (`bevy_brp_mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bevy BRP / `bevy_brp_mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bevyengine/bevy` | SPDX `Apache-2.0` | release `v0.20.1` | stars `50,664` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v0.20.1`, pushed `2026-12-20`):** Upstream `bevyengine/bevy` holds `50,631` GitHub stars under dual `MIT OR Apache-2.0` licensing (SPDX reports `Apache-2.0`).
* **Live `ECS` reflection API (`bevy_remote`):** Exposes running entities, components, and resources over `JSON-RPC 2.0` HTTP/WebSockets (`:15702`, render subapp `:15703`).
* **Companion `MCP` bridge (`bevy_brp_mcp`):** Scans workspaces for Bevy binaries/examples, runs `cargo` builds, launches instances, streams logs, and maps `discover_format` schemas to agents.
* **Visual & input helpers (`bevy_brp_extras`):** Adds screenshot capture and synthetic keyboard/mouse input injection for automated UI and gameplay regression loops.
* **Dev-feature boundary:** Ships behind `RemotePlugin` and `RemoteHttpPlugin` Cargo feature guards so mutating ports stay excluded from release builds.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `RemoteHttpPlugin` (`:15702` / `:15703`) | Engine plugin | Binds `JSON-RPC 2.0` HTTP endpoint on loopback by default. | Verify loopback binding and dev/debug feature guards in CI. |
| `RemotePlugin::default()` | Engine plugin | Registers `ECS` query, spawn, despawn, and reflection endpoints. | Gated behind `AgentPolicyGate` separating read vs. mutate calls. |
| `discover_format` | Reflection | Emits typed JSON schemas for user-defined Bevy components. | Consumed externally by `bevy_brp_mcp` over `stdio`. |
| `bevy_brp_extras` | Helper crate | Adds screenshot capture and synthetic input simulation. | Audit helper crate SPDX individually before optional use. |
| `#[cfg(debug_assertions)]` / `brp` | Cargo guard | Strips remote mutation server from release profiles. | Asserted via `VerificationEnvelope` release-safety checks. |

---

## Developer Workflow Analysis

1. **Enable dev plugin:** The game developer adds `RemotePlugin` and `RemoteHttpPlugin` behind a dev/debug Cargo feature binding `127.0.0.1:15702`.
2. **Start `MCP` bridge:** Run `bevy_brp_mcp` out-of-process over `stdio` so agents compile, launch, and query live `ECS` entities using `discover_format`.
3. **Verify visual frame:** Optional `bevy_brp_extras` captures screenshots and injects test inputs alongside streamed process logs.
4. **Gate safely in Sharbh:** Sharbh keeps Bevy outside `<50 MB` `srxd`, enforces `Cedar` read-vs-mutate approvals, and captures screenshots beside `cargo-nextest` results.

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

## SWOT Analysis

* **Strengths:** Massive `MIT OR Apache-2.0` Rust ecosystem (`50,631` stars at `v0.20.1`), zero Node/Python/`.NET` runtime overhead, live `ECS` reflection, and clean `JSON-RPC 2.0` transport.
* **Weaknesses:** Unauthenticated localhost mutation port (`:15702`/`:15703`), dev-feature gating footgun, no standalone GUI scene editor, and un-audited community helper crate licenses.
* **Opportunities:** Gives Rust game and `wgpu` teams live visual inspection and `ECS` assertions inside Sharbh review panes over standard `MCP`.
* **Threats:** Shipping `RemoteHttpPlugin` enabled in release builds or bound to `0.0.0.0` exposes live app state to local or remote tampering.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Any local process can connect to unauthenticated `:15702`/`:15703` ports. | Bind strictly to `127.0.0.1` and mediate `MCP` via `AgentPolicyGate`. |
| Tampering | Mutating `JSON-RPC` calls alter components, entities, or engine resources. | Separate read vs. mutate permissions with `Cedar` policies. |
| Repudiation | Direct HTTP calls to running games bypass ADE change logs. | Record `bevy_brp_mcp` tool invocations and screenshots in `srx-audit.db`. |
| Information Disclosure | Live `ECS` dumps and screenshots expose debug state or user inputs. | Keep `BRP` local-only and exclude from production release binaries. |
| Denial of Service | Malformed spawns or input floods crash or hang the running `wgpu` app. | Require approval before launching apps or injecting synthetic inputs. |
| Elevation of Privilege | `bevy_brp_mcp` compiles and launches arbitrary workspace Cargo binaries. | Run app builds and `BRP` sessions inside scoped `srx-sandbox` profiles. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Bevy BRP (`v0.20.1`) | Heavy GUI Game Engines (`Unity`/`Unreal`) | Sharbh (`srx-mcp` + `BRP` `Interop`) |
| --- | --- | --- | --- |
| License | `MIT OR Apache-2.0` (core) | Proprietary / revenue-share terms | Core `MIT` (out-of-process `Interop`) |
| Runtime stack | Pure-Rust `bevy_remote` + `wgpu` | Multi-GB C++/C# editor suites | Zero Bevy crates linked inside `srxd` |
| Local footprint | Lean game binary + `stdio` bridge | Heavy editor RAM footprint | `<50 MB` idle `srxd` daemon |
| Agent introspection | Live `ECS` + `discover_format` JSON | Plugin-dependent / GUI-bound | Policy-gated read vs. mutate `MCP` |
| Air-gap / offline mode | Fully offline macOS and Linux | Often account/license checked | Fully offline local build + test loop |
| Operating cost / TCO | Free OSS; manual helper SPDX audit | Seat/royalty pricing | Zero engine tax in core ADE installs |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust game engineer:** Needs live `ECS` inspection, reflection schemas, and screenshot verification without recompiling for every tweak.
* **QA / automation developer:** Needs synthetic input injection and process logs paired with `cargo-nextest` results.
* **Security reviewer:** Needs assurance that `RemoteHttpPlugin` stays stripped from release builds and bound strictly to loopback.
* **Switching friction and migration:** Attaching `bevy_brp_mcp` over `stdio` preserves existing Bevy `Cargo.toml` workflows with zero ADE lock-in.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Debug port in release | `RemoteHttpPlugin` omitted from dev feature guard | Exposed unauthenticated mutation endpoint | Critical | Assert feature gating and loopback binding via `VerificationEnvelope`. |
| Helper license drift | Unchecked community crate (`bevy_brp_extras`) | Non-permissive license risk | Medium | Audit each secondary crate SPDX individually before opt-in use. |
| Unintended app mutation | Agent calls mutating `BRP` method without approval | Corrupt live scene or crash loop | High | Gate mutating `MCP` calls and input injection with `Cedar` policies. |
| Core daemon bloat | Linking Bevy/`wgpu` engine crates into `srxd` | Huge binary and idle RSS | High | Keep `bevy_brp_mcp` strictly external out-of-process `Interop`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust game developers, simulation engineers, and `wgpu` application builders using Bevy `ECS` who need live runtime inspection and screenshot feedback loops inside AI coding agents. |
| **Positioning & Messaging** | Pure-Rust, zero-runtime-bloat `JSON-RPC 2.0` remote `ECS` inspection and `MCP` bridge (`bevy_remote` + `bevy_brp_mcp`) bringing live reflection and mutation to code-first Bevy apps. |
| **Distribution & Acquisition Channels** | Upstream `bevyengine/bevy` (`50,664` stars, `v0.20.1`), `crates.io` (`bevy_remote`, `bevy_brp_mcp`, `bevy_brp_extras`), `docs.rs`, and `MCP` client integrations (`Claude Code`, `Cursor`, `Zed`). |
| **Pricing, Packaging & Monetization** | Completely free open-source `MIT OR Apache-2.0` crates for core `bevy_remote` and `bevy_brp_mcp` (community helpers require per-crate SPDX verification). |
| **Sales Motion & Adoption Loop** | Bevy projects opt into dev-gated `RemotePlugin` and `RemoteHttpPlugin` (`127.0.0.1:15702`), attach `bevy_brp_mcp` over `stdio`, and iterate on `ECS` state with `discover_format` and screenshots. |
| **Ecosystem, Partnerships & Moats** | Massive Rust `ECS` community momentum, zero Node.js/Python/`.NET` dependencies, and native `bevy_reflect` schema discovery unmatched by external game editors. |
| **Retention, Expansion & Risks** | Unauthenticated localhost mutation ports (`:15702`/`:15703`), missing release feature guards exposing debug servers, and un-audited SPDX licenses on secondary helper crates (`bevy_fairy`, `mcp-bevy-buddy`). |

### Sharbh Counter-GTM Playbook

* Position `bevy_remote` and `bevy_brp_mcp` as clean out-of-process `Interop` targets driven by `srx-mcp`. Never embed Bevy or `wgpu` crates inside `<50 MB` `srxd` (`ADR-0001`, `ADR-0006`).
* Give Bevy teams zero-lock-in `Cargo.toml` builds. Add `AgentPolicyGate` + `Cedar` read-vs-mutate gates, `srx-sandbox`, `srx-audit.db` logs, and `VerificationEnvelope` release-guard checks (`ADR-0007`).
* Emphasize strict domain boundaries. Sharbh orchestrates builds, `cargo-nextest`, and policy-gated `ECS` visual checks without bloating core ADE releases with game-engine crates.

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
* [UI ADR](../../adr/0001-ui.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
