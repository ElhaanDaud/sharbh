# Unity AI / Unity MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Unity](https://unity.com) | [CoplayDev/unity-mcp](https://github.com/CoplayDev/unity-mcp) | [IvanMurzak/Unity-MCP](https://github.com/IvanMurzak/Unity-MCP)
* **Access & License:** Official Unity AI (`com.unity.ai.assistant` + `unity mcp` CLI) **Proprietary** (Unity EULA/Terms); `CoplayDev/unity-mcp` (formerly `justinpbarnett/unity-mcp`) **MIT**; `IvanMurzak/Unity-MCP` **Apache-2.0**
* **Language / Stack:** Official: proprietary C# package + native relay binaries (`relay_linux` over Unix sockets/pipes) + Unity CLI; `CoplayDev`: Python `FastMCP` + WebSocket hub (`/hub/plugin`) + C# `MCPForUnity`; `IvanMurzak`: C# ASP.NET Core (`GameDev-MCP-Server`) + SignalR (`:8080`) + reflection plugin (`com.IvanMurzak.McpPlugin`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unity AI / Unity MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CoplayDev/unity-mcp` | SPDX `MIT` | release `v10.3.0` | stars `16,863` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official `unity mcp` CLI replaces deprecated `Unity Muse`/in-editor `MCP` via OS relay IPC. |
| **TUI** | None | No standalone terminal client; external TUI agents attach over `MCP`. |
| **Desktop GUI** | Full | Needs a running `Unity Editor` desktop instance (macOS, Windows, or Linux). |
| **IDE** | Indirect | External agents (`Claude Code`, `Cursor`, `VS Code`) drive Editor mutations over `MCP`. |
| **Web** | None | `Unity AI Gateway` billing sits in web dashboards; Editor `MCP` stays local. |
| **Mobile** | Indirect | Targets iOS/Android game builds compiled from `Unity Editor`. |
| **Tablet** | None | Not an authoring surface. |
| **TV** | Indirect | Targets console/TV build outputs only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecation pivot (`unity mcp` CLI):** Replaces deprecated `Unity Muse` and legacy in-editor `MCP` servers with standalone `relay_linux` Unix socket/pipe IPC.
* **`CoplayDev/unity-mcp` (`MIT`):** Three-layer bridge combining `Python` `FastMCP`, WebSocket hub (`/hub/plugin`), and `C#` `MCPForUnity`.
* **`IvanMurzak/Unity-MCP` (`Apache-2.0`):** `C#` `ASP.NET Core` bridge with `SignalR` on `:8080`, discovering tools via `[AiTool]`, `[AiPrompt]`, and `[AiResource]`.
* **Live Editor tool scope:** Inspects hierarchies, edits `GameObject`/`prefab` state, imports assets, updates `C#`, reads console logs, and runs `EditMode`/`PlayMode` tests.

---

## Core Concepts and Technical Mechanisms

`Unity AI / Unity MCP` covers three bridges to a running `Unity Editor`: official proprietary `unity mcp` CLI, `MIT` `CoplayDev/unity-mcp` (`FastMCP` + WebSocket), and `Apache-2.0` `IvanMurzak/Unity-MCP` (`ASP.NET Core` + `SignalR`).

