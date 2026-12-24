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
| **CLI** | Partial | `xcrun mcpbridge` exposes Xcode XPC services over `stdio` `MCP` alongside `xcodebuild`. |
| **TUI** | None | No native terminal UI ships; external TUI agents attach over `stdio`. |
| **Desktop GUI** | Full | Requires the Xcode GUI application open on `macOS` with Intelligence opt-in enabled. |
| **IDE** | Full | Primary Apple-platform IDE with Predictive Completion and external agent slots (`Settings > Intelligence`). |
| **Web** | None | Strictly `macOS`-local desktop tooling. |
| **Mobile** | Partial | Targets `iOS`, `iPadOS`, `watchOS`, and `visionOS` simulator/device builds. |
| **Tablet** | None | No `iPadOS` Xcode `MCP` host ships. |
| **TV** | Partial | Targets `tvOS` simulator/device builds only. |

### Hidden Flags, Environment Variables, and Wrappers

* **`xcrun mcpbridge` transport:** Translates standard JSON-RPC `stdio` `MCP` calls into Xcode's private `XPC` IPC services with zero third-party daemon required.
* **Live SwiftUI Preview rendering (`RenderPreview`):** Exposes compiled preview snapshots so external agents visually inspect layout regressions and iterate on SwiftUI code.
* **Opt-in external agent slots:** Xcode 26+ provides **Settings > Intelligence** slots for third-party agents (such as Claude Agent and Codex).
* **On-device completion:** Apple Silicon Predictive Code Completion (Xcode 16+) executes Swift and Objective-C completions locally.

---

## Core Concepts & Technical Mechanisms

`Xcode Intelligence` and `xcrun mcpbridge` (`Xcode 26.3+`) provide Apple's official proprietary `stdio` `MCP` bridge into private `Xcode` `XPC` services, giving external agents supported access to Apple-platform builds, diagnostics, and `SwiftUI` previews.

* **Official `XPC`-to-`MCP` adapter:** Translates `JSON-RPC` `stdio` `MCP` calls directly into private `Xcode` `XPC` services with zero third-party daemon.
* **Workspace & scheme access:** Queries schemes, workspace files, documentation, builds, tests, and compiler diagnostics without fragile `.xcodeproj` scraping.
* **Visual `SwiftUI` loop (`RenderPreview`):** Returns compiled preview snapshots so external agents detect layout regressions visually.
* **Opt-in external agent slots:** `Xcode 26+` exposes **Settings > Intelligence** slots for third-party agents (`Claude Agent`, `Codex`).
* **On-device completion (`Xcode 16+`):** Runs `Swift` and `Objective-C` Predictive Code Completion locally on `Apple Silicon`.
* **Local-only Apple build stack:** Runs indexing, builds, and simulators locally without mandatory third-party cloud hops.
* **Multi-device Apple target range:** Builds and tests `iOS`, `iPadOS`, `watchOS`, `visionOS`, and `tvOS` simulator targets.
* **Strict `macOS` + `Apple Silicon` boundary:** Unavailable (`0%`) on `Linux`, `Windows`, and headless `x86_64` CI hosts.
* **Closed `EULA` license boundary:** Proprietary `Swift`/`Objective-C` internals forbid code reuse or bundling into `MIT` Sharbh crates.
* **Normalized `VerificationEnvelope` integration:** Sharbh invokes `xcrun mcpbridge` strictly out-of-process on opted-in `macOS` hosts behind `Cedar` + `AgentPolicyGate`.

```mermaid
flowchart LR
    Agent["srx-agent (macOS only)"] --> Gate["Cedar Policy + AgentPolicyGate"]
    Gate --> Bridge["xcrun mcpbridge (stdio MCP)"]
    Bridge --> Xpc["Xcode Private XPC Services"]
    Xpc --> Tools["Schemes / Build / Test / Diagnostics / RenderPreview"]
    Tools --> Env["VerificationEnvelope + Diff Review"]
```

---

## Release Notes and Feature Evolution

* **`Xcode 16+` Predictive Code Completion:** Shipped on-device `Apple Silicon` `Swift`/`Objective-C` code completion.
* **`Xcode 26.3+` `xcrun mcpbridge` (verified `2026-12-20`):** Introduced official `stdio` `MCP`-to-`XPC` bridge, `RenderPreview` snapshots, and **Settings > Intelligence** agent slots.
* **Sharbh intake status:** Permanent optional `macOS`-only **`Interop`** target—zero Apple SDK linkage in cross-platform binaries.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `xcrun mcpbridge` | CLI / `MCP` | `stdio` `MCP` bridge to private `XPC` | Opt-in `macOS` `Interop` behind `Cedar` |
| `Settings > Intelligence` | Xcode GUI | Manual user opt-in for external agents | Explicit user consent required |
| `RenderPreview` | `MCP` tool | Compiled `SwiftUI` preview snapshot | Visual diff check in `VerificationEnvelope` |
| `xcodebuild` | CLI | Headless build/test runner | Companion `srx-verify` runner |
| Apple Developer `EULA` | Legal | Proprietary closed-source terms | Zero core linkage / `Linux` clean |

