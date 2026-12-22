# Ghostex

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [maddada/Ghostex](https://github.com/maddada/Ghostex)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust**, Zed **`gpui`** GPU UI, **`libghostty` / `libghostty-vt`** (Zig/C FFI), mobile apps over **Tailscale**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`ghostex`** (`maddada/Ghostex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `maddada/Ghostex` | SPDX `MIT` | release `v13.10.1` | stars `1,911` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches and coordinates CLI agents inside native GPU workspace panes. |
| **TUI** | None | No SSH or headless terminal-based multiplexer UI exists. |
| **Desktop GUI** | Native | Rust and `gpui` workspace built macOS-first, with Linux and Windows targets. |
| **IDE** | None | Focuses on agent chats and terminal panes rather than a full code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build ships upstream. |
| **Mobile** | Companion | iOS and Android companion apps connect to persistent host sessions over `Tailscale`. |
| **Tablet** | Partial | Mobile companion runs on tablets; no dedicated multi-pane tablet shell. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Embedded `libghostty` core:** Compiles `libghostty` / `libghostty-vt` via Zig/C FFI directly into the `gpui` window tree.
* **Tailscale bridge:** Reaches persistent host agent sessions from iOS and Android over a private tailnet with zero public ports.
* **Persistent host runtime:** Keeps long-lived `Claude Code` and `Codex` processes running when desktop windows close or disconnect.
* **Rapid version numbering:** Active release train reaching `v13.8.0` as of `2026-12-20`.

---

## Core Concepts & Technical Mechanisms

Ghostex (`maddada/Ghostex`) is an `MIT` Rust and `gpui` GPU desktop agent hub (`1,908` stars) embedding `libghostty` / `libghostty-vt` for native terminal surfaces and pairing iOS/Android companions over `Tailscale`.

* **Rust + Zed `gpui` shell:** Replaces Electron with GPU-accelerated Rust rendering for responsive frame pacing and lower idle RSS.
* **Embedded `libghostty` terminal:** Links `libghostty` / `libghostty-vt` directly inside the desktop window tree for fast VT rendering.
* **Unified multi-agent hub:** Groups parallel chats and CLI tools (`Claude Code`, `Codex`) inside one macOS-centered workspace.
* **Persistent host sessions:** Decouples running agent processes from UI windows so disconnecting leaves tasks alive.
* **Tailscale mobile companion:** Connects iOS and Android apps to host sessions across a private tailnet without exposing ports.
* **Cross-OS desktop targets:** Targets macOS first alongside Linux and Windows builds.
* **Zig/C FFI build burden:** Embedding `libghostty` introduces cross-language Zig and C FFI toolchains, linker complexity, and packaging friction.
* **External mesh requirement:** Mobile remote access requires users to install, sign into, and maintain `Tailscale` separately.
* **No embedded IDE core:** Omits a `ropey` code editor, `Tree-sitter`/`SCIP` graph, `ChangeId` stacked diffs, and CoW worktrees.
* **No policy or proof plane:** Runs agent sessions without default-deny `Cedar` capability policies, disposable worker sandboxes, or blind `srx-oracle` checks.

```mermaid
flowchart LR
    UI["Ghostex Desktop (Rust + Zed gpui)"] --> VT["libghostty / libghostty-vt (Zig/C FFI)"]
    VT --> Host["Persistent Host Sessions (Claude Code / Codex)"]
    Mobile["iOS / Android Companions"] --> TS["Tailscale Tailnet (External VPN)"]
    TS --> Host
    Sharbh["Sharbh srx-ui (Pure Rust alacritty_terminal + iroh QUIC + srx-editor)"] -.supersedes.-> UI
```

---

## Release Notes and Feature Evolution

* **`v13.8.0` (verified `2026-12-20`, `1,908` stars):** Active `MIT` release pushed `2026-12-20` with `gpui` rendering, `libghostty-vt`, and mobile companions.
* **High release cadence:** Fast major-version progression reflects rapid UX iteration on macOS-first GPU agent hubs.
* **Companion ecosystem:** Extends desktop-hosted persistent sessions to iOS and Android over `Tailscale`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Zed `gpui` desktop | UI layer | Native GPU-accelerated desktop shell | Shared `srx-ui` across six surfaces |
| `libghostty` / `libghostty-vt` | Terminal | Zig/C FFI native VT engine | Pure-Rust `alacritty_terminal` trait |
| Persistent host sessions | Daemon | Keeps CLI runs alive across close | `srxd` + `srx-pty` durable IPC |
| `Tailscale` mobile link | Remote | External tailnet VPN mesh | Built-in `iroh` QUIC P2P (`srx-net`) |
| `Claude Code` / `Codex` hubs | Agents | Managed external CLI panes | Native `srx-agent` + optional `ACP v2` |

---

## Developer Workflow Analysis

1. **Host launch:** Developer opens the Ghostex Rust/`gpui` desktop app, spawning persistent `Claude Code` or `Codex` panes backed by `libghostty`.
2. **Disconnect safely:** Closing the desktop window leaves host agent sessions alive in the background.
3. **Mobile continuation:** Developer opens the iOS or Android companion across `Tailscale` to inspect or steer active sessions away from the desk.
4. **Sharbh upgrade:** Pure-Rust `srx-ui` eliminates Zig/C FFI builds, replaces `Tailscale` with built-in `iroh` QUIC relays, and integrates `srx-editor`, `srx-vcs` CoW worktrees, `Cedar` policies, and `srx-oracle` proofs (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,908` GitHub stars on `maddada/Ghostex`, release `v13.8.0`, pushed `2026-12-20`, SPDX `MIT`.
* **Desktop idle RSS:** Exact memory footprint of `gpui` plus embedded `libghostty` remains `Unmeasured`.
* **Frame pacing and VT throughput:** Verified benchmark latency versus pure-Rust `alacritty_terminal` remains `Unmeasured`.
* **Mobile reconnect latency:** Round-trip reconnect time over `Tailscale` relays remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Private tailnet transport:** Avoiding public port forwards cuts direct internet exposure for companion mobile apps.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `maddada/Ghostex` `v13.8.0` as of `2026-12-20`.
* **Zig/C FFI build complexity (pain point):** Cross-compiling Zig and C artifacts across macOS, Linux, and Windows adds CI fragility and memory-safety surface.
* **External VPN setup (pain point):** Mobile users must install and authenticate `Tailscale` separately before connecting to their own desktop.
* **No sandbox or IDE plane (pain point):** Lacks `Cedar` capability policies, CoW worktrees, `ChangeId` stacked diffs, and blind `srx-oracle` verification.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast Rust + `gpui` desktop UX (`1,908` stars, `v13.8.0`, `MIT`); native `libghostty-vt` rendering; persistent host sessions; iOS/Android companion apps; avoids Electron bloat. |
| **Weaknesses** | Zig/C FFI build/packaging complexity; `Tailscale` external mesh dependency; macOS-first skew; missing TUI, Web, TV, embedded code editor, `Cedar` policies, and `srx-oracle` proofs. |
| **Opportunities** | Combining `gpui`-class responsiveness with pure-Rust `alacritty_terminal`, zero-VPN `iroh` P2P, and a full embedded editor/worktree/proof kernel. |
| **Threats** | Upstream `libghostty` C ABI churn breaking builds; pure-Rust ADEs delivering equal speed without cross-language FFI debt. |

### Strategic Takeaways

* **SO:** Build native GPU terminal panes atop pure-Rust `alacritty_terminal` wrapped in a first-party trait so `cargo build` stays FFI-free.
* **WO:** Ship built-in `iroh` QUIC P2P pairing (`srx-net`, `ADR-0006`) so mobile/tablet companions work with zero external VPN installs.
* **ST:** Pair persistent `srx-pty` panes with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` diffs, and `Cedar` policies inside one ADE.
* **WT:** Never couple core multi-OS builds to unstable cross-language Zig/C terminal FFI boundaries.

---

## Competitive Positioning and TCO

| Dimension | `Ghostex` (`v13.8.0`) | `Ghostty` / `Zed` | `Sharbh` (`srx-ui` + `srx-net`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`) | `MIT` / mixed | `MIT` core (`$0`) | Pure permissive stack |
| **VT Engine** | `libghostty` (Zig/C FFI) | Zig / `alacritty_terminal` | Pure-Rust `alacritty_terminal` | Zero Zig/C FFI |
| **Remote Mesh** | External `Tailscale` | N/A / cloud | Built-in `iroh` QUIC P2P | Zero VPN install |
| **IDE & Proofs** | Terminal/chat hub only | Term / editor | `srx-editor` + `ChangeId` + `srx-oracle` | Complete ADE |
| **Surfaces** | Desktop + Mobile/Tablet | Desktop only | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS GPU Power User** | Run fast native multi-agent terminals without Electron. | Missing code editor, diffs, TUI, and Web. | Low; standard CLI sessions. | Pure-Rust `gpui` + full ADE. |
| **Mobile-Assisted Dev** | Steer persistent host agents from iOS/Android. | Requires separate `Tailscale` setup/account. | Low; peer pairing UX. | Zero-config `iroh` P2P + biometrics. |
| **Build / Release Eng** | Ship reproducible desktop binaries on 3 OSes. | Zig + C FFI cross-compilation friction. | Zero; pure Cargo build. | Pure-Rust `cargo build` core. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized tailnet device connects to host session. | `Tailscale` tailnet ACLs. | Built-in per-device passkey + `iroh` key pinning. |
| **Tampering** | Malicious escape sequence hits C/Zig VT parser. | Modern Zig safety checks. | Pure-Rust `alacritty_terminal` memory safety. |
| **Repudiation** | Disputed mobile approval or command input. | Local session output only. | Signed approval audit chain in `srx-audit.db`. |
| **Information Disclosure** | Host agent transcripts hold raw secrets on disk. | Private tailnet transit. | Pre-write `srx-redact` + `srx-proxy --broker`. |
| **Denial of Service** | Flooded terminal pane stalls `gpui` render loop. | GPU-accelerated rendering. | Backpressure ring buffers + adaptive frame pacing. |
| **Elevation of Privilege** | Mobile command runs unrestricted shell tool. | Host user shell boundary. | Default-deny `Cedar` capability policies. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`libghostty` ABI update breaks build** | Medium | High | Broken Linux/Windows/macOS CI | Compiler error | Pure-Rust `alacritty_terminal` avoids FFI breaks. |
| **`Tailscale` daemon offline on phone** | Medium | Medium | Companion loses host access | Timeout error | Built-in `iroh` QUIC relays with NAT traversal. |
| **Terminal flood causes desktop lag** | Low | Medium | Dropped frames in UI | Frame-time metric | Bounded PTY ring buffers + frame pacing. |
| **Host reboot interrupts agent runs** | Medium | Medium | Sessions terminated | Disconnect alert | Durable `srxd` session checkpoint and recovery. |
| **Agent modifies wrong branch unsupervised** | High | Medium | Broken working tree | Dirty git state | CoW worktrees + `ChangeId` + `srx-oracle` gate. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS-first GPU power users and mobile-assisted engineers who run persistent `Claude Code` or `Codex` host sessions and reject Electron memory bloat. |
| **Positioning & Messaging** | Markets `Ghostex` (`maddada/Ghostex`, `MIT`, `v13.10.1`, `1,911` stars) as a native Rust and Zed `gpui` agent terminal hub with `libghostty-vt` speed and `Tailscale` mobile control. |
| **Distribution & Acquisition Channels** | Acquires developers through GitHub releases (`v13.8.0`–`v13.10.1`, pushed `2026-12-21`) plus companion iOS and Android mobile builds connected over private tailnets. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` open-source software and requires user-managed `Tailscale` accounts for mobile links; commercial or pro team tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve desktop pull: launch Rust/`gpui` panes on macOS, keep persistent `Claude Code` or `Codex` processes alive after close, and attach iOS/Android apps over `Tailscale`. |
| **Ecosystem, Partnerships & Moats** | Combines Zed `gpui`, `libghostty` / `libghostty-vt` Zig/C FFI, and `Tailscale` tailnets; external VPN dependency and terminal-only focus narrow its long-term ADE moat. |
| **Retention, Expansion & Risks** | Cross-language Zig/C `libghostty` FFI complicates multi-OS CI builds, `Tailscale` setup adds friction, and absent code editor, TUI, Web, `Cedar`, and `srx-oracle` cap team adoption. |

### Sharbh Counter-GTM Playbook

* **FFI-free and zero-VPN displacement wedge:** Target GPU terminal users frustrated by Zig/C `libghostty` cross-compile complexity, external `Tailscale` client setup, macOS-first skew, and absent editor or policy surfaces.
* **Pure-Rust and `iroh` P2P migration:** Deliver `gpui` speed atop pure-Rust `alacritty_terminal` behind a first-party trait (`ADR-0001`), and replace external VPNs with built-in `iroh` QUIC P2P (`srx-net`, `ADR-0006`). Unify `srxd`, `srx-pty`, `srx-editor`, `srx-vcs` CoW worktrees, and `ACP v2` across Desktop, TUI, `wasm32` Web, Mobile, Tablet, and TV.
* **Full-ADE security counter-messaging:** Upgrade chat-and-terminal hubs to verifiable engineering with `Cedar` default-deny rules, `srx-redact`, and `srx-proxy --broker`. Add `ChangeId` stacked diffs, `srx-audit.db`, and blind `srx-oracle` gates under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Ghostex Effective Today

* Replaces Electron with a responsive Rust and `gpui` desktop shell (`1,908` stars, `v13.8.0`).
* Reuses fast `libghostty-vt` terminal rendering inside a persistent multi-agent workspace.
* Adds iOS and Android companion apps over `Tailscale` for away-from-desk session control.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero Zig/C FFI in core:** Uses pure-Rust `alacritty_terminal` behind a first-party trait so builds remain simple and memory-safe across all targets (`ADR-0001`).
* **Built-in E2E P2P networking (`srx-net`):** Connects Desktop, Web (`wasm32`), Mobile, Tablet, and TV via `iroh` QUIC relays with zero `Tailscale` setup (`ADR-0006`).
* **Full ADE + policy plane:** Pairs persistent `srx-pty` panes with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` policies, and blind `srx-oracle` checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Cross-language `libghostty` FFI dependencies and macOS-first desktop skew.
* External VPN requirements for basic phone-to-desktop session control.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Ghostex.

---

## Primary Sources

* [maddada/Ghostex GitHub repository](https://github.com/maddada/Ghostex)
* [Ghostex Releases (`v13.8.0`)](https://github.com/maddada/Ghostex/releases)
* [Zed GPUI Framework](https://www.gpui.rs/)

---

## Cross-References

* [Ghostty Dossier](../ghostty/README.md)
* [Zed Dossier](../zed/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