* **Semantic scene mutation:** Edits live `Unity` object graphs inside the Editor instead of corrupting fragile `.unity` and `.prefab` `YAML` files.
* **Closed-loop console feedback:** Reads compiler errors, runtime exceptions, and `EditMode`/`PlayMode` results straight into agent turns.
* **Official `unity mcp` relay:** Uses `relay_linux` over Unix sockets/pipes; free CLI relay stays separate from paid `AI Gateway` credits.
* **`CoplayDev` `FastMCP` hub:** Routes `Python` `FastMCP` calls through WebSocket `/hub/plugin` to `MCPForUnity` (`MIT`).
* **`IvanMurzak` `SignalR` bridge:** Runs `GameDev-MCP-Server` on `:8080` with `com.IvanMurzak.McpPlugin` (`Apache-2.0`).
* **Attribute tool discovery:** Registers Editor actions declaratively via `[AiTool]`, `[AiPrompt]`, and `[AiResource]`.
* **Asset and `.meta` updates:** Coordinates imports and `C#` script edits beside generated `.meta` GUID files.
* **Proprietary host requirement:** Needs closed-source `Unity Editor` running locally for scene edits and `PlayMode` tests.
* **Loopback port exposure:** `:8080` and `/hub/plugin` expose live Editor execution if left unauthenticated on localhost.
* **Heavy external runtimes:** `Unity Editor`, `Python`, and `ASP.NET Core` sit outside Sharbh's `<50 MB` pure-Rust `srxd`.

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

## Release Notes and Feature Evolution

* **`Unity Muse` -> `unity mcp` pivot:** Deprecated legacy in-editor `MCP` in favor of OS relay IPC (`unity mcp` CLI).
* **Open community bridge split:** `CoplayDev/unity-mcp` (`MIT`, renamed from `justinpbarnett/unity-mcp`) and `IvanMurzak/Unity-MCP` (`Apache-2.0`) matured in parallel.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `MCP` **`Interop`** selecting whichever bridge the project uses.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Endpoint | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `unity mcp` CLI | Official | OS Unix socket/pipe relay | External `Interop` binary |
| `/hub/plugin` WS | `CoplayDev` | `Python` `FastMCP` WebSocket hub | Scoped inside `srx-sandbox` |
| `SignalR :8080` | `IvanMurzak` | `ASP.NET Core` hub endpoint | Isolated from untrusted workers |
| `[AiTool]` attributes | `C#` plugin | Auto-exposes Editor actions | Gated by `Cedar` policy |
| `.meta` + `.unity` diff | VCS | Tracks live Editor GUID changes | Reviewed in `srx-vcs` |

---

## Developer Workflow Analysis

1. **Pick project bridge:** Team uses official `unity mcp`, `MIT` `CoplayDev`, or `Apache-2.0` `IvanMurzak` externally.
2. **Checkpoint VCS first:** Take an `srx-vcs` snapshot before mutating live scene state inside `Unity Editor`.
3. **Gate mutations with `Cedar`:** `AgentPolicyGate` restricts live scene edits and `PlayMode` triggers to approved sessions.
4. **Isolate loopback hubs:** Keep `:8080` and `/hub/plugin` inaccessible to untrusted worker processes.
5. **Verify diffs and tests:** Review `.meta`/prefab `YAML` diffs alongside `EditMode`/`PlayMode` results in `VerificationEnvelope`.

---

## Empirical Metrics and Benchmarks