---

## Developer Workflow Analysis

1. **Opt in on `macOS`:** Developer opens Xcode (`26.3+`) on `Apple Silicon` and enables external access under **Settings > Intelligence**.
2. **Spawn `mcpbridge`:** Sharbh launches `xcrun mcpbridge` over `stdio` behind `Cedar` policy and `AgentPolicyGate`.
3. **Iterate with previews:** Agent queries schemes, builds, compiler diagnostics, and `RenderPreview` snapshots without scraping `.xcodeproj`.
4. **Keep cross-OS clean:** Non-Apple and `Linux` `Refinery` runners execute `cargo-nextest` and core lanes with zero Apple SDK dependency.

---

## Empirical Metrics and Benchmarks

* **Build and preview latency:** Exact `RenderPreview` snapshot timing and incremental build duration depend on project size and Apple Silicon tier (`Unmeasured` inside Sharbh CI).
* **Memory footprint:** Xcode GUI plus Swift toolchain and simulators demand `16 GB+` RAM (`32 GB+` recommended for parallel builds alongside local models).
* **Cross-platform availability:** `0%` availability on Linux and Windows hosts due to Apple EULA and macOS framework coupling.

---

## Security Posture, CVEs, and User Pain Points

* **Strict `macOS` Apple Silicon lock-in (pain point):** Requires `macOS` Sequoia or newer on Apple Silicon; unavailable on `Linux` and `x86_64` environments.
* **Proprietary `EULA` boundary:** Closed `Swift`/`Objective-C` internals forbid code reuse, redistribution, or headless reverse-engineering into Linux toolchains.
* **Interactive GUI dependency (pain point):** Demands an open Xcode window with manual user opt-in under **Settings > Intelligence**, restricting unattended CI workers.
* **Subprocess build script trust:** Triggering Xcode build phases executes arbitrary repository `Run Script` phases unless confined carefully.
* **CVEs and advisories:** Proprietary closed Apple toolchain; internal vulnerability patching tracks Apple security updates (`Undisclosed` source audit).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Only official first-party bridge into private `Xcode` `XPC` services; `RenderPreview` snapshots; Apple-signed builds & local `Apple Silicon` completion. |
| **Weaknesses** | Strict `macOS` + `Apple Silicon` lock-in (`0%` Linux/Windows); proprietary `EULA`; requires open GUI window; arbitrary `Run Script` phase risk. |
| **Opportunities** | Normalizing `xcrun mcpbridge` diagnostics and `RenderPreview` snapshots cleanly into `VerificationEnvelope` on opted-in `macOS` hosts. |
| **Threats** | Arbitrary code exec via untrusted `.xcodeproj` `Run Script` phases and broken CI portability if workflows depend on `macOS`-only `XPC`. |

### Strategic Takeaways

* **SO:** Spawn `xcrun mcpbridge` strictly on opted-in `macOS` hosts behind `Cedar` and `AgentPolicyGate`, normalizing outputs into `VerificationEnvelope` (`FF-MOB-002`).
* **WO:** Keep `Linux` and `Windows` Sharbh builds completely free of Apple SDK references.
* **ST:** Never link proprietary `macOS` `XPC` internals inside Sharbh's cross-platform `MIT` core (`ADR-0001`, `ADR-0006`).
* **WT:** Treat untrusted `.xcodeproj` `Run Script` phases as executable code requiring explicit human trust review.

---

## Competitive Positioning and TCO

