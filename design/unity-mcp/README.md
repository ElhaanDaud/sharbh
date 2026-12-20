# Unity AI / Unity MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Unity](https://unity.com)
* **Access & License:** Official Unity AI (`com.unity.ai.assistant` + Unity CLI `unity mcp`) **Proprietary** (Unity EULA/Terms); community `CoplayDev/unity-mcp` (formerly `justinpbarnett/unity-mcp`) **MIT**; community `IvanMurzak/Unity-MCP` **Apache-2.0**
* **Language / Stack:** Official: proprietary C# package + native relay binaries (`relay_linux` via Unix sockets/pipes) + Unity CLI; `CoplayDev`: Python `FastMCP` + WebSocket hub (`/hub/plugin`) + C# `MCPForUnity` editor package; `IvanMurzak`: C# ASP.NET Core bridge (`GameDev-MCP-Server`) + SignalR (`:8080`) + C# plugin (`com.IvanMurzak.McpPlugin`) using `[AiTool]`/`[AiPrompt]`/`[AiResource]` reflection
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unity AI / Unity MCP**

---

## Core Concepts & Technical Mechanisms

Unity's agentic surface spans a proprietary official CLI bridge and two widely used permissive community MCP bridges, all supporting live Editor control on macOS and Linux.

* **Official `unity mcp` CLI:** Replaces the deprecated Unity Muse and in-editor MCP server with free `unity mcp` CLI commands (no concurrency caps reported as of mid-to-late 2026) backed by native OS relay binaries (`relay_linux` using Unix sockets/pipes), separate from the credit-metered AI Gateway.
* **`CoplayDev/unity-mcp` (`MIT`):** Three-layer bridge combining a Python `FastMCP` server, a WebSocket plugin hub (`/hub/plugin`), and the `MCPForUnity` C# Editor package.
* **`IvanMurzak/Unity-MCP` (`Apache-2.0`):** C# ASP.NET Core bridge with SignalR on port `8080`, discovering Editor tools/prompts/resources automatically through reflection attributes (`[AiTool]`, `[AiPrompt]`, `[AiResource]`).
* **Common Live Capabilities:** Scene hierarchy inspection, GameObject and asset mutation, C# script editing, Editor console log streaming, and EditMode/PlayMode test execution inside a running Unity Editor.

---

## Architectural Trade-offs & Limitations

* **Proprietary Engine Requirement:** Unity Editor itself is closed-source and must be running locally to execute scene mutations, asset imports, and Editor test loops.
* **Heavy External Bridge Runtimes:** Depending on the chosen bridge, users pull in Python (`FastMCP`) or .NET/ASP.NET Core SignalR runtimes outside a pure-Rust ADE.
* **Fragmented Ecosystem & Deprecation Churn:** Rapid migration from Unity Muse and in-editor MCP servers to `unity mcp` CLI creates version skew across Unity projects and community bridges.
* **Credit-Metered Official Gateway:** While `unity mcp` CLI commands are free, Unity's broader AI Gateway remains proprietary and credit-metered.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Exposes deep live scene-tree, prefab/asset, console, and test-loop control that plain text file editing of `.unity` YAML cannot reliably perform.
* Works on both macOS and Linux Unity Editor installations, with permissive `MIT` (`CoplayDev`) and `Apache-2.0` (`IvanMurzak`) community bridges available alongside the official CLI.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects over standard MCP to whichever bridge the project uses (`unity mcp` CLI, `CoplayDev/unity-mcp`, or `IvanMurzak/Unity-MCP`) without bundling Python, ASP.NET Core, or proprietary Unity binaries in `srxd`.
* **Policy-gated scene mutations:** Scene/asset modifications and PlayMode test invocations traverse `Cedar` authorization and `AgentPolicyGate`, keeping loopback WebSocket/SignalR ports (`:8080`, `/hub/plugin`) scoped away from untrusted workers.
* **Git-safe workflow coordination:** Pairs live Editor mutations with `srx-vcs` diff inspection so generated `.meta` files, prefab YAML edits, and test logs land inside Sharbh's `VerificationEnvelope` before merge.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Python or .NET/SignalR bridge stacks inside Sharbh's core `MIT` binary.
* Coupling Sharbh's agent runtime to credit-metered proprietary AI gateways.
* Unbounded headless mutations against running Editor state outside explicit policy and VCS checkpoints.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
