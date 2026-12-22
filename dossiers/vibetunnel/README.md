# VibeTunnel

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [amantus-ai/vibetunnel](https://github.com/amantus-ai/vibetunnel)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Native **macOS** menu-bar app (Apple Silicon), **Node.js** (22–24) HTTP/WebSocket PTY proxy, **`vt`** CLI wrapper
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`vibetunnel`** (`amantus-ai/vibetunnel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `amantus-ai/vibetunnel` | SPDX `MIT` | release `v1.0.0-beta.18` | stars `4,709` | pushed `2026-08-05` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships the `vt` wrapper (`/usr/local/bin/vt`, `vt title "..."`) forwarding local shells into the browser proxy. |
| **TUI** | None | No standalone terminal multiplexer or SSH TUI client exists. |
| **Desktop GUI** | Native (macOS menu bar) | Tray control center for Apple Silicon Macs; Intel and headless Linux use `npm`. |
| **IDE** | None | No integrated code editor, AST index, or LSP client exists. |
| **Web** | Full | Streams local PTY output and keyboard input into desktop or mobile browsers over HTTP/WebSocket. |
| **Mobile** | Web-only | Reached via mobile web browsers; no native iOS or Android app. |
| **Tablet** | Web-only | Responsive browser pages only; no dedicated tablet workspace. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels:** Distributed via `brew install --cask vibetunnel` on Apple Silicon Macs and `npm install -g vibetunnel` on Linux or Intel Macs.
* **Dynamic title updates:** `vt title "..."` lets agents push live status labels (such as current PR or CI task) into the session list.
* **Git follow mode:** Tracks active repository branch and context shifts inside browser tabs automatically.
* **External remote tunnels:** Pairs with `Tailscale` or `ngrok` for off-LAN mobile reach rather than built-in E2E P2P transport.

---

## Core Concepts & Technical Mechanisms

VibeTunnel (`amantus-ai/vibetunnel`) is an `MIT` terminal-to-browser proxy (`4,710` stars) that turns local shell sessions into browser-accessible terminals using the `vt` wrapper, a Node.js (22–24) server, and an Apple Silicon macOS menu-bar app.

* **Zero-config `vt` wrapper:** Runs inside an existing local shell, keeping aliases, environment variables, and active agent processes intact.
* **HTTP and WebSocket PTY proxy:** Streams live terminal output and keyboard events from host PTYs into any desktop or mobile browser.
* **Session title control (`vt title`):** Lets running coding agents update human-readable task titles inside the web switcher dynamically.
* **Git follow mode:** Tracks active branch and repository shifts automatically as developers move across checkouts.
* **Agent status badges:** Detects active AI CLI tools and displays live runtime indicators inside the web dashboard.
* **Apple Silicon menu-bar app:** Manages server lifecycle and installs `/usr/local/bin/vt` cleanly on macOS.
* **External tunnel hooks:** Relies on `Tailscale` or `ngrok` to expose local sessions safely across mobile or remote networks.
* **Node.js 22–24 runtime requirement:** Headless Linux and Intel Mac setups depend on Node.js packages, raising RSS and dependency churn.
* **macOS-first desktop skew:** Native tray ergonomics target Apple Silicon only; Linux and Windows lack native desktop integration.
* **Raw unrestricted PTY relay:** Forwards shell input directly with zero `Cedar` capability gates, diffs, worktrees, or blind proofs.

```mermaid
flowchart LR
    Shell["Local Shell (vt wrapper + vt title)"] --> Proxy["Node.js 22-24 PTY Server (HTTP / WebSocket)"]
    Tray["macOS Menu-Bar App (Apple Silicon)"] --> Proxy
    Proxy --> Tunnel["Tailscale / ngrok (External Tunnel)"]
    Tunnel --> Browser["Desktop / Mobile Web Browser"]
    Sharbh["Sharbh srxd (srx-pty + iroh QUIC P2P + Cedar)"] -.supersedes.-> Proxy
```

---

## Release Notes and Feature Evolution

* **`v1.0.0-beta.18` (verified `2026-12-20`, `4,710` stars):** Active beta `MIT` release with `vt`, Git follow mode, `vt title`, Node.js server, and Apple Silicon menu-bar app.
* **Release cadence:** Last pushed `2026-08-05` (`~4.5` months prior to `2026-12-20`).
* **Distribution:** Ships via Homebrew cask, global `npm` package, and `vibetunnel.sh`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `vt` shell wrapper | CLI | Proxies current shell to browser | Native `srx-pty` inside `srxd` |
| `vt title "..."` | CLI | Updates active session status title | Typed `OSC 7501` / `srxd` task label |
| Git follow mode | Web UI | Mirrors active branch in session view | Live `srx-vcs` `ChangeId` header |
| Node.js 22–24 server | Runtime | HTTP/WebSocket PTY relay | Single `<15 MB` pure-Rust `srxd` |
| `Tailscale` / `ngrok` | Remote | External mesh or public tunnel | Built-in `iroh` QUIC P2P (`srx-net`) |
| `brew` / `npm -g` | Install | Separate tray app + Node package | One static binary on all OSes |

---

## Developer Workflow Analysis

1. **Install and start:** Developer installs `vibetunnel` via Homebrew cask (Apple Silicon) or `npm install -g vibetunnel` (headless/Linux).
2. **Wrap shell:** Developer runs `vt` in a local terminal and invokes `vt title "..."` from agent scripts so sessions stay distinguishable.
3. **Remote check-in:** Developer pairs `Tailscale` or `ngrok` and monitors or types into live sessions from a desktop or mobile browser.
4. **Sharbh upgrade:** `srxd` exposes persistent `srx-pty` sessions, structured Task DAGs, `ChangeId` diffs, and passkey-protected `Cedar` approvals natively over `iroh` QUIC with zero Node.js or external tunnel setup (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4,710` GitHub stars on `amantus-ai/vibetunnel`, release `v1.0.0-beta.18`, pushed `2026-08-05`, SPDX `MIT`.
* **Runtime footprint:** Exact combined idle RSS of the Node.js 22–24 server and macOS menu-bar app remains `Unmeasured`.
* **Browser stream latency:** Keystroke-to-echo p95 latency over `Tailscale` or `ngrok` remains `Unmeasured`.
* **Concurrent session ceiling:** Tested browser-proxied PTY limit per host remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **High remote blast radius:** Exposing raw shell input to a web proxy gives remote callers full ambient user rights without capability policies.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `amantus-ai/vibetunnel` `v1.0.0-beta.18` as of `2026-12-20`.
* **Third-party tunnel reliance (pain point):** Secure off-LAN access forces users to install and configure `Tailscale` or `ngrok` separately.
* **Node.js version churn (pain point):** Headless hosts must track Node.js 22–24 runtimes and global `npm` updates.
* **Terminal-only blind spot (pain point):** Mobile browsers get raw keystroke terminals instead of structured diffs, DAG status, or scoped approval buttons.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple `vt` onboarding (`4,710` stars, `MIT`); preserves local shell aliases and processes; `vt title` and Git follow mode clarify multi-session tracking; clean macOS tray UX. |
| **Weaknesses** | Node.js 22–24 dependency; Apple Silicon-skewed desktop app; relies on `Tailscale`/`ngrok` for remote reach; raw unrestricted PTY proxy with zero diffs, worktrees, or `Cedar` gates; no native mobile app. |
| **Opportunities** | Delivering zero-tunnel E2E remote terminal plus structured diff/approval control across all six surfaces from one `<15 MB` Rust binary. |
| **Threats** | Misconfigured `ngrok` tunnels exposing live developer shells to the public internet; native ADEs adding built-in encrypted mobile pairing. |

### Strategic Takeaways

* **SO:** Support dynamic agent task titles (`OSC 7501`) and live `ChangeId` branch tracking natively inside `srx-ui` session lists.
* **WO:** Replace Node.js and external tunnels with one pure-Rust `srxd` daemon and built-in `iroh` QUIC relays (`srx-net`, `ADR-0006`).
* **ST:** Require passkey authentication and capability-scoped `Cedar` policies before accepting any remote input.
* **WT:** Never expose a raw unrestricted PTY over a third-party public tunnel URL by default.

---

## Competitive Positioning and TCO

| Dimension | `VibeTunnel` (`v1.0.0-beta.18`) | `Canario` / `cmux` | `Sharbh` (`srxd` + `srx-net`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`) | Mixed | `MIT` core (`$0`) | Pure permissive stack |
| **Runtime Deps** | Node.js 22–24 + tray app | Platform-specific | Single `<15 MB` Rust binary | Zero external runtime |
| **Remote Transport** | External `Tailscale` / `ngrok` | Custom / VPN | Built-in `iroh` QUIC P2P | Zero tunnel setup |
| **Authorization** | Raw shell relay | Varies | Passkey + `Cedar` policies | Fail-closed default |
| **Surfaces** | CLI wrapper + macOS tray + Web | Desktop / CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **On-the-Go Developer** | Check running agent sessions from a phone browser. | Needs `Tailscale`/`ngrok` and raw shell typing. | Low; standalone `vt` wrapper. | Native Mobile + `iroh` P2P approvals. |
| **Linux / Windows Dev** | Stream local PTYs without macOS-only apps. | Node.js 22–24 overhead and no tray UX. | Low; standard shell workflows. | Cross-OS `<15 MB` Rust binary. |
| **Security Engineer** | Stop public tunnels from exposing dev shells. | Raw WebSocket shell lacks capability gates. | Zero; fail-closed pairing. | Passkey + `Cedar` per-action policy. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Attacker guesses or steals public `ngrok` tunnel URL. | Relies on user tunnel auth. | Built-in passkey + `iroh` peer identity pinning. |
| **Tampering** | Compromised `npm` package modifies PTY proxy. | `MIT` open-source visibility. | Zero-Node single signed Rust binary (`srxd`). |
| **Repudiation** | Disputed shell command sent from remote browser. | Raw terminal scrollback only. | Log remote actions and approvals in `srx-audit.db`. |
| **Information Disclosure** | Browser cache or logs retain sensitive terminal output. | Encrypted tunnel when configured. | E2E `iroh` QUIC + optional `srx-redact` display filter. |
| **Denial of Service** | Flood of WebSocket frames stalls Node.js proxy. | Single-host LAN/tunnel limits. | Bounded ring buffers and per-peer rate limits. |
| **Elevation of Privilege** | Remote viewer executes arbitrary shell commands. | Full ambient shell privileges. | Capability-scoped `Cedar` gates on remote actions. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Public tunnel accidentally exposed unauth** | Critical | Medium | Full shell takeover | Security audit | Default to E2E `iroh` peer-key pairing only. |
| **Node.js upgrade breaks native PTY addon** | Medium | Medium | `vt` proxy fails to boot | Startup crash | Pure-Rust `srx-pty` removes native addon churn. |
| **Beta push stalls (`2026-08-05`)** | Low | Medium | Unfixed browser/OS bugs | Stale release | Active pure-Rust `srxd` maintenance. |
| **Mobile keyboard breaks raw TUI input** | Low | High | Unusable phone control | UX friction | Structured approvals + diffs instead of raw typing. |
| **Host reboot drops wrapped sessions** | Medium | Medium | Lost agent status and titles | Disconnect alert | Durable `srxd` state and reconnect replay. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo developers and Apple Silicon Mac users who monitor local shells and agent runs from desktop or mobile browsers via `vt`. |
| **Positioning & Messaging** | Zero-config `MIT` terminal-to-browser proxy that turns active local shells into browser sessions with `vt title` labels and Git follow mode. |
| **Distribution & Acquisition Channels** | GitHub (`amantus-ai/vibetunnel`, `4,709` stars, `v1.0.0-beta.18`), `vibetunnel.sh`, `brew install --cask vibetunnel`, and `npm install -g vibetunnel`. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open-source distribution (`$0` software license; relies on user-supplied `Tailscale` or `ngrok` accounts for off-LAN tunnels). |
| **Sales Motion & Adoption Loop** | Viral `brew`/`npm` install and one-word `vt` shell wrap spread bottom-up among macOS developers who check agent progress on phones. |
| **Ecosystem, Partnerships & Moats** | Preserves existing shell aliases and processes, adds dynamic `vt title` labels and Git branch follow mode, and pairs with `Tailscale`/`ngrok`. |
| **Retention, Expansion & Risks** | Beta activity stalled since `2026-08-05`. Node.js 22–24 churn, Apple Silicon skew, public tunnel exposure, and raw PTYs that lack diffs or `Cedar` hurt retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win developers tired of Node.js 22–24 native-addon breakage, macOS-only tray apps, and external `Tailscale`/`ngrok` tunnel setup. Also capture users tired of raw phone shell input with zero diff or `Cedar` controls.
* **Concrete migration & proof-of-value motion:** Replace `vt`, the Node.js proxy, and third-party tunnels with one `<15 MB` pure-Rust `srxd` binary (`ADR-0001`) and cross-OS `srx-pty`. Add built-in E2E `iroh` QUIC P2P (`srx-net`, `ADR-0006`), `OSC 7501` titles, `srx-redact`, passkey + `Cedar` gates, `srx-audit.db`, and `ChangeId` diff approvals across Mobile, Tablet, Web, and TV.
* **Crisp counter-messaging:** Move from an unrestricted Node.js browser PTY relay to a static `MIT` Rust binary with built-in E2E `iroh` pairing, diffs, Task DAGs, and fail-closed `Cedar` capability security.

---

## How Sharbh Surpasses or Uses This

### What Makes VibeTunnel Effective Today

* Exposes an existing local shell to any browser with one short `vt` command (`4,710` stars).
* Keeps local aliases, environment variables, and active processes intact while adding `vt title` and Git follow mode.
* Provides lightweight mobile check-ins for Apple Silicon macOS sessions paired with `Tailscale` or `ngrok`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single pure-Rust runtime (`srxd` + `srx-pty`):** Replaces Node.js 22–24 and macOS-only tray apps with one `<15 MB` binary across macOS, Linux, and Windows (`ADR-0001`).
* **Built-in E2E P2P transport (`srx-net`):** Connects Web (`wasm32`), Mobile, Tablet, and TV over `iroh` QUIC relays with zero third-party tunnel setup (`ADR-0006`).
* **Fail-closed ADE control surface:** Pairs passkey auth and `Cedar` capability policies with structured Task DAGs, `ChangeId` stacked diffs, and live terminals.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js runtime requirements for headless terminal proxy sessions.
* External tunnel dependencies to secure remote shell access.
* Raw unrestricted PTY proxies lacking diff review, worktree control, or policy enforcement.
* Clean-room boundary: Sharbh copies zero source code, assets, or templates from VibeTunnel.

---

## Primary Sources

* [amantus-ai/vibetunnel GitHub repository](https://github.com/amantus-ai/vibetunnel)
* [VibeTunnel Releases (`v1.0.0-beta.18`)](https://github.com/amantus-ai/vibetunnel/releases)
* [VibeTunnel Website](https://vibetunnel.sh/)

---

## Cross-References

* [Canario Dossier](../canario/README.md)
* [cmux Dossier](../cmux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
