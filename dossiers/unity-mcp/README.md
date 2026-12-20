# Unity AI / Unity MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Unity](https://unity.com) | [CoplayDev/unity-mcp](https://github.com/CoplayDev/unity-mcp) | [IvanMurzak/Unity-MCP](https://github.com/IvanMurzak/Unity-MCP)
* **Access & License:** Official Unity AI (`com.unity.ai.assistant` + `unity mcp` CLI) **Proprietary** (Unity EULA/Terms); `CoplayDev/unity-mcp` (formerly `justinpbarnett/unity-mcp`) **MIT**; `IvanMurzak/Unity-MCP` **Apache-2.0**
* **Language / Stack:** Official: proprietary C# package + native relay binaries (`relay_linux` over Unix sockets/pipes) + Unity CLI; `CoplayDev`: Python `FastMCP` + WebSocket hub (`/hub/plugin`) + C# `MCPForUnity`; `IvanMurzak`: C# ASP.NET Core (`GameDev-MCP-Server`) + SignalR (`:8080`) + reflection plugin (`com.IvanMurzak.McpPlugin`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unity AI / Unity MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `unity mcp CLI (Proprietary) + CoplayDev/unity-mcp (MIT) + IvanMurzak/Unity-MCP (Apache-2.0)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official `unity mcp` CLI replaces deprecated Unity Muse/in-editor MCP with OS relay IPC. |
| **TUI** | None | No standalone terminal client ships; external TUI agents connect over MCP. |
| **Desktop GUI** | Full | Requires a running Unity Editor desktop instance (macOS, Windows, or Linux). |
| **IDE** | Indirect | External coding agents (Claude Code, Cursor, VS Code) drive Editor mutations over MCP. |
| **Web** | None | Unity AI Gateway billing sits in web dashboards; Editor MCP stays local. |
| **Mobile** | Indirect | Targets iOS/Android game builds compiled from Unity Editor. |
| **Tablet** | None | Not an authoring surface. |
| **TV** | Indirect | Targets console/TV build outputs only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecation pivot (`unity mcp` CLI):** Replaces deprecated Unity Muse and legacy in-editor MCP servers with standalone `unity mcp` relay commands (`relay_linux` via Unix sockets/pipes); free CLI commands remain distinct from Unity's credit-metered AI Gateway.
* **`CoplayDev/unity-mcp` (`MIT`):** Three-layer architecture combining Python `FastMCP`, a WebSocket hub (`/hub/plugin`), and the `MCPForUnity` C# Editor package.
* **`IvanMurzak/Unity-MCP` (`Apache-2.0`):** C# ASP.NET Core bridge with SignalR on `:8080`, discovering Editor tools automatically via `[AiTool]`, `[AiPrompt]`, and `[AiResource]` attributes.
* **Live Editor tool scope:** Exposes scene hierarchy inspection, GameObject/prefab edits, asset imports, C# script updates, Editor console logs, and EditMode/PlayMode test execution.

---

## Core Concepts and Technical Mechanisms

* **Semantic scene mutation:** Operates directly on live Unity object graphs inside the running Editor instead of corrupting fragile `.unity` and `.prefab` YAML files via raw text patches.
* **Closed-loop console + test feedback:** Reads compilation errors, runtime exceptions, and EditMode/PlayMode test results directly back into the agent turn.
* **Multiple permissive bridge choices:** Teams select official `unity mcp` CLI, `MIT` Python `FastMCP`, or `Apache-2.0` .NET SignalR according to stack preference.

```mermaid
flowchart LR
    Agent["srx-agent"] --> Gate["Cedar Policy + AgentPolicyGate"]
    Gate --> Official["unity mcp CLI (Unix Socket Relay)"]
    Gate --> Coplay["CoplayDev/unity-mcp (FastMCP + WS /hub/plugin)"]
    Gate --> Ivan["IvanMurzak/Unity-MCP (ASP.NET SignalR :8080)"]
    Official --> Editor["Running Unity Editor (macOS / Linux / Win)"]
    Coplay --> Editor
    Ivan --> Editor
```

---

## Empirical Metrics and Benchmarks

* **Scene-mutation latency:** Exact IPC round-trip timings across Unix sockets, WebSocket `/hub/plugin`, and SignalR `:8080` remain `Unmeasured` inside Sharbh CI.
* **External runtime RAM overhead:** Running Unity Editor plus Python `FastMCP` or ASP.NET Core SignalR consumes gigabytes of RAM outside `srxd` (`Unmeasured`).
* **Asset/meta conflict rate:** Exact merge conflict reductions versus raw YAML editing remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary Unity Engine dependency:** Scene mutation and PlayMode testing require the closed-source Unity Editor running locally.
* **Loopback port exposure (`:8080`, `/hub/plugin`):** Unauthenticated local WebSocket or SignalR hubs expose live Editor script execution to untrusted local processes unless isolated carefully.
* **Heavy external bridge stacks:** Pulling Python or .NET/ASP.NET Core runtimes expands supply-chain footprint outside pure Rust.
* **Version churn across bridges:** Shifting from Unity Muse and legacy in-editor MCP servers to `unity mcp` CLI causes version skew across projects.
* **Credit-metered AI Gateway:** Broader Unity cloud AI features incur commercial credit fees separate from free CLI relay calls.

---

## Architectural Trade-offs and Limitations

* **Closed game-engine host:** Unusable inside pure open-source `MIT` packaging or headless Linux CI without licensed Unity Editor containers.
* **Unbounded live mutation risk:** Editing active scene state directly lacks atomic Git-style rollback unless paired with VCS snapshots and `.meta` diff tracking.
* **Game-engine-only scope:** Zero utility outside Unity C# projects.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Safe live scene-tree, prefab, console, and PlayMode test control that raw YAML editing cannot replicate reliably.
* Cross-platform macOS and Linux Editor support with both `MIT` (`CoplayDev`) and `Apache-2.0` (`IvanMurzak`) community bridges.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects over standard MCP to the project's chosen bridge (`unity mcp`, `CoplayDev`, or `IvanMurzak`) without bundling Python, ASP.NET Core, or Unity binaries inside `srxd` (`ADR-0001`, `ADR-0006`, `FF-GAM-001`).
* **Policy-scoped loopback control:** Routes scene/asset mutations and PlayMode runs behind `Cedar` authorization and `AgentPolicyGate`, isolating `:8080` and `/hub/plugin` from untrusted workers (`ADR-0004`, `ADR-0007`).
* **VCS + `VerificationEnvelope` integration:** Pairs live Editor mutations with `srx-vcs` diff review so generated `.meta` files, prefab YAML, and test outputs validate cleanly before merge (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed Python, .NET/SignalR, or proprietary Unity relay binaries inside Sharbh's core `MIT` runtime.
* Never couple core agent workflows to credit-metered proprietary AI gateways.
* Never allow unapproved headless mutations against running Editor state outside VCS checkpoints.

---

## Primary Sources

* [Unity Official Site](https://unity.com)
* [Unity AI / MCP Documentation](https://docs.unity3d.com)
* [CoplayDev/unity-mcp Repository (`MIT`)](https://github.com/CoplayDev/unity-mcp)
* [IvanMurzak/Unity-MCP Repository (`Apache-2.0`)](https://github.com/IvanMurzak/Unity-MCP)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Xcode MCP Bridge Dossier](../xcode-mcpbridge/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
