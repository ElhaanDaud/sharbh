# Xcode Intelligence / xcrun mcpbridge

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Apple Xcode](https://developer.apple.com/xcode/)
* **Access & License:** **Proprietary**, closed-source, governed by the Apple Developer Program License Agreement and Xcode EULA (Predictive Code Completion from Xcode 16; agentic coding and `xcrun mcpbridge` in Xcode 26+)
* **Language / Stack:** Swift/Objective-C proprietary IDE internals, XPC IPC, `xcrun mcpbridge` CLI (`stdio` MCP to Xcode XPC)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Xcode Intelligence / `xcrun mcpbridge`**

---

## Core Concepts & Technical Mechanisms

Apple bundles on-device completion and an official `stdio` MCP bridge inside modern Xcode releases to expose Apple-platform build and UI preview primitives to external agents.

* **`xcrun mcpbridge` CLI:** Translates standard `stdio` MCP requests into Xcode's private XPC IPC channels, exposing workspace files, build schemes, build/test invocation, compiler diagnostics, and SwiftUI Preview rendering/snapshots.
* **On-Device Predictive Completion:** Runs multi-line Swift/Obj-C predictive completion locally on Apple Silicon (Xcode 16+).
* **Optional External Agent Slots:** Xcode 26+ also offers opt-in slots for external agents (such as Claude Agent and Codex) under `Settings > Intelligence`.

---

## Architectural Trade-offs & Limitations

* **Strict macOS Apple Silicon Lock-In:** Requires macOS Sequoia or newer on Apple Silicon (16 GB+ RAM recommended). Unavailable on Linux and x86_64 environments.
* **Proprietary EULA & Closed Internals:** Closed-source Swift/Obj-C implementation governed by Apple's developer terms; zero code reuse or cross-platform distribution permitted.
* **Interactive IDE Requirement:** Requires the Xcode GUI application to be open with explicit user opt-in enabled under `Settings > Intelligence`, limiting headless worker automation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides the only official, first-party bridge into Xcode's private XPC services — especially SwiftUI Preview rendering snapshots, scheme indexing, and Apple-signed simulator builds.
* Works locally on Apple Silicon without mandatory third-party cloud routing for build, test, and diagnostic queries.

### How Sharbh Outperforms or Uses It
* **Optional macOS-only `Interop` target:** Because Apple restricts Xcode and SwiftUI Previews to proprietary macOS tooling, Sharbh spawns `xcrun mcpbridge` over `stdio` strictly on macOS hosts where Xcode is installed and opted in.
* **Unified `Cedar` & `VerificationEnvelope` control:** Invocations run behind explicit `Cedar` policies and `AgentPolicyGate`, normalizing Xcode build/test diagnostics and SwiftUI Preview snapshots directly into Sharbh's standard `VerificationEnvelope` and diff-review panes.
* **Zero cross-platform penalty:** Linux builds of Sharbh compile cleanly without Apple SDK references and keep non-Apple workflows completely independent of Xcode.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary macOS-only XPC IPC or closed IDE dependencies inside Sharbh's core cross-platform Rust architecture.
* Requiring an interactive GUI IDE window to stay open for non-Apple build, test, and verification lanes.
* Delegating Sharbh's orchestration, sandboxing, or multi-agent worktree lifecycle to Xcode's closed agent slots.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
