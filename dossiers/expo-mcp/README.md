# Expo MCP (`expo/expo-mcp`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [expo/expo-mcp](https://github.com/expo/expo-mcp) | [Expo Docs](https://docs.expo.dev)
* **Access & License:** Official `expo/expo-mcp` **`MIT`** (hosted Expo MCP service available on Free Expo accounts with quota limits and paid EAS plans; community `JubaKitiashvili/everything-react-native-expo` `MIT`)
* **Language / Stack:** **TypeScript / JavaScript** built for **Bun** runtime, `@modelcontextprotocol/sdk`, `ws`, `zod`, and `@expo/mcp-tunnel` WebSocket transport
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Expo MCP** (`expo/expo-mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `expo/expo-mcp` | SPDX `MIT` | stars `9` | pushed `2026-07-29` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as an MCP server launched alongside Expo dev servers (`expo start`) over Bun/Node. |
| **TUI** | None | No standalone terminal ADE ships. |
| **Desktop GUI** | None | Connects coding agents to iOS/Android simulators running externally. |
| **IDE** | Indirect | Consumed by Claude Code, Cursor, VS Code, and MCP-compatible agents. |
| **Web** | Partial | Hosted Expo MCP service links to EAS cloud builds and Expo account quotas. |
| **Mobile** | Indirect | Primary target is React Native / Expo iOS and Android apps and simulators. |
| **Tablet** | Indirect | Same React Native/Expo target scope. |
| **TV** | Indirect | Supports Expo TV targets indirectly via Metro/Expo tooling. |

### Hidden Flags, Environment Variables, and Wrappers

* **WebSocket tunnel transport (`@expo/mcp-tunnel`):** Bridges remote hosted Expo MCP calls back to local Metro dev servers and simulators over authenticated WebSocket tunnels.
* **Schema-validated MCP tools (`zod`):** Uses `@modelcontextprotocol/sdk` + `zod` to expose docs search, project inspection, and automation commands cleanly.
* **Low direct GitHub star signal:** `expo/expo-mcp` shows `9` stars (pushed `2026-07-29`); exact hosted EAS monthly quota figures remain unverified.
* **Bun runtime requirement:** Upstream repo builds specifically on **Bun**, adding an extra JS runtime outside Node.js and Rust.

---

## Core Concepts and Technical Mechanisms

* **React Native / Expo agent bridge:** Connects external coding agents to Expo documentation, dependency compatibility checks (`expo-doctor`), and simulator automation.
* **Local-to-cloud tunnel option:** Pairs local Metro bundlers with hosted Expo MCP endpoints via `@expo/mcp-tunnel` when remote agents need simulator feedback.
* **Permissive `MIT` server:** Allows teams working on Expo/React Native repos to inspect and self-host the MCP adapter freely.

```mermaid
flowchart LR
    Agent["srx-agent / IDE Agent"] --> Gate["Cedar Policy + Host Egress"]
    Gate --> Mcp["expo-mcp (Bun / TS, MIT)"]
    Mcp --> Local["Local Metro / iOS & Android Simulators"]
    Mcp -. "Optional @expo/mcp-tunnel" .-> Eas["Hosted Expo / EAS Cloud"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and freshness:** `9` GitHub stars (`expo/expo-mcp`, last pushed `2026-07-29` — modest activity relative to core `expo/expo`).
* **Bun runtime overhead:** Extra JS runtime footprint sits outside `srxd` (`Unmeasured` exact RSS inside Sharbh CI).
* **Hosted quota limits:** Exact monthly Free vs. paid EAS MCP call limits remain `Undisclosed` in fixed public tables here.

---

## Security Posture, CVEs, and User Pain Points

* **WebSocket tunnel exposure (`@expo/mcp-tunnel`):** Tunneling local Metro/simulator control out to cloud endpoints widens remote-execution exposure if left enabled on untrusted networks.
* **Bun + npm supply-chain surface:** Pulling Bun plus JS/TS MCP dependencies expands audit footprint outside Sharbh's pure-Rust `Cargo.lock`.
* **Slow upstream repo cadence:** Last push `2026-07-29` warrants pinning commits and checking compatibility with newer Expo SDKs.
* **Mobile-stack-only scope:** Zero value for pure-Rust, backend, or non-Expo repositories.

---

## Architectural Trade-offs and Limitations

* **External Bun runtime:** Unsuitable for embedding inside Sharbh's `MIT` single-binary Rust daemon.
* **Hosted quota coupling:** Cloud Expo MCP endpoints tie convenience features to Expo/EAS accounts.
* **Simulator host limits:** iOS Simulator execution still requires macOS + Xcode locally.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` MCP bridge tailored for Expo/React Native docs, package checks, and simulator workflows.
* Standard `zod` + `@modelcontextprotocol/sdk` protocol framing compatible with any MCP client.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects solely inside Expo/React Native repos behind `Cedar` policies and `AgentPolicyGate`, keeping Bun and `@expo/mcp-tunnel` disabled by default (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-MOB-003`).
* **Zero idle cost for non-Expo repos:** Pure-Rust, backend, and web repos pay zero memory or setup penalty (`ADR-0002`, `ADR-0003`).
* **Native build/log capture (`srx-verify`):** Streams `adb`, `xcodebuild`, and Metro logs directly into `VerificationEnvelope` alongside `expo-mcp` when opted in (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed Bun or Node.js runtimes inside Sharbh's core `MIT` binary.
* Never open outbound WebSocket tunnels (`@expo/mcp-tunnel`) from local simulators by default.
* Never depend on a hosted EAS quota for local mobile builds or diagnostics.

---

## Primary Sources

* [expo/expo-mcp Repository (`MIT`)](https://github.com/expo/expo-mcp)
* [Expo Official Documentation](https://docs.expo.dev)
* [Xcode MCP Bridge Dossier](../xcode-mcpbridge/README.md)

---

## Cross-References

* [Xcode MCP Bridge Dossier](../xcode-mcpbridge/README.md)
* [Android Studio Gemini Dossier](../android-studio-gemini/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
