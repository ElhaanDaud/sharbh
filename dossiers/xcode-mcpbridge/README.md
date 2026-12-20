# Xcode Intelligence / `xcrun mcpbridge`

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Apple Xcode](https://developer.apple.com/xcode/) | [Apple Developer Docs](https://developer.apple.com/documentation/xcode)
* **Access & License:** **Proprietary**, closed-source, governed by the Apple Developer Program License Agreement and Xcode EULA (Predictive Code Completion from Xcode 16; agentic coding and `xcrun mcpbridge` in Xcode 26.3+)
* **Language / Stack:** Swift / Objective-C proprietary IDE internals, private XPC IPC, and `xcrun mcpbridge` CLI (`stdio` MCP to Xcode XPC)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Xcode Intelligence / `xcrun mcpbridge`**
<!-- srx:research:start -->
* **Verified Snapshot:** source `developer.apple.com/xcode` (`Xcode 26.3+` `xcrun mcpbridge`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `xcrun mcpbridge` exposes Xcode XPC services over `stdio` MCP alongside `xcodebuild`. |
| **TUI** | None | No native terminal UI ships; external TUI agents attach over `stdio`. |
| **Desktop GUI** | Full | Requires the Xcode GUI application open on macOS with Intelligence opt-in enabled. |
| **IDE** | Full | Primary Apple-platform IDE with Predictive Completion and external agent slots (`Settings > Intelligence`). |
| **Web** | None | Strictly macOS-local desktop tooling. |
| **Mobile** | Indirect | Targets iOS, iPadOS, watchOS, and visionOS simulator/device builds. |
| **Tablet** | None | No iPadOS Xcode MCP host ships. |
| **TV** | Indirect | Targets tvOS simulator/device builds only. |

### Hidden Flags, Environment Variables, and Wrappers

* **`xcrun mcpbridge` transport:** Translates standard JSON-RPC `stdio` MCP calls into Xcode's private XPC IPC services with zero third-party daemon required.
* **Live SwiftUI Preview rendering (`RenderPreview`):** Exposes compiled preview snapshots so external agents visually inspect layout regressions and iterate on SwiftUI code.
* **Opt-in external agent slots:** Xcode 26+ provides **Settings > Intelligence** slots for third-party agents (such as Claude Agent and Codex).
* **On-device completion:** Apple Silicon Predictive Code Completion (Xcode 16+) executes Swift and Objective-C completions locally.

---

## Core Concepts and Technical Mechanisms

* **Official XPC-to-MCP adapter:** Grants external agents safe, supported access to Xcode schemes, workspace files, documentation search, builds, tests, and compiler diagnostics without fragile `.xcodeproj` scraping.
* **Visual SwiftUI loop:** Combines `RenderPreview` snapshots with compiler error reporting inside one MCP server.
* **Local-only Apple Silicon execution:** Runs builds, indexing, and predictive completion locally without mandatory third-party cloud hops.

```mermaid
flowchart LR
    Agent["srx-agent (macOS only)"] --> Gate["Cedar Policy + AgentPolicyGate"]
    Gate --> Bridge["xcrun mcpbridge (stdio MCP)"]
    Bridge --> Xpc["Xcode Private XPC Services"]
    Xpc --> Tools["Schemes / Build / Test / Diagnostics / RenderPreview"]
    Tools --> Env["VerificationEnvelope + Diff Review"]
```

---

## Empirical Metrics and Benchmarks

* **Build and preview latency:** Exact `RenderPreview` snapshot timing and incremental build duration depend on project size and Apple Silicon tier (`Unmeasured` inside Sharbh CI).
* **Memory footprint:** Xcode GUI plus Swift toolchain and simulators demand `16 GB+` RAM (`32 GB+` recommended for parallel builds alongside local models).
* **Cross-platform availability:** `0%` availability on Linux and Windows hosts due to Apple EULA and macOS framework coupling.

---

## Security Posture, CVEs, and User Pain Points

* **Strict macOS Apple Silicon lock-in:** Requires macOS Sequoia or newer on Apple Silicon; unavailable on Linux and `x86_64` environments.
* **Proprietary EULA boundary:** Closed Swift/Objective-C internals forbid code reuse, redistribution, or headless reverse-engineering into Linux toolchains.
* **Interactive GUI dependency:** Demands an open Xcode window with manual user opt-in under **Settings > Intelligence**, restricting unattended CI workers.
* **Subprocess build script trust:** Triggering Xcode build phases executes arbitrary repository Run Script phases unless confined carefully.

---

## Architectural Trade-offs and Limitations

* **Apple-ecosystem scope only:** Unsuitable for Rust, web, Android, or Linux server repositories.
* **GUI lifecycle fragility:** Closing Xcode or losing user session focus disrupts `mcpbridge` XPC channels.
* **No unified cross-OS merge gate:** Cannot run standalone on Linux Refinery CI runners.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Only official first-party bridge into Xcode private XPC services, including SwiftUI `RenderPreview` snapshots and Apple-signed simulator builds.
* Executes builds, tests, and local Swift completion on Apple Silicon without mandatory external cloud APIs.

### How Sharbh Outperforms or Uses It

* **Optional macOS-only `Interop` target:** Spawns `xcrun mcpbridge` over `stdio` strictly on macOS hosts where Xcode is installed and opted in (`ADR-0001`, `ADR-0006`, `FF-MOB-002`).
* **Policy-gated `VerificationEnvelope` normalization:** Routes every `mcpbridge` call through `Cedar` policies and `AgentPolicyGate`, normalizing diagnostics and preview snapshots alongside `cargo-nextest` checks (`ADR-0004`, `ADR-0007`).
* **Zero Linux penalty:** Linux Sharbh binaries compile cleanly with zero Apple SDK references and keep non-Apple workflows completely independent (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link proprietary macOS XPC internals inside Sharbh's cross-platform Rust core.
* Never require an open GUI IDE window for non-Apple builds, tests, or verification lanes.
* Never delegate multi-agent orchestration or worktree lifecycles to closed Xcode agent slots.

---

## Primary Sources

* [Apple Xcode Official Site](https://developer.apple.com/xcode/)
* [Apple Developer Documentation: Xcode](https://developer.apple.com/documentation/xcode)
* [Apple Developer Program License Agreement](https://developer.apple.com/support/terms/)

---

## Cross-References

* [Android Studio Gemini Dossier](../android-studio-gemini/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
