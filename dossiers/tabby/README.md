# Tabby

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [Eugeny/tabby](https://github.com/Eugeny/tabby)
* **Access & License:** Open-source, **MIT** *(note: this dossier covers the `Eugeny/tabby` Electron terminal emulator, not `TabbyML/tabby` AI coding server)*
* **Language / Stack:** TypeScript, `Electron` (`Chromium` + `Node.js`), `Angular`, native C++ addons, YAML config, JS plugin host
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Tabby**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Eugeny/tabby` | SPDX `MIT` | release `v1.0.238` | stars `75,939` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launch flags and profile triggers only; no headless session daemon or CLI multiplexer. |
| **TUI** | None | Graphical `Electron` window only. |
| **Desktop GUI** | Full | Primary `Electron`/`Angular` app on macOS, Linux, and Windows. |
| **IDE** | None | Not an IDE; no code editor, `LSP`, `DAP`, or diff review UI. |
| **Web** | Partial | Older/experimental web client build (`tabby-web`) exists for remote `SSH` gateway setups. |
| **Mobile** | None | No official native mobile app. |
| **Tablet** | None | No official tablet app. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config location:** Stores `config.yaml` and plugin packages under platform user-config directories (`~/.config/tabby` on Linux, `~/Library/Application Support/tabby` on macOS).
* **Portable mode:** Supports portable data directory flags on Windows/desktop archives for thumb-drive setups.
* **Plugin ecosystem:** Plugins install from `npm` (`tabby-*` packages) and load straight into the `Electron`/`Node.js` runtime without sandbox boundaries.
* **No daemon attach:** Closing the GUI terminates local PTY ownership unless users manually wrap shells inside external `tmux` or `screen`.

---

## Core Concepts & Technical Mechanisms

Tabby (`Eugeny/tabby`, `v1.0.238`) is a popular `MIT`-licensed cross-platform terminal emulator and connection manager built on `Electron`, `Angular`, and `TypeScript`. It bundles `SSH`, serial, and `Telnet` profile management inside a web-technology desktop shell.

* **Multi-protocol connection manager:** Unifies local shells, `SSH`, serial-port hardware consoles, and `Telnet` sessions inside one tabbed workspace.
* **Encrypted credential vault:** Stores saved `SSH` keys, passwords, and connection profiles locally with optional master-password protection.
* **`YAML` configuration:** Persists themes, keybindings, profiles, and plugin settings in human-readable `config.yaml` files.
* **`Electron` + `Angular` UI shell:** Renders tabs, split panes, settings panels, and plugin views inside `Chromium` paired with `Node.js` and native `C++` `PTY` addons.
* **In-process `JS` plugin API:** Extends protocols, color schemes, shell integrations, and command hooks via `npm`-installed `JavaScript` plugins (`tabby-*`).
* **Cross-platform packaging:** Ships installers for `macOS`, `Linux`, and `Windows` from one web frontend codebase.
* **`SFTP` sidebar integration:** Transfers files over active `SSH` connections directly from the terminal UI.
* **Active community scale:** Commands `75,923` GitHub stars and steady maintenance through `v1.0.238` (`2026-12-18`).
* **Name disambiguation:** Separate project from `TabbyML/tabby` (`Apache-2.0` self-hosted AI coding assistant with commercial `ee/` enterprise modules).
* **Terminal-only scope:** Provides zero code editor, `LSP`, agent orchestrator, `CoW` worktree engine, or OS sandbox primitives.

```mermaid
flowchart LR
  User["Developer Desktop Window"] --> Elec["Electron Shell (Chromium + Angular)"]
  Elec --> Node["Node.js Host + Native C++ PTY Addons"]
  Node --> Plug["Unsandboxed npm JS Plugins"]
  Node --> Proto["Local Shell / SSH / Serial / Telnet / SFTP"]
  YAML["config.yaml + Credential Vault"] --> Node
```

---

## Release Notes and Feature Evolution

* **`v1.0.238` (`75,923` stars, pushed `2026-12-18`):** Actively maintained `MIT` `Electron`/`Angular` release with `SSH`, serial, `Telnet`, `SFTP` sidebar, credential vault, and `tabby-*` plugins.
* **Web gateway experiment (`tabby-web`):** Optional older web client for remote `SSH` gateway setups.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to `Electron`/`Angular` footprint, unsandboxed `npm` plugins, and zero reusable Rust crates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `~/.config/tabby/config.yaml` | Config | Themes, keybindings, profiles, plugins | `.srx/` YAML configuration |
| Credential vault | Auth | Master-password encrypted `SSH` profiles | Native OS keychain in `srxd` |
| `tabby-*` (`npm`) | Plugins | Unsandboxed in-process `Node.js` plugins | Capability-bounded `WASI 0.3` |
| `SFTP` sidebar | Remote | File transfers over active `SSH` | Native `srx-pty` + `iroh` P2P |
| Portable mode flag | Packaging | Relocatable data directory | Clean XDG/portable `.srx/` path |

---

## Developer Workflow Analysis

1. **Configure profiles:** User adds local shells, `SSH`, serial, or `Telnet` profiles inside `config.yaml` and optional credential vault.
2. **Extend via `npm`:** Developer installs `tabby-*` plugins directly into the unsandboxed `Electron`/`Node.js` process.
3. **Run & detach:** Closing the GUI kills local `PTY` sessions unless wrapped inside external `tmux` or `screen`.
4. **Sharbh approach:** Hosts crash-isolated `srx-pty` (`<15 MB` base RSS) under `srxd` with native `SSH` shim attachment, `OSC 133`/`7501`/`7577` protocols, and `WASI 0.3` plugin sandboxing.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `75,923` GitHub stars, release `v1.0.238`, pushed `2026-12-18`, license `MIT`.
* **Memory budget gap:** `Electron` + `Chromium` + `Angular` baseline memory and cold-start latency sit far above Sharbh's native pure-Rust budgets (`<50 MB` idle `srxd`, `<15 MB` base `srx-pty`, `<500 MB` active baseline).
* **Benchmark note:** Sharbh contains no direct measured idle-RSS comparison recorded against Tabby `v1.0.238` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Electron`/`Angular` footprint (pain point):** Ships a full browser engine just to draw text grids, inflating disk size, idle RAM, and keystroke-to-photon latency.
* **Unsandboxed JS plugin risk (pain point):** Third-party `npm` plugins execute with full host filesystem, environment, and network privileges—lacking fuel-capped, default-deny `WASI 0.3` isolation.
* **No persistent session daemon:** Lacks crash-isolated PTY ownership surviving desktop UI restarts or remote detach/reattach workflows.
* **Missing semantic agent protocols:** No native `OSC 133`, `OSC 7501`, or `OSC 7577` agent status blocks, resume records, or `MCP`/`ACP` integrations.
* **Zero ADE capabilities:** No integrated editor, CoW worktree DAG, `Cedar` policy engine, or blind holdout verification (`srx-oracle`).
* **CVEs and advisories:** Inherits `Electron`/`Chromium`/`npm` plugin supply-chain exposure; specific `v1.0.238` NVD CVE counts remain `Unmeasured`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge adoption (`75,923` stars, `v1.0.238`, `MIT`); unified `SSH`/serial/`Telnet`/`SFTP` manager with encrypted vault and `YAML` config. |
| **Weaknesses** | Heavy `Electron`/`Chromium`/`Angular` footprint; unsandboxed `npm` plugins; no persistent session daemon; zero semantic agent protocols (`OSC 7501`). |
| **Opportunities** | Delivering fast pure-Rust `srx-pty` + `Ratatui` TUI + static remote `SSH` shim + `WASI 0.3` plugin isolation with `<15 MB` base RSS. |
| **Threats** | Supply-chain RCE from unsandboxed `tabby-*` `npm` plugins and inherited `Chromium`/`Electron` CVEs. |

### Strategic Takeaways

* **SO:** Ship persistent `srx-pty` (`<15 MB`), `Ratatui` TUI, and static remote `SSH` shim attachment natively in `MIT` Rust (`FF-TRM-002`).
* **WO:** Restrict extensions strictly to signed `SKILL.md` playbooks, out-of-process `MCP` tools, or fuel-capped `WASI 0.3` modules (`srx-wasm`).
* **ST:** Exclude `Eugeny/tabby` (`Electron`/`Angular`) strictly from Sharbh's Cargo graph and archives (`ADR-0001`, `ADR-0006`).
* **WT:** Keep disambiguation clear between `Eugeny/tabby` (terminal) and `TabbyML/tabby` (AI coding server).

---

## Competitive Positioning and TCO

| Dimension | `Tabby` (`Electron`/`Angular`) | `TabbyML/tabby` (Server) | `Sharbh` (`srx-pty` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (excluded stack) | `Apache-2.0` + `ee/` | `MIT` core (`$0`) | Pure Rust |
| **Idle Footprint** | `Chromium` + `Angular` + `Node` | Self-hosted ML server | `<15 MB` `srx-pty` / `<50 MB` `srxd` | Minimal RSS |
| **Offline / Air-Gap** | Local + `SSH`/serial | Self-hosted | Full `AirgapLocal` + `iroh` | Local-first |
| **Plugin Security** | Unsandboxed `npm` JS | Server plugins | Fuel-capped `WASI 0.3` | Default-deny |
| **Sharbh Status** | **Disqualified** (stack) | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Ops / SRE Engineer** | Manage local and `SSH` sessions. | Heavy `Electron` RAM + no daemon. | Low; keep standard `SSH` configs. | Persistent `srxd` + static `SSH` shim. |
| **Security Engineer** | Block ambient-privilege plugins. | `tabby-*` `npm` plugins run freely. | Zero; fail-closed `WASI 0.3`. | Fuel-capped `srx-wasm` sandbox. |
| **Agentic Developer** | Track live coding agents in tabs. | Zero `OSC 133`/`7501`/`7577` support. | Low; drop-in modern terminal. | Native semantic agent blocks. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `tabby-*` `npm` package typosquats plugin. | Manual user review. | Signed manifests + `WASI 0.3` isolation. |
| **Tampering** | Malicious plugin alters `SSH` commands inline. | None in JS plugin API. | Out-of-process `MCP` / `srx-wasm` jail. |
| **Repudiation** | Disputed `SSH` command across closed window. | Ephemeral GUI scrollback. | Persistent `srx-audit.db` in `srxd`. |
| **Information Disclosure** | Unsandboxed plugin reads credential vault. | Master-password option. | OS keychain + sealed `srx-sandbox`. |
| **Denial of Service** | `Chromium` + plugins exhaust laptop RAM. | Manual tab close. | `<15 MB` `srx-pty` + virtualized ring. |
| **Elevation of Privilege** | `npm` plugin executes arbitrary host shell. | None (full Node perms). | Default-deny `WASI 0.3` capability gates. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Malicious unsandboxed `npm` plugin** | Critical | Medium | Full host/SSH key theft | Advisory / audit | Enforce `WASI 0.3` + zero `npm` host. |
| **GUI crash drops local PTY sessions** | High | Medium | Lost shell state/jobs | Window exit | Persistent `srx-pty` inside `srxd`. |
| **`Electron`/`Chromium` CVE exposure** | High | High | Renderer/host compromise | Upstream alert | Pure-Rust GPU `srx-ui` (no browser). |
| **High idle RAM on multi-pane layout** | Medium | High | Sluggish workstation | RSS monitor | Native `<15 MB` `srx-pty` base. |
| **Name confusion with `TabbyML/tabby`** | Low | Medium | Wrong repo evaluated | Dossier header | Explicit disambiguation notes. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets ops engineers, SREs, and cross-platform developers managing local shells, `SSH`, serial consoles, `Telnet`, and `SFTP` transfers in one GUI. |
| **Positioning & Messaging** | Positions as an `MIT`-licensed, `YAML`-configurable (`config.yaml`) `Electron` and `Angular` terminal and connection manager (`v1.0.238`, `75,939` stars) with an encrypted vault. |
| **Distribution & Acquisition Channels** | Distributes via `Eugeny/tabby` on `GitHub`, `tabby.sh`, desktop installers, portable Windows archives, and `npm` for community `tabby-*` plugins. |
| **Pricing, Packaging & Monetization** | Ships `$0` under `MIT` with no paid commercial tiers disclosed in the dossier (`Undisclosed` sponsor or commercial revenue). |
| **Sales Motion & Adoption Loop** | Users install the desktop app, store `SSH` keys inside the master-password vault, customize `config.yaml`, and add `tabby-*` `npm` plugins. |
| **Ecosystem, Partnerships & Moats** | Deep `75,939`-star community and broad `tabby-*` `npm` plugin ecosystem covering serial hardware, `SFTP` sidebars, and `tabby-web` `SSH` gateways. |
| **Retention, Expansion & Risks** | Expands via themes and `npm` plugins; risks include `Electron`/`Chromium` CVEs and RAM bloat, unsandboxed `npm` RCE exposure, and lost local `PTY` sessions on GUI close. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Highlight `Eugeny/tabby` stack disqualification—`Electron`/`Angular`/C++ overhead, `Chromium` CVEs, lost local `PTY` sessions on window exit, and unsandboxed `npm` plugins with full `SSH` key access.
* **Migration to `MIT` Rust crates:** Replace `config.yaml` and `tabby-*` extensions with `<15 MB` persistent `srx-pty` (`FF-TRM-002`) and a static `SSH` shim. Pair `Ratatui` TUI, `gpui` `srx-ui` (`ADR-0001`), and `WASI 0.3` `srx-wasm` plugins (`ADR-0007`).
* **Auditability & governance counter-messaging:** Keep zero `Electron` or `Node.js` dependencies inside Sharbh's `MIT` workspace. Record session actions in `srx-audit.db` and support `OSC 133`, `OSC 7501`, and `OSC 7577` agent blocks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines everyday `SSH`, serial, `Telnet`, and `SFTP` management with encrypted credential storage and cross-platform tabs under permissive `MIT` licensing.
* Accessible `YAML` config and rich theme ecosystem lower setup friction for ops-focused developers.
* Proven high community adoption (`75,923` stars) as a graphical connection manager.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Despite `MIT` licensing, Tabby's `Electron`/`Angular`/C++ addon stack conflicts directly with Sharbh's pure-Rust performance, startup, and idle-RSS targets and offers no reusable Rust crate (`ADR-0001`, `ADR-0006`).
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Native pure-Rust replacement:** Provides `SSH` and remote attachment natively via `srx-pty`, the `Ratatui` CLI/TUI client, and a static remote `SSH` shim, while running extensions strictly as signed `SKILL.md` playbooks, out-of-process `MCP` tools, or capability-bounded `WASI 0.3` modules inside `srx-wasm` (`ADR-0004`, `ADR-0007`, `ADR-0008`, `FF-TRM-002`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Electron`/`Chromium` + `Angular` runtime overhead inside Sharbh's core desktop or PTY layers.
* No unsandboxed in-process `npm` JS plugins holding ambient filesystem and network access.
* No terminal-only session model lacking persistent daemons, semantic agent protocols, and worktree verification.

---

## Primary Sources

* [Eugeny/tabby GitHub repository](https://github.com/Eugeny/tabby)
* [Tabby official website](https://tabby.sh/)
* [Eugeny/tabby releases (v1.0.238)](https://github.com/Eugeny/tabby/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