| Dimension | `xcrun mcpbridge` (`Interop`) | Direct `xcodebuild` | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Proprietary Apple `EULA` | Proprietary Apple `EULA` | `MIT` core (`$0`) | Zero lock-in |
| **Idle Footprint** | `16–32 GB` Xcode + sim | CLI-only on `macOS` | `<50 MB` local `srxd` | Zero Linux tax |
| **Offline / Air-Gap** | Local `Apple Silicon` | Local `Apple Silicon` | Full `AirgapLocal` default | Local-first |
| **Cross-OS Support** | `0%` Linux / Windows | `0%` Linux / Windows | `macOS` + `Linux` + `Win` | Portable core |
| **Sharbh Status** | Optional `macOS` `Interop` | Optional `macOS` runner | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **iOS / macOS Developer** | Build & visually inspect `SwiftUI`. | `.xcodeproj` scraping is fragile. | Zero on `macOS` (`xcrun` built-in). | `mcpbridge` + `RenderPreview` gate. |
| **Cross-Platform Lead** | Keep Linux CI fast & clean. | Xcode GUI unavailable on Linux. | Zero; zero Apple deps on Linux. | Portable `srx-verify` lanes. |
| **Security Engineer** | Guard untrusted `Run Script` phases. | Builds execute arbitrary scripts. | Zero; fail-closed trust gate. | `Cedar` + `AgentPolicyGate`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue binary mimics `mcpbridge` on `PATH`. | Hardcode `/usr/bin/xcrun`. | Absolute path check in `srxd`. |
| **Tampering** | Untrusted `.xcodeproj` alters `Run Script`. | User trust review. | Committed-`HEAD` trust gate. |
| **Repudiation** | Disputed build/preview check on release. | `Xcode` log pane. | Signed `VerificationEnvelope` receipt. |
| **Information Disclosure** | Signing certs or tokens leak in build logs. | Local execution. | `srx-redact` masking on logs. |
| **Denial of Service** | Parallel simulators exhaust `16 GB` RAM. | Manual sim shutdown. | Broker lease cap on sim jobs. |
| **Elevation of Privilege** | Malicious `Run Script` phase runs host shell. | Standard user perms. | Explicit trust prompt + `Seatbelt`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Closed Xcode window drops `XPC` bridge** | Medium | High | Failed `mcpbridge` call | Connection error | Prompt relaunch or fall back to `xcodebuild`. |
| **Untrusted `Run Script` executes hostile code** | Critical | Medium | Host file/key compromise | Trust check | Require explicit approval + `Seatbelt`. |
| **`16 GB` laptop OOM with Xcode + local LLM** | High | High | Severe swap / slow build | RSS monitor | Disable local LLM during parallel builds. |
| **`Linux` CI tries Apple-only check** | Low | Medium | Failed CI step | OS check | Gate `mcpbridge` jobs to `macOS` only. |
| **`Xcode` update alters `MCP` tool shape** | Medium | Medium | Broken adapter call | Schema error | Version-check `mcpbridge` capabilities. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `iOS`, `iPadOS`, `macOS`, `watchOS`, `visionOS`, and `tvOS` developers on `Apple Silicon` Macs inside Apple-first product teams. |
| **Positioning & Messaging** | Markets `Xcode Intelligence` (`Xcode 26.3+`) and `xcrun mcpbridge` as the official first-party `stdio` `MCP` bridge into private `Xcode` `XPC` build, diagnostic, and `RenderPreview` tools. |
| **Distribution & Acquisition Channels** | Built into `macOS` Xcode releases (`developer.apple.com/xcode`) with opt-in activation under **Settings > Intelligence** and standard `xcodebuild` CLI paths. |
| **Pricing, Packaging & Monetization** | Closed-source proprietary software governed by the Apple Developer Program License Agreement and Xcode `EULA`; commercial seat pricing `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero third-party install: Apple developers enable external agent slots (`Claude Agent`, `Codex`) in Xcode GUI and invoke `/usr/bin/xcrun mcpbridge` over `stdio`. |
| **Ecosystem, Partnerships & Moats** | Exclusive access to private `Xcode` `XPC` services, `Swift`/`Objective-C` Predictive Code Completion (`Xcode 16+`), Apple-signed simulators, and `SwiftUI` `RenderPreview` snapshots. |
| **Retention, Expansion & Risks** | Deep hardware lock-in (`16–32 GB` `Apple Silicon` Macs) drives ecosystem retention, while `0%` Linux/Windows support, open-window dependency, and untrusted `Run Script` risk restrict automation. |

### Sharbh Counter-GTM Playbook

* **Optional `macOS` `MCP` bridge:** Connect `xcrun mcpbridge` as an opt-in `macOS` `Interop` adapter (`FF-MOB-002`). Route calls behind `Cedar`, `AgentPolicyGate`, and `VerificationEnvelope` normalization (`ADR-0004`, `ADR-0007`).
* **Zero-lock-in cross-OS workflow:** Run core builds, `cargo-nextest`, and agent loops through `srx-verify` and `srxd` across `Linux`, `Windows`, and `macOS` (`ADR-0002`, `ADR-0003`). Non-Apple workflows carry zero Apple SDK dependencies.
* **Explicit boundary messaging:** Keep proprietary `Swift`/`Objective-C` `XPC` internals outside Sharbh's `Apache-2.0` core (`ADR-0001`, `ADR-0006`). Non-Apple contributors pay zero platform tax while Apple targets remain optional.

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
