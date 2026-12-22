# Paseo

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [getpaseo/paseo](https://github.com/getpaseo/paseo) (npm `@getpaseo/cli`, Docker `ghcr.io/getpaseo/paseo`)
* **Access & License:** Open-source, **Apache-2.0** *(relicensed from `AGPL-3.0` upstream; GitHub SPDX reports `NOASSERTION`; clean-room boundary applies)*
* **Language / Stack:** **TypeScript** daemon (`packages/server`), **Electron** desktop, **Web**, **Expo/React Native** mobile, **CLI**, local STT/TTS (`Parakeet`, `Kokoro`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`paseo`** (`getpaseo/paseo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getpaseo/paseo` | SPDX `NOASSERTION` | release `v0.22.2` | stars `28,546` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@getpaseo/cli` starts the daemon and controls parallel sessions from the terminal. |
| **TUI** | None | Relies on CLI commands and external agent terminals; no standalone multiplexer TUI. |
| **Desktop GUI** | Native (Electron) | Combines editor view, terminal mux, file tree, Git diffs, PR views, and built-in browser. |
| **IDE** | Partial | Bundles a desktop code view and file tree without a native Rust AST/`SCIP` index. |
| **Web** | Full | Browser client attaches to local or Docker-hosted daemon over WebSocket (`port 6767`). |
| **Mobile** | Native (Expo) | iOS and Android apps monitor tasks, approve steps, and review diffs remotely. |
| **Tablet** | Partial | Mobile app adapts to tablet screens; no dedicated multi-pane tablet shell. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Docker hosting:** Publishes `ghcr.io/getpaseo/paseo` protected by static `PASEO_PASSWORD` environment variable.
* **Agent-to-agent orchestration:** Exposes primitives allowing one agent to spawn another, split work, pass messages, and aggregate results.
* **Local-first voice pipeline:** Runs on-device STT (`Parakeet`) and TTS (`Kokoro`) with optional cloud voice providers.
* **Harness-agnostic roster:** Runs `Claude Code`, `Codex`, `GitHub Copilot`, `OpenCode`, `Pi`, `Antigravity`, and `30+` agents via `ACP` or CLI wrappers.

---

## Core Concepts & Technical Mechanisms

Paseo (`getpaseo/paseo`, `28,470` stars) is a zero-telemetry, self-hosted TypeScript multi-agent cockpit spanning CLI, Electron desktop, Web, Expo mobile, and Docker. It supports `30+` coding agents via `ACP`/wrappers, agent-to-agent spawning, and local `Parakeet`/`Kokoro` voice control.

* **Self-hosted local daemon (`packages/server`):** Runs locally or in Docker (`port 6767`) with zero forced login or telemetry.
* **Multi-client WebSocket sync:** Connects Desktop, Web, iOS, Android, and `@getpaseo/cli` to shared daemon state with optional `MCP` hooks.
* **Harness-agnostic `30+` agent support:** Drives `Claude Code`, `Codex`, `GitHub Copilot`, `OpenCode`, `Pi`, `Antigravity`, and others via `ACP` or wrappers.
* **Agent-to-agent primitives:** Lets running agents launch child agents, split tasks, exchange messages, and aggregate results.
* **Local-first bidirectional voice:** Pairs on-device `Parakeet` STT and `Kokoro` TTS with optional cloud voice APIs.
* **Docker deployment (`ghcr.io/getpaseo/paseo`):** Supports headless server hosting gated by `PASEO_PASSWORD`.
* **Heavy multi-runtime footprint:** Node.js daemon, Electron desktop, and Expo/React Native mobile duplicate state and inflate idle RAM.
* **Static password exposure:** Remote Docker mode relies on `PASEO_PASSWORD` over HTTP/WS rather than E2E-encrypted P2P device keys.
* **Historical `AGPL-3.0` churn:** Relicensing history (`NOASSERTION` in SPDX classifier) requires strict clean-room hygiene.
* **No sandbox or proof plane:** Delegates to third-party CLIs without default-deny `Cedar` policies, CoW worktrees, or blind `srx-oracle` checks.

```mermaid
flowchart LR
    Srv["packages/server (TypeScript Daemon / port 6767 / PASEO_PASSWORD)"] --> Agents["30+ Agents (ACP / Wrappers + Agent-to-Agent Spawn)"]
    Srv --> Voice["Local Voice (Parakeet STT + Kokoro TTS)"]
    Srv --> Desk["Electron Desktop (packages/desktop)"]
    Srv --> Web["Web Client (WebSocket)"]
    Srv --> Mob["Expo / React Native (iOS + Android)"]
    Sharbh["Sharbh srxd (Single Rust Binary + iroh QUIC + srx-voice + Cedar)"] -.supersedes.-> Srv
```

---

## Release Notes and Feature Evolution

* **`v0.22.1` (verified `2026-12-20`, `28,470` stars):** Active release pushed `2026-12-20` with `30+` agent support, `Parakeet`/`Kokoro` voice, and Expo mobile clients.
* **License note:** Upstream notes `Apache-2.0` after relicensing from `AGPL-3.0`; GitHub SPDX API flags `NOASSERTION`.
* **Distribution channels:** Ships via `@getpaseo/cli` (`npm`) and `ghcr.io/getpaseo/paseo` (Docker).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `packages/server` (`6767`) | Daemon | TypeScript WebSocket daemon | `<15 MB` pure-Rust `srxd` |
| `PASEO_PASSWORD` | Auth | Static env var for Docker/remote | Passkeys + `iroh` QUIC (`srx-net`) |
| `30+` `ACP` / CLI wrappers | Agents | Harness-agnostic multi-agent hub | Native `srx-agent` + optional `ACP v2` |
| Agent-to-agent spawn | Orchestration | Programmatic child launch/message | Typed `srx-kernel` DAG + budgets |
| `Parakeet` + `Kokoro` | Voice | On-device STT + TTS | Pure-Rust `srx-voice` trait seams |
| `@getpaseo/cli` / Docker | Packaging | `npm` + `ghcr.io/getpaseo/paseo` | Single static binary + OCI option |

---

## Developer Workflow Analysis

1. **Start daemon:** Developer runs `@getpaseo/cli` locally or deploys `ghcr.io/getpaseo/paseo` with `PASEO_PASSWORD`.
2. **Attach clients:** Desktop (Electron), Web, and Expo iOS/Android apps connect to port `6767` over WebSocket.
3. **Voice & multi-agent control:** Developer speaks commands via local `Parakeet`/`Kokoro` voice while agents spawn sub-agents across `30+` providers.
4. **Sharbh upgrade:** One pure-Rust `srxd` binary replaces Node.js, Electron, and Expo, eliminates `PASEO_PASSWORD` with `iroh` QUIC + passkeys, integrates `srx-voice` with policy gates, and enforces CoW worktrees + `Cedar` + `srx-oracle` (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `28,470` GitHub stars on `getpaseo/paseo`, release `v0.22.1`, pushed `2026-12-20`, SPDX `NOASSERTION` (`Apache-2.0` noted upstream).
* **Agent breadth:** `30+` supported agents via `ACP` or CLI wrappers.
* **Multi-runtime RSS:** Combined Node.js daemon, Electron, and local voice model RAM remains `Unmeasured`.
* **Voice round-trip latency:** `Parakeet` STT + `Kokoro` TTS latency on workstation hardware remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Zero-telemetry posture:** Local self-hosted design with zero forced accounts protects prompt privacy.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `getpaseo/paseo` `v0.22.1` as of `2026-12-20`.
* **Static password port risk (pain point):** Exposing port `6767` behind `PASEO_PASSWORD` risks weak secrets and replay compared with E2E P2P device identity.
* **Historical license churn (pain point):** `AGPL-3.0` -> `Apache-2.0` transition (`NOASSERTION` SPDX) demands strict clean-room hygiene.
* **No sandbox or proof core (pain point):** Spawning `30+` external CLIs agent-to-agent without `Cedar` budgets or CoW worktrees widens blast radius rapidly.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`28,470` stars, `v0.22.1`); harness-agnostic (`30+` agents via `ACP`/wrappers); agent-to-agent spawning; local `Parakeet`/`Kokoro` voice; zero telemetry; Desktop/Web/Mobile/CLI reach. |
| **Weaknesses** | Heavy Node.js + Electron + Expo stack; static `PASEO_PASSWORD` HTTP/WS auth; `NOASSERTION` SPDX after `AGPL-3.0` relicensing; no TUI, TV, `Cedar` policies, CoW worktrees, or `srx-oracle` proofs. |
| **Opportunities** | Delivering on-device STT/TTS voice and harness-agnostic `ACP v2` orchestration inside one `<15 MB` `MIT` Rust daemon with zero inbound ports. |
| **Threats** | Runaway agent-to-agent spawn loops burning quota without typed DAG budgets; license-audit friction over relicensing history. |

### Strategic Takeaways

* **SO:** Integrate on-device STT/TTS behind `srx-voice` trait seams with sub-frame push-to-talk latency and policy gates.
* **WO:** Replace `PASEO_PASSWORD` port exposure with E2E `iroh` QUIC relays and passkey auth (`srx-net`, `ADR-0006`).
* **ST:** Cap agent-to-agent spawning with `srx-kernel` DAG budgets, CoW worktrees, and tighten-only `Cedar` envelopes.
* **WT:** Maintain strict clean-room separation from any repo showing `AGPL-3.0` relicensing history or `NOASSERTION` SPDX metadata.

---

## Competitive Positioning and TCO

| Dimension | `Paseo` (`v0.22.1`) | `OpenChamber` (`v2.11.0`) | `Sharbh` (`srxd` + `srx-voice`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`NOASSERTION`) | `MIT` (`$0`) | `MIT` core (`$0`) | Audited permissive |
| **Idle Footprint** | Node + Electron + Expo | Electron + Node + Capacitor | `<15 MB` `srxd` + native UI | Minimal local RSS |
| **Offline / Air-Gap** | Local daemon + voice | Local `OpenCode` | Full `AirgapLocal` default | Zero cloud needed |
| **Remote Auth** | `PASEO_PASSWORD` (port `6767`) | UI password + passkey | `iroh` QUIC + passkey | Zero inbound ports |
| **Surfaces** | CLI, Desktop, Web, Mobile | Desktop, Web, VS Code, Mobile | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Hands-Free Developer** | Steer parallel agents with local voice offline. | Heavy Node/Electron/Expo RAM overhead. | Low; open STT/TTS models. | Pure-Rust `srx-voice` + `srxd`. |
| **Multi-Vendor Lead** | Coordinate `30+` `ACP` CLIs from one cockpit. | Static password port + zero `Cedar` caps. | Low; standard `ACP` protocol. | `ACP v2` + `srx-kernel` DAGs. |
| **Compliance Officer** | Verify clean SPDX licenses in production stacks. | `NOASSERTION` / past `AGPL-3.0` history. | Zero; clean-room `MIT` core. | Audited `MIT` + `cargo-deny`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Attacker brute-forces `PASEO_PASSWORD` on port `6767`. | User-supplied password env var. | Zero-port `iroh` QUIC + hardware passkeys. |
| **Tampering** | Child agent alters sibling worktree unchecked. | Separate CLI processes only. | CoW worktrees + `srx-sandbox` boundaries. |
| **Repudiation** | Disputed agent-to-agent spawn action. | Daemon session logs. | Signed `DSSE` records in `srx-audit.db`. |
| **Information Disclosure** | Voice transcript stores spoken secrets in RAM/disk. | Local STT/TTS option. | Pre-write `srx-redact` + ephemeral audio buffers. |
| **Denial of Service** | Recursive agent spawning exhausts host/API quota. | Manual CLI/UI stop. | Hard `srx-kernel` depth + `srx-llm` 5-breaker caps. |
| **Elevation of Privilege** | Spoken command triggers destructive unsandboxed op. | Standard CLI prompts. | Require explicit `Cedar` grant for risky voice ops. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Recursive agent-to-agent spawn storm** | High | Medium | Host CPU/RAM & token exhaustion | Depth/spend alarm | Hard DAG depth + `srx-llm` budget cap. |
| **`PASEO_PASSWORD` weak or exposed** | Critical | Medium | Full remote daemon takeover | Security audit | Remove static password ports; use `iroh`. |
| **Voice STT mishears destructive command** | High | Medium | Wrong file or branch modified | Confirmation prompt | Require visual confirm + `Cedar` gate on writes. |
| **Electron + Expo protocol mismatch** | Medium | Medium | Mobile client disconnects | Version check | Shared `srx-proto` contract across OSes. |
| **License audit flags `NOASSERTION` SPDX** | High | Low | Legal blocker | CI SPDX gate | Strict clean-room study only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual engineers and remote leads who run `30+` agents across CLI, Electron, Web, and Expo mobile. Enterprise buyers hesitate over `AGPL-3.0` relicense history (`NOASSERTION` SPDX) and static `PASEO_PASSWORD` auth. |
| **Positioning & Messaging** | Positions as a zero-telemetry, self-hosted TypeScript multi-agent cockpit with local `Parakeet` STT and `Kokoro` TTS voice control. Messages account-free operation across `Claude Code`, `Codex`, `OpenCode`, `Pi`, and `Antigravity` via `ACP`. |
| **Distribution & Acquisition Channels** | Grows bottom-up via GitHub (`28,546` stars at `v0.22.2`), `paseo.sh`, npm (`@getpaseo/cli`), and Docker (`ghcr.io/getpaseo/paseo`). Viral demos highlight remote Expo diff reviews and agent-to-agent task spawns. |
| **Pricing, Packaging & Monetization** | Distributes free open-source packages (`Apache-2.0` noted upstream) with zero forced accounts and `BYOK` or local voice models. Commercial enterprise tiers, support plans, and revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve developer install: start `@getpaseo/cli` or Docker with `PASEO_PASSWORD`, then attach Desktop, Web, and Expo clients. Teams expand organically through shared mobile approvals and voice workflows. |
| **Ecosystem, Partnerships & Moats** | Supports `30+` external agents via `ACP`, CLI wrappers, and optional `MCP` hooks without model lock-in. Moat rests on multi-surface Expo and Electron reach rather than sandbox or compiler IP. |
| **Retention, Expansion & Risks** | Low switch friction keeps retention tied to cross-device convenience. Key risks include `NOASSERTION` SPDX legal blocks, exposed `port 6767` passwords, and unbudgeted recursive spawn loops. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target Paseo teams hit by Electron plus Expo RAM overhead (`Unmeasured` RSS), `NOASSERTION` SPDX audit blocks, or `PASEO_PASSWORD` port `6767` security gaps.
* **Migration & proof-of-value motion:** Replace Node.js, Electron, and Expo with one `<15 MB` `srxd` binary (`ADR-0001`). Preserve `ACP v2` and `srx-voice`, and swap `PASEO_PASSWORD` for `srx-net` `iroh` QUIC relays (`ADR-0006`) plus `srx-kernel` budgets and `Cedar`.
* **Counter-messaging:** Keep your zero-telemetry, voice-steered multi-agent cockpit without Node.js bloat or static password ports. Move to one clean-room `MIT` Rust daemon with `srx-oracle` proofs and zero `AGPL-3.0` SPDX ambiguity.

---

## How Sharbh Surpasses or Uses This

### What Makes Paseo Effective Today

* Validated huge demand (`28,470` stars, `v0.22.1`) for a zero-telemetry, self-hosted daemon across Desktop, Web, Mobile, and CLI.
* Ships local-first bidirectional voice (`Parakeet` STT, `Kokoro` TTS) and `30+` agent support via `ACP`/wrappers.
* Exposes programmatic agent-to-agent orchestration and fast Docker hosting.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single pure-Rust stack (`srxd`):** Replaces Node.js, Electron, and Expo with `<15 MB` base RSS across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0001`).
* **Built-in E2E P2P transport (`srx-net`):** Eliminates `PASEO_PASSWORD` port exposure via `iroh` QUIC relays, passkeys, and zero inbound ports (`ADR-0006`).
* **Native voice, CoW worktrees, and proofs:** Pairs `srx-voice` behind trait seams with `srx-vcs`, `srx-kernel` Task DAG IR, `Cedar` policies, and blind `srx-oracle` checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Duplicated Node.js, Electron, and React Native runtimes for one daemon product.
* Static password environment variables guarding exposed WebSocket ports.
* Unmanaged external CLIs lacking capability sandboxes or proof checks.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Paseo.

---

## Primary Sources

* [getpaseo/paseo GitHub repository](https://github.com/getpaseo/paseo)
* [Paseo Releases (`v0.22.1`)](https://github.com/getpaseo/paseo/releases)
* [Paseo Website](https://paseo.sh/)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
