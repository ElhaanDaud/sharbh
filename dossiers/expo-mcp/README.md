# Expo MCP (`expo/expo-mcp`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [expo/expo-mcp](https://github.com/expo/expo-mcp) | [Expo Docs](https://docs.expo.dev)
* **Access & License:** Official `expo/expo-mcp` **`MIT`** (hosted Expo MCP service available on Free Expo accounts with quota limits and paid EAS plans; community `JubaKitiashvili/everything-react-native-expo` `MIT`)
* **Language / Stack:** **TypeScript / JavaScript** built for **Bun** runtime, `@modelcontextprotocol/sdk`, `ws`, `zod`, and `@expo/mcp-tunnel` WebSocket transport
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Expo MCP** (`expo/expo-mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `expo/expo-mcp` | SPDX `MIT` | stars `9` | pushed `2026-07-29` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as an `MCP` server launched alongside Expo dev servers (`expo start`) over Bun/Node. |
| **TUI** | None | No standalone terminal ADE ships. |
| **Desktop GUI** | None | Connects coding agents to iOS/Android simulators running externally. |
| **IDE** | Partial | Consumed by Claude Code, Cursor, VS Code, and `MCP`-compatible agents. |
| **Web** | Partial | Hosted Expo MCP service links to `EAS` cloud builds and Expo account quotas. |
| **Mobile** | Partial | Primary target is React Native / Expo iOS and Android apps and simulators. |
| **Tablet** | Partial | Same React Native/Expo target scope. |
| **TV** | Partial | Supports Expo TV targets indirectly via Metro/Expo tooling. |

### Hidden Flags, Environment Variables, and Wrappers

* **WebSocket tunnel transport (`@expo/mcp-tunnel`):** Bridges remote hosted Expo `MCP` calls back to local Metro dev servers and simulators over authenticated WebSocket tunnels.
* **Schema-validated MCP tools (`zod`):** Uses `@modelcontextprotocol/sdk` + `zod` to expose docs search, project inspection, and automation commands cleanly.
* **Low direct GitHub star signal:** `expo/expo-mcp` shows `9` stars (pushed `2026-07-29`); exact hosted `EAS` monthly quota figures remain unverified.
* **Bun runtime requirement:** Upstream repo builds specifically on **Bun**, adding an extra JS runtime outside `Node.js` and `Rust`.

---

## Core Concepts & Technical Mechanisms

`expo/expo-mcp` (`MIT`) is an official `Bun`/`TypeScript` `MCP` adapter connecting coding agents to `Expo` documentation, `expo-doctor` dependency checks, local `Metro` dev servers, and `iOS`/`Android` simulators.

* **`React Native` / `Expo` agent bridge:** Connects external coding agents to `Expo` docs, `expo-doctor` checks, and simulator automation.
* **`@modelcontextprotocol/sdk` + `zod`:** Validates every tool input and response schema with `zod` before passing calls to local dev servers.
* **Local-to-cloud tunnel (`@expo/mcp-tunnel`):** Pairs local `Metro` bundlers with hosted `Expo MCP` endpoints over `ws` WebSocket tunnels when remote agents need feedback.
* **`Bun` runtime target:** Built around `Bun` rather than pure Rust, keeping it strictly out-of-process from `srxd`.
* **Hosted `EAS` integration:** Connects to `Free` `Expo` accounts (quota-limited) and paid `EAS` build plans for cloud mobile workflows.
* **Permissive `MIT` server:** Lets teams on `Expo`/`React Native` repos inspect and self-host the adapter freely.
* **Simulator automation:** Drives external `iOS` and `Android` simulators via `expo start`, `adb`, and `xcodebuild` hosts.
* **Community ecosystem (`everything-react-native-expo`):** Companion `MIT` community packs extend rules around `Expo` conventions.
* **Modest direct activity (`9` stars):** Last push `2026-07-29` indicates narrow direct repo velocity relative to core `expo/expo`.
* **Mobile-stack-only scope:** Zero runtime overhead or value for pure-Rust, backend, or non-`Expo` repositories.

```mermaid
flowchart LR
    Agent["srx-agent / IDE Agent"] --> Gate["Cedar Policy + Host Egress"]
    Gate --> Mcp["expo-mcp (Bun / TS, MIT)"]
    Mcp --> Local["Local Metro / iOS & Android Simulators"]
    Mcp -. "Optional @expo/mcp-tunnel" .-> Eas["Hosted Expo / EAS Cloud"]
```

---

## Release Notes and Feature Evolution

* **Initial `MIT` adapter (`9` stars, pushed `2026-07-29`):** Ships `Bun` `MCP` server (`@modelcontextprotocol/sdk`, `ws`, `zod`) plus `@expo/mcp-tunnel` WebSocket bridge.
* **Hosted quota tiering:** Available on Free Expo accounts (quota-limited) and paid `EAS` plans; exact monthly call limits remain `Undisclosed`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** solely inside opted-in `Expo`/`React Native` repos.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Package | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `expo start` | Dev server | Launches local `Metro` bundler | Supervised out-of-process `Interop` |
| `@expo/mcp-tunnel` | Transport | WebSocket bridge to hosted Expo MCP | Disabled by default (`AirgapLocal`) |
| `zod` schemas | Validation | Typed `MCP` tool argument checks | `Cedar` + `AgentPolicyGate` |
| `expo-doctor` | Diagnostics | Dependency compatibility checks | Captured in `VerificationEnvelope` |
| `Bun` runtime | Host | External JS runtime | Never embedded inside `srxd` |

---

## Developer Workflow Analysis

1. **Opt in (Expo repos only):** Developer enables `expo-mcp` out-of-process inside an `Expo`/`React Native` workspace behind `Cedar` policy.
2. **Keep tunnels off:** Local `Metro`, `adb`, and `xcodebuild` workflows run without enabling outbound `@expo/mcp-tunnel` WebSockets.
3. **Capture diagnostics:** `srx-verify` streams `adb`, `xcodebuild`, and `Metro` logs alongside `expo-doctor` into `VerificationEnvelope`.
4. **Zero cost elsewhere:** Non-Expo repos never spawn `Bun` or load `expo-mcp` tool schemas.

---

## Empirical Metrics and Benchmarks

* **Adoption and freshness:** `9` GitHub stars (`expo/expo-mcp`, last pushed `2026-07-29` — modest activity relative to core `expo/expo`).
* **Bun runtime overhead:** Extra JS runtime footprint sits outside `srxd` (`Unmeasured` exact RSS inside Sharbh CI).
* **Hosted quota limits:** Exact monthly Free vs. paid `EAS` MCP call limits remain `Undisclosed` in fixed public tables here.

---

## Security Posture, CVEs, and User Pain Points

* **WebSocket tunnel exposure (`@expo/mcp-tunnel`, pain point):** Tunneling local `Metro`/simulator control out to cloud endpoints widens remote-execution exposure if left enabled on untrusted networks.
* **`Bun` + `npm` supply-chain surface:** Pulling `Bun` plus JS/TS `MCP` dependencies expands audit footprint outside Sharbh's pure-Rust `Cargo.lock`.
* **Slow upstream repo cadence (pain point):** Last push `2026-07-29` warrants pinning commits and checking compatibility with newer `Expo` SDKs.
* **Mobile-stack-only scope:** Zero value for pure-Rust, backend, or non-`Expo` repositories.
* **CVEs and advisories:** No specific NVD CVE entries verified for `expo/expo-mcp` as of `2026-12-20`; commit pinning recommended.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Official `MIT` `MCP` bridge for `Expo`/`React Native`; standard `zod` + `@modelcontextprotocol/sdk` framing; self-hostable. |
| **Weaknesses** | External `Bun` runtime tax; low direct repo activity (`9` stars, last push `2026-07-29`); `@expo/mcp-tunnel` exposure; `iOS` simulator requires `macOS` + `Xcode`. |
| **Opportunities** | Enabling opt-in out-of-process `Interop` solely on `Expo` repos while streaming `adb`/`xcodebuild`/`Metro` logs natively into `VerificationEnvelope`. |
| **Threats** | Remote-exec risk if outbound `@expo/mcp-tunnel` runs on untrusted networks and `Bun`/`npm` supply-chain drift. |

### Strategic Takeaways

* **SO:** Attach `expo-mcp` strictly as opt-in out-of-process `Interop` behind `Cedar` and `AgentPolicyGate` (`FF-MOB-003`).
* **WO:** Keep `@expo/mcp-tunnel` disabled by default under `AirgapLocal` so local simulators stay unreachable externally.
* **ST:** Pin exact commits/versions and never embed `Bun` or `Node.js` inside Sharbh's `Apache-2.0` core (`ADR-0001`, `ADR-0006`).
* **WT:** Normalize `adb`, `xcodebuild`, and `Metro` logs directly inside `srx-verify` `VerificationEnvelope`.

---

## Competitive Positioning and TCO

| Dimension | `expo-mcp` (`MIT` `Interop`) | Hosted `Expo/EAS` MCP | `Sharbh` (`srx-verify` + `Interop`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` self-hosted | Free quota / paid `EAS` | `MIT` core (`$0`) | Zero lock-in |
| **Idle Footprint** | `Bun` proc (when opted in) | Cloud endpoint | Zero on non-Expo repos | On-demand only |
| **Offline / Air-Gap** | Local `Metro` (no tunnel) | `0%` cloud tunnel | Full `AirgapLocal` default | Tunnels off |
| **Scope Fit** | `Expo`/`React Native` only | `Expo`/`EAS` cloud | Polyglot core + opt-in | No idle cost |
| **Sharbh Status** | Optional `Interop` | Disabled by default | Built-in `srx-verify` | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **React Native / Expo Dev** | Connect agents to `Metro` & docs. | Extra `Bun` setup + quota caps. | Low; opt-in `MCP` entry. | `Cedar`-gated `Interop` + logs. |
| **Security Engineer** | Keep simulator bridges local-only. | `@expo/mcp-tunnel` exposes dev host. | Zero; tunnels off by default. | `AirgapLocal` + egress policy. |
| **Non-Mobile Rust Dev** | Pay zero RAM for mobile tooling. | Bundled JS runtimes waste disk. | Zero; never loaded unless opted in. | `<50 MB` pure-Rust `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue remote endpoint attaches to tunnel. | Authenticated `ws` tunnel. | Disable `@expo/mcp-tunnel` by default. |
| **Tampering** | Malicious `npm` update alters `expo-mcp`. | Commit/version pinning. | Verify pinned digest before launch. |
| **Repudiation** | Disputed simulator/build action by agent. | `MCP` call logs. | Signed `srx-audit.db` receipts. |
| **Information Disclosure** | Local `Metro` bundle leaks via tunnel. | Opt-in tunnel flag. | `AirgapLocal` blocks outbound `ws`. |
| **Denial of Service** | `EAS` quota cap stalls cloud MCP calls. | Local self-hosted server. | Local `Metro` + `expo-doctor` path. |
| **Elevation of Privilege** | Unconfined `Bun` MCP runs host shell. | Standard user perms. | `srx-sandbox` + fail-closed `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Exposed `@expo/mcp-tunnel` on untrusted net** | Critical | Medium | Remote dev-server access | Egress policy block | Keep tunnel off; run locally only. |
| **Stale `expo-mcp` breaks new Expo SDK** | Medium | High | Tool schema/doctor errors | Last push `2026-07-29` | Pin version; fall back to `adb`/`xcodebuild`. |
| **`EAS` Free quota blocks workflow** | Low | Medium | Cloud MCP failures | Quota error | Use local `expo-mcp` + docs. |
| **`Bun`/`npm` supply-chain advisory** | High | Medium | Host compromise | Advisory scan | Isolate inside `srx-sandbox`. |
| **Linux host lacks `iOS` Simulator** | Low | High | No `iOS` preview locally | OS check | Run `Android` / `Expo` web targets. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `React Native` and `Expo` mobile teams who connect coding agents (`Claude Code`, `Cursor`, `VS Code`) to `Metro`, `expo-doctor`, and `iOS`/`Android` simulators. |
| **Positioning & Messaging** | Positions `expo/expo-mcp` as the official `MIT` `MCP` bridge that gives coding agents structured `Expo` docs, dependency checks, and simulator automation. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`expo/expo-mcp`, `9` stars, pushed `2026-07-29`), Expo docs (`docs.expo.dev`), `EAS` accounts, and `everything-react-native-expo`. |
| **Pricing, Packaging & Monetization** | Self-hosted `Bun`/`TypeScript` `MCP` adapter ships under `MIT` (`$0`); hosted Expo MCP runs on Free Expo accounts (quota limits `Undisclosed`) and paid `EAS` build plans. |
| **Sales Motion & Adoption Loop** | Ecosystem PLG motion: start with local `expo start` and `expo-mcp` over `stdio`, then link remote `@expo/mcp-tunnel` WebSockets to paid `EAS` cloud mobile build workflows. |
| **Ecosystem, Partnerships & Moats** | Ties directly into `Expo` SDK conventions, `@modelcontextprotocol/sdk`, `zod` schemas, and `EAS` cloud accounts to retain mobile teams inside Expo tooling. |
| **Retention, Expansion & Risks** | Slow upstream cadence (`9` stars, last push `2026-07-29`), `Bun` plus `npm` supply-chain surface, and outbound `@expo/mcp-tunnel` exposure limit enterprise adoption outside `Expo` repos. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Enable `expo-mcp` solely as opt-in out-of-process `Interop` (`FF-MOB-003`) inside `Expo` workspaces behind `Cedar` and `AgentPolicyGate`. Non-Expo repos pay zero idle cost.
* **Zero-lock-in expansion path:** Pair local `Metro` inspection with `srx-verify` `VerificationEnvelope` capture across `adb`, `xcodebuild`, and `expo-doctor` (`ADR-0005`, `ADR-0007`, `ADR-0008`). Disable `@expo/mcp-tunnel` under `AirgapLocal`.
* **Boundary messaging:** Pin `expo/expo-mcp` digests inside `srx-sandbox`, exclude `Bun` and `Node.js` from `srxd` (`ADR-0001`, `ADR-0006`), and bypass hosted `EAS` quota limits locally.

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
