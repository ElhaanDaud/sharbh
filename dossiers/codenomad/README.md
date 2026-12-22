# CodeNomad

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [NeuralNomadsAI/CodeNomad](https://github.com/NeuralNomadsAI/CodeNomad)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Pure **Rust** backend (`codenomad-rs`), **Rune** GPU UI (`codenomad-rune`), **`wasm32`** Web, native **iOS/Android**, for **OpenCode**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`codenomad`** (`NeuralNomadsAI/CodeNomad`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NeuralNomadsAI/CodeNomad` | SPDX `MIT` | release `v2.0.4` | stars `2,715` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Starts `codenomad-rs` daemon and pairs remote clients; relies on `OpenCode` backend. |
| **TUI** | None | Relies on `OpenCode` for terminal UI; no native Rune TUI client exists. |
| **Desktop GUI** | Native (Rust/Rune) | Cross-platform macOS, Windows, and Linux app with zero Electron or Node.js. |
| **IDE** | Partial | Provides split diffs, history search, and sandboxed panel extensions; not a full LSP IDE. |
| **Web** | Full (`wasm32`) | Compiles the Rust/Rune UI directly to WebAssembly for browser sessions. |
| **Mobile** | Native | iOS and Android apps connect to `codenomad-rs` over HTTPS or `OpenTunnel`. |
| **Tablet** | Partial | Mobile apps scale to tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Mission playbooks:** Ships recursive sub-missions, task dependencies, event triggers, and playbooks (`delivery`, `debug`, `wayfinder`).
* **`OpenTunnel` relay pairing:** Connects mobile/remote clients to `codenomad-rs` with zero inbound firewall ports.
* **Worktree session mobility:** Moves active AI sessions together with sub-sessions cleanly between Git worktrees.
* **Transcript controls:** Live tool-call/thought filters, full-history search, mobile viewport preview, and sandboxed UI panel extensions.

---

## Core Concepts & Technical Mechanisms

CodeNomad (`NeuralNomadsAI/CodeNomad`, `2,712` stars) is an `MIT` pure-Rust multi-device control plane (`v2.0.3`) rewritten off Electron/Node.js into `codenomad-rs` and GPU-accelerated `codenomad-rune`, compiling Desktop, `wasm32` Web, and native iOS/Android from one codebase for `OpenCode`.

* **Pure-Rust rewrite (`v2`):** Replaced Electron and Node.js with `codenomad-rs` and `codenomad-rune`, keeping reported idle RAM under `50–90 MB`.
* **Single-codebase multi-target:** Compiles Desktop (macOS/Windows/Linux), `wasm32` browser, and native iOS/Android from one Rust tree.
* **Recursive Missions & playbooks:** Models sub-missions, task dependencies, event triggers, and playbooks (`delivery`, `debug`, `wayfinder`).
* **Git worktree mobility:** Creates worktrees and migrates active sessions plus sub-sessions across worktrees cleanly.
* **Remote pairing (`OpenTunnel`):** Reaches remote `codenomad-rs` daemons over direct HTTPS or `OpenTunnel` relays with zero inbound ports.
* **Live transcript filtering:** Filters tool calls and reasoning blocks in real time alongside full-history search and mobile viewport previews.
* **Sandboxed panel extensions:** Hosts isolated custom UI panels inside the workspace shell.
* **Single-engine `OpenCode` lock-in:** Deeply targets `OpenCode` instead of an engine-agnostic daemon with local `mistral.rs` and `ACP v2`.
* **Custom `Rune` UI coupling:** Ties presentation state closely to `codenomad-rune` instead of trait-separated TUI/GPU/`wasm32` renderers.
* **No TUI, TV, `Cedar`, or proof plane:** Lacks SSH TUI, TV wallboard, default-deny `Cedar` capability policies, and blind `srx-oracle` checks.

```mermaid
flowchart LR
    OC["OpenCode Backend Service"] --> RS["codenomad-rs (Pure Rust Daemon / 50-90 MB RAM)"]
    RS --> Rune["codenomad-rune (Single Codebase UI)"]
    Rune --> Desk["Desktop (macOS / Win / Linux)"]
    Rune --> Web["Web (wasm32)"]
    RS --> Tunnel["HTTPS / OpenTunnel Relay"]
    Tunnel --> Mob["Native iOS / Android"]
    Sharbh["Sharbh srxd (Engine-Agnostic + 6 Surfaces + iroh QUIC + Cedar)"] -.supersedes.-> RS
```

---

## Release Notes and Feature Evolution

* **`v2.0.3` (verified `2026-12-20`, `2,712` stars):** Major pure-Rust `v2` release pushed `2026-12-20` replacing Electron/Node.js with `codenomad-rs` and `codenomad-rune`.
* **Reported memory drop:** Upstream reports RAM under `50–90 MB` post-rewrite.
* **Mobile and web reach:** Added `wasm32` browser targets and native iOS/Android clients over `OpenTunnel`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `codenomad-rs` | Daemon | Pure-Rust `OpenCode` orchestrator | Engine-agnostic `<15 MB` `srxd` |
| `codenomad-rune` | UI engine | GPU + `wasm32` + mobile UI | Trait-separated 6-surface `srx-ui` |
| Missions / playbooks | Workflows | `delivery`, `debug`, `wayfinder` | Typed `srx-kernel` Task DAG IR |
| Worktree mobility | VCS | Moves live session + sub-sessions | `srx-vcs` CoW + `ChangeId` mobility |
| `OpenTunnel` | Remote | Relay pairing (zero inbound ports) | Direct `iroh` QUIC P2P (`srx-net`) |
| Sandboxed panel ext | Plugins | Isolated UI panels | `WASI 0.3` + `Cedar`-gated extensions |

---

## Developer Workflow Analysis

1. **Daemon start:** Developer runs `codenomad-rs` alongside `OpenCode` on a laptop or remote host.
2. **Launch Mission:** User runs a `delivery`, `debug`, or `wayfinder` playbook with recursive sub-missions across Git worktrees.
3. **Cross-device steer:** Developer follows filtered transcripts and split diffs from Desktop, `wasm32` Web, or iOS/Android via `OpenTunnel`.
4. **Sharbh upgrade:** Engine-agnostic `srxd` adds native local `mistral.rs` and `ACP v2`, expands parity to SSH TUI and TV, syncs directly over `iroh` QUIC + `loro` CRDTs, and guards executions with `Cedar` + blind `srx-oracle` checks (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,712` GitHub stars on `NeuralNomadsAI/CodeNomad`, release `v2.0.3`, pushed `2026-12-20`, SPDX `MIT`.
* **Reported RAM footprint:** Upstream reports `50–90 MB` RAM for `codenomad-rs` + `codenomad-rune`; independent Sharbh benchmark remains `Unmeasured`.
* **`OpenTunnel` relay latency:** End-to-end mobile round-trip time remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Pure-Rust memory safety gain:** Dropping Electron and Node.js shrinks supply-chain and Chromium attack surface materially.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `NeuralNomadsAI/CodeNomad` `v2.0.3` as of `2026-12-20`.
* **Relay metadata dependency (pain point):** `OpenTunnel` introduces a relay dependency compared with direct NAT-traversed `iroh` QUIC peer paths.
* **Single-engine risk (pain point):** Coupling product workflows strictly to `OpenCode` limits multi-provider and local-model independence.
* **No `Cedar` or oracle gate (pain point):** Playbooks and panel extensions lack typed capability policies and blind verification proofs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validates pure-Rust + GPU/`wasm32`/mobile single-codebase rewrite (`2,712` stars, `v2.0.3`, `MIT`); reported `50–90 MB` RAM; recursive Missions/playbooks; session-to-worktree moves; live transcript filters. |
| **Weaknesses** | Locked strictly to `OpenCode`; omits SSH TUI and TV surfaces; coupled to bespoke `codenomad-rune`; relay-first `OpenTunnel`; lacks `Cedar` policies and blind `srx-oracle` verification. |
| **Opportunities** | Adopting session-to-worktree mobility and recursive Mission DAGs inside engine-agnostic `srxd` with direct `iroh` P2P and full six-surface reach. |
| **Threats** | Upstream `OpenCode` breaking changes; maintenance burden of a custom cross-platform GPU UI engine (`codenomad-rune`). |

### Strategic Takeaways

* **SO:** Support moving active agent sessions and sub-sessions cleanly between `srx-vcs` CoW worktrees inside `srxd`.
* **WO:** Keep UI renderers strictly trait-separated so SSH `Ratatui` TUI, `gpui` Desktop, `wasm32` Web, Mobile, Tablet, and TV share one state model.
* **ST:** Replace relay-first `OpenTunnel` pairing with direct NAT-traversed `iroh` QUIC P2P and `loro` CRDT offline sync (`ADR-0006`).
* **WT:** Never hard-couple a core ADE product to one external coding agent backend service.

---

## Competitive Positioning and TCO

| Dimension | `CodeNomad` (`v2.0.3`) | `OpenChamber` (`v2.11.0`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | `50–90 MB` (reported Rust) | Electron + Node + Capacitor | `<15 MB` `srxd` + native UI | Minimal base RSS |
| **Offline / Air-Gap** | Local `OpenCode` + HTTPS | Local `OpenCode` | Full `AirgapLocal` + `loro` CRDT | Zero relay required |
| **Agent Backend** | `OpenCode` only | `OpenCode` SDK only | Native + `mistral.rs` + `ACP v2` | Engine-agnostic |
| **Surfaces** | Desktop, `wasm32`, Mobile | Desktop, Web, VS Code, Mobile | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Efficiency Fan** | Control parallel agents at `<100 MB` RAM everywhere. | Missing SSH TUI, TV, and non-`OpenCode` engines. | Low; standard Git worktrees. | Engine-agnostic `<15 MB` `srxd`. |
| **Workflow Builder** | Run recursive `debug`/`delivery` playbooks. | No blind `srx-oracle` or `Cedar` checks. | Low; playbooks map to DAG IR. | Typed `srx-kernel` DAGs + proofs. |
| **Mobile Reviewer** | Steer remote sessions with zero firewall ports. | `OpenTunnel` relay dependency. | Zero; passkey pairing UX. | Direct `iroh` QUIC + CRDT sync. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue client impersonates paired mobile device. | HTTPS / `OpenTunnel` pairing. | Hardware passkey + pinned `iroh` peer IDs. |
| **Tampering** | Panel extension modifies host workspace state. | Sandboxed panel extensions. | `WASI 0.3` + `Cedar` capability gates. |
| **Repudiation** | Disputed recursive sub-mission edit. | Full transcript search logs. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Relay sees connection timing or unencrypted metadata. | Encrypted HTTPS tunnel transit. | Direct `iroh` P2P avoids central relay hops. |
| **Denial of Service** | Recursive sub-missions exhaust tokens/RAM. | Playbook task structure. | Hard DAG depth + `srx-llm` 5-breaker caps. |
| **Elevation of Privilege** | Underlying `OpenCode` tool runs unsandboxed. | Upstream CLI policy only. | `srx-sandbox` + `Cedar` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`OpenCode` backend API breaks** | High | Medium | Full client outage | IPC error | Engine-agnostic `srxd` + `ACP v2` core. |
| **`OpenTunnel` relay unavailable** | Medium | Medium | Mobile pairing disconnects | Timeout error | Direct `iroh` QUIC NAT traversal. |
| **Recursive playbook loops infinitely** | Medium | Medium | High API spend | Depth/budget alert | Hard DAG retry + spend breaker. |
| **Custom `Rune` renderer platform bug** | Low | Medium | Visual glitch on one OS | Bug report | Trait-separated UI backends. |
| **No SSH TUI on headless server** | Low | High | Remote operator blocked | Surface gap | First-class `Ratatui` `srx-tui`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and small `OpenCode` teams who want a cross-device Rust GUI (`<100 MB` RAM) across Desktop, Web, and Mobile. |
| **Positioning & Messaging** | Frames `CodeNomad` `v2.0.4` as a pure-Rust `OpenCode` control plane (`codenomad-rs` plus `codenomad-rune`) free of Electron bloat. |
| **Distribution & Acquisition Channels** | Distributes open-source `MIT` releases on GitHub (`NeuralNomadsAI/CodeNomad`, `2,715` stars), `wasm32` web bundles, and native iOS/Android binaries. |
| **Pricing, Packaging & Monetization** | Ships `100%` free under `MIT` (`$0` software cost); commercial monetization or hosted relay pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure self-serve developer adoption: install `codenomad-rs` over an active `OpenCode` daemon, run playbooks, and pair mobile via `OpenTunnel`. |
| **Ecosystem, Partnerships & Moats** | Relies tightly on `OpenCode` momentum and a single-codebase `codenomad-rune` engine, creating lock-in to one agent backend. |
| **Retention, Expansion & Risks** | Retains users via worktree session mobility and `delivery`/`debug`/`wayfinder` playbooks, but risks `OpenCode` churn and missing SSH TUI/TV. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target `CodeNomad` users blocked by `OpenCode`-only lock-in, missing headless SSH TUI/TV surfaces, or `OpenTunnel` relay dependencies.
* **Migration & proof-of-value:** Offer a side-by-side `<15 MB` `srxd` install (`ADR-0001`) migrating `OpenCode` workflows into `srx-kernel` DAGs, `srx-vcs` CoW worktrees, and direct `iroh` QUIC sync (`ADR-0006`).
* **Counter-messaging:** Why wrap one agent backend in a custom relay UI when `MIT` pure-Rust Sharbh runs any model across all six surfaces with `Cedar` and blind `srx-oracle` proofs?

---

## How Sharbh Surpasses or Uses This

### What Makes CodeNomad Effective Today

* Proves a pure-Rust + GPU/`wasm32`/mobile rewrite cuts idle RAM under `50–90 MB` and speeds long transcript scrolling (`2,712` stars, `v2.0.3`).
* Delivers Desktop, `wasm32` Web, and native iOS/Android from one `MIT` Rust codebase.
* Adds recursive Missions/playbooks (`delivery`, `debug`, `wayfinder`), session-to-worktree mobility, and live transcript filters.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Engine-agnostic `srxd` core:** Runs native local models (`mistral.rs`), `ACP v2` providers, and tools inside `<15 MB` base RSS with zero `OpenCode` lock-in (`ADR-0001`).
* **Full six-surface parity:** `srx-ui` covers CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV from one typed state model.
* **Direct `iroh` P2P, CRDT, and blind proofs:** `srx-net` and `srx-store` deliver NAT-traversed E2E sync (`ADR-0006`) paired with CoW worktrees, `ChangeId` stacked diffs, `Cedar` policies, and blind `srx-oracle` proofs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Tight product dependency on one external coding agent service (`OpenCode`).
* Missing SSH TUI and TV surfaces inside a single-codebase Rust architecture.
* Relay-first remote pairing lacking native offline CRDT sync and blind oracle gates.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from CodeNomad.

---

## Primary Sources

* [NeuralNomadsAI/CodeNomad GitHub repository](https://github.com/NeuralNomadsAI/CodeNomad)
* [CodeNomad Releases (`v2.0.3`)](https://github.com/NeuralNomadsAI/CodeNomad/releases)
* [OpenCode Ecosystem](https://opencode.ai/)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