* **Scene-mutation latency:** IPC round-trips across Unix sockets, WebSocket `/hub/plugin`, and `SignalR` `:8080` stay `Unmeasured` inside Sharbh CI.
* **External runtime RAM:** Running `Unity Editor` plus `Python` `FastMCP` or `ASP.NET Core` uses gigabytes outside `srxd` (`Unmeasured`).
* **Asset/meta conflict rate:** Exact merge conflict reductions versus raw `YAML` edits stay `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary `Unity` host:** Scene edits and `PlayMode` runs need the closed-source Editor running locally.
* **Loopback port exposure (`:8080`, `/hub/plugin`):** Unauthenticated hubs let local processes run Editor scripts unless isolated.
* **Heavy bridge stacks:** `Python` and `.NET`/`ASP.NET Core` expand supply-chain scope outside pure Rust.
* **Bridge version churn:** Pivots from `Unity Muse` to `unity mcp` create skew across team repos.
* **Credit-metered `AI Gateway`:** Broader Unity cloud AI incurs commercial fees separate from free CLI relays.
* **CVEs and advisories:** Composite entry; no single composite NVD CVE applies as of `2026-12-20`. Track `Unity`, `CoplayDev`, and `IvanMurzak` advisories separately.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Safe live object-graph edits; closed-loop `EditMode`/`PlayMode` tests; permissive `MIT` (`CoplayDev`) and `Apache-2.0` (`IvanMurzak`) bridges. |
| **Weaknesses** | Closed `Unity Editor` host; unauth `:8080`/`/hub/plugin` exposure; heavy `Python`/`.NET` stacks; bridge churn. |
| **Opportunities** | Connect existing Unity repos over standard `MCP` while adding VCS checkpoints and `Cedar` scoping (`FF-GAM-001`). |
| **Threats** | Local processes abusing open `:8080`/`/hub/plugin` hubs and corrupted live scenes without VCS checkpoints. |

### Strategic Takeaways

* **SO:** Connect over standard `MCP` to whichever bridge (`unity mcp`, `CoplayDev`, `IvanMurzak`) a project runs (`FF-GAM-001`).
* **WO:** Keep `Python`, `ASP.NET Core`, and proprietary `Unity` binaries outside `srxd` (`ADR-0001`, `ADR-0006`).
* **ST:** Isolate `:8080` and `/hub/plugin` and gate live Editor mutations behind `Cedar` + `srx-vcs` checkpoints (`ADR-0004`, `ADR-0007`).
* **WT:** Never tie core workflows to credit-metered `AI Gateway` plans or un-checkpointed mutations (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Unity MCP` (Composite `Interop`) | Raw `.unity` `YAML` Edits | `Bevy` + `BRP` (Rust) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Proprietary` CLI; `MIT`/`Apache-2.0` bridges | N/A (fragile text) | `MIT`/`Apache-2.0` (`$0`) | Open core |
| **Idle Footprint** | Multi-GB Editor + `Python`/`.NET` | Zero extra daemon | Native Rust engine | `<50 MB` idle `srxd` |
| **Offline / Air-Gap** | Local Editor relay works offline | Full offline | Full offline | Local-first |
| **Scene Safety** | Live object-graph API | High GUID/YAML corrupt risk | Typed Rust ECS | VCS-checkpointed |
| **Sharbh Status** | Optional `MCP` `Interop` | Discouraged | Companion engine | `Cedar`-gated |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Unity Game Dev** | Edit scenes and run `PlayMode`. | Raw `YAML` edits break prefabs. | Zero; reuse chosen bridge. | `srx-vcs` + `MCP` link. |
| **Security Engineer** | Lock down `:8080` / `/hub/plugin`. | Open localhost hubs run `C#`. | Low; `Cedar` + sandbox. | Worker isolation gate. |
| **Pure-Rust Dev** | Keep IDE lean with zero `.NET`. | Multi-GB Editor bloat. | Zero; Unity stays optional. | Zero binaries in `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local proc hijacks `:8080`. | Loopback binding. | Isolate hubs from untrusted workers. |
| **Tampering** | Bad script corrupts live `.unity`. | Live object-graph checks. | Checkpoint in `srx-vcs` pre-edit. |
| **Repudiation** | Disputed prefab/asset change. | Editor console logs. | Record `.meta`/YAML diff in envelope. |
| **Information Disclosure** | Assets sent to paid `AI Gateway`. | Local relay separation. | Block gateway egress in `AirgapLocal`. |
| **Denial of Service** | `PlayMode` loop freezes Editor. | Manual stop button. | Enforce outer `srx-verify` timeout. |
| **Elevation of Privilege** | Untrusted `C#` script runs in Editor. | Human approval options. | Gate script writes via `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unauth local hub script exec** | Critical | Medium | Host/project compromise | Sandbox network check | Isolate `:8080` and `/hub/plugin`. |
| **Live scene corrupted mid-run** | High | Medium | Broken `.unity`/`.prefab` | `srx-vcs` diff check | Restore pre-edit VCS checkpoint. |
| **Missing `.meta` GUID sync** | Medium | High | Broken asset references | `srx-vcs` diff review | Commit `.meta` with asset changes. |
| **Bridge version mismatch** | Medium | High | Failed `MCP` tool call | Startup schema probe | Pin chosen bridge release. |
| **Paid `AI Gateway` surprise bill** | Low | Medium | Credit overage | Egress policy check | Use free local CLI relay only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Unity game developers, technical artists, and studio QA engineers who automate scene hierarchies, prefabs, `C#` edits, and `EditMode`/`PlayMode` tests. |
| **Positioning & Messaging** | Live `Unity Editor` `MCP` bridges that let agents mutate semantic scene graphs safely instead of fragile `.unity` and `.prefab` `YAML`. |
| **Distribution & Acquisition Channels** | Split channels: official `unity mcp` CLI (replacing `Unity Muse`), `CoplayDev/unity-mcp` (`MIT`, `16,863` stars, `v10.3.0`), and `IvanMurzak/Unity-MCP` (`Apache-2.0`). |
| **Pricing, Packaging & Monetization** | Official `unity mcp` relay is free under Unity EULA, while `AI Gateway` meters cloud credits (`Undisclosed` rates). Community bridges are `$0` OSS. |
| **Sales Motion & Adoption Loop** | Bottom-up `MCP` install into `Claude Code`, `Cursor`, or `VS Code` on a live `Unity Editor` converts studio seats to `Unity AI Gateway`. |
| **Ecosystem, Partnerships & Moats** | Deep lock-in to the proprietary `Unity Editor` object graph, `.meta` GUID lifecycle, and `[AiTool]` discovery on macOS, Linux, and Windows. |
| **Retention, Expansion & Risks** | High studio retention, offset by open localhost hubs (`:8080`, `/hub/plugin`), heavy `Python`/`ASP.NET Core` stacks, and `Unity Muse` deprecation churn. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect `srx-agent` over `MCP` (`FF-GAM-001`) to whichever bridge a studio uses (`unity mcp`, `CoplayDev/unity-mcp`, or `IvanMurzak/Unity-MCP`). Avoid mandatory `AI Gateway` tiers.
* **Zero-lock-in land-and-expand path:** Take `srx-vcs` checkpoints before live scene mutations, isolate `:8080` and `/hub/plugin` inside `srx-sandbox`, and enforce `Cedar` + `AgentPolicyGate` (`ADR-0004`, `ADR-0007`). Record `.meta`/prefab diffs plus `PlayMode` results in `VerificationEnvelope`.
* **Boundary messaging:** Keep `Unity Editor`, `Python` `FastMCP`, and `ASP.NET Core` external to `<50 MB` pure-Rust `srxd` (`ADR-0001`, `ADR-0006`) so game workflows stay optional and fail-closed.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Safe live scene-tree, prefab, console, and `PlayMode` test control that raw `YAML` editing cannot match reliably.
* Cross-platform macOS and Linux Editor support with both `MIT` (`CoplayDev`) and `Apache-2.0` (`IvanMurzak`) community bridges.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects over standard `MCP` to the project's chosen bridge (`unity mcp`, `CoplayDev`, or `IvanMurzak`) without bundling `Python`, `ASP.NET Core`, or `Unity` binaries inside `srxd` (`ADR-0001`, `ADR-0006`, `FF-GAM-001`).
* **Policy-scoped loopback control:** Routes scene/asset mutations and `PlayMode` runs behind `Cedar` auth and `AgentPolicyGate`, isolating `:8080` and `/hub/plugin` from untrusted workers (`ADR-0004`, `ADR-0007`).
* **VCS and `VerificationEnvelope` pairing:** Links live Editor mutations with `srx-vcs` diff review so `.meta` files, prefab `YAML`, and test outputs validate cleanly before merge (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed `Python`, `.NET`/`SignalR`, or proprietary `Unity` relay binaries inside Sharbh's core `MIT` runtime.
* Never couple core agent workflows to credit-metered proprietary AI gateways.
* Never allow unapproved headless mutations against live Editor state outside VCS checkpoints.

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
