# Expo MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [expo/expo-mcp](https://github.com/expo/expo-mcp)
* **Access & License:** Official `expo/expo-mcp` **MIT** *(hosted Expo MCP service available on Free Expo accounts with monthly quota limits — exact figures unverified — and paid EAS plans; community `JubaKitiashvili/everything-react-native-expo` `MIT`, `Divagnz/mcp-react-native-expo` license unverified)*
* **Language / Stack:** TypeScript/JavaScript built for **Bun** runtime, `@modelcontextprotocol/sdk`, `ws`, `zod`, `@expo/mcp-tunnel` WebSocket transport
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Expo MCP** (`expo/expo-mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `expo/expo-mcp` | SPDX `MIT` | stars `9` | pushed `2026-07-29` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Expo's official MCP tooling connects coding agents to React Native/Expo documentation, local simulators, DevTools, and EAS cloud build telemetry.

* **Documentation & Dependency Management:** Exposes version-accurate Expo docs lookup and dependency compatibility checks to prevent stale React Native API hallucinations.
* **Simulator & DevTools Inspection:** Drives simulator/emulator interactions and surfaces React Native DevTools state over MCP (`stdio` or `@expo/mcp-tunnel` WebSocket bridge).
* **EAS Cloud Visibility:** Queries EAS build status and logs for diagnosing remote iOS/Android build failures without leaving the agent loop.

---

## Architectural Trade-offs & Limitations

* **Bun Runtime Dependency:** `expo/expo-mcp` targets the Bun runtime rather than shipping a standalone native binary, adding an external JS runtime outside a pure-Rust ADE.
* **Platform Asymmetry:** iOS Simulator execution and inspection strictly require macOS with Xcode installed; Linux hosts are limited to Android emulator and device workflows.
* **Cloud Account & Quota Limits:** Hosted Expo MCP docs and EAS build-log integrations rely on Expo cloud services subject to Free-tier monthly quotas or paid EAS plans (exact December 2026 quota numbers unverified).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT`-licensed official MCP surface tailored specifically to Expo and React Native ecosystems.
* Reduces framework drift by pairing live docs/dependency queries with simulator control, React Native DevTools inspection, and EAS build logs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects to `expo/expo-mcp` over standard MCP (`stdio` or tunneled WebSocket) strictly when a project uses Expo — never bundling Bun or `@expo/mcp-tunnel` inside `srxd`.
* **Local-first Android parity & policy gating:** On Linux and macOS, Sharbh can drive local Android ADB/emulator/Gradle loops directly inside `srx-verify` without EAS cloud quotas, while scoping Expo MCP tool calls and EAS credentials behind `Cedar` policies and the host credential-injecting egress proxy.
* **Graceful offline operation:** Local coding, linting, and testing continue offline when Expo cloud quotas are exhausted or unreachable.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a Bun runtime inside Sharbh's core `MIT` binary.
* Tying local mobile verification loops to hosted SaaS quota limits or remote WebSocket tunnels by default.
* Assuming macOS-only iOS Simulator tooling exists on Linux developer hosts or CI runners.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
