# Tabby

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [Eugeny/tabby](https://github.com/Eugeny/tabby)
* **Access & License:** Open-source, **MIT** *(note: this dossier covers the `Eugeny/tabby` Electron terminal emulator, not `TabbyML/tabby` AI coding server)*
* **Language / Stack:** TypeScript, `Electron` (`Chromium` + `Node.js`), `Angular`, native C++ addons, YAML config, JS plugin host
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Tabby**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Eugeny/tabby` | SPDX `MIT` | release `v1.0.238` | stars `75,923` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Tabby (`Eugeny/tabby`, `v1.0.238`) is a popular `MIT`-licensed cross-platform terminal emulator and connection manager built on `Electron`, `Angular`, and TypeScript. It bundles `SSH`, serial, and `Telnet` profile management inside a web-technology desktop shell.

* **Multi-protocol connection manager:** Unifies local shells, `SSH`, serial-port hardware consoles, and `Telnet` sessions inside one tabbed workspace.
* **Encrypted credential vault:** Stores saved `SSH` keys, passwords, and connection profiles locally with optional master-password protection.
* **`YAML` configuration:** Persists themes, keybindings, profiles, and plugin settings in human-readable `YAML` files.
* **`Electron` + `Angular` UI shell:** Renders tabs, split panes, settings panels, and plugin views inside `Chromium` paired with `Node.js` and native C++ PTY addons.
* **In-process JS plugin API:** Extends protocols, color schemes, shell integrations, and command hooks via `npm`-installed JavaScript plugins.
* **Cross-platform packaging:** Ships installers for macOS, Linux, and Windows from one web frontend codebase.
* **SFTP sidebar integration:** Transfers files over active `SSH` connections directly from the terminal UI.
* **Active community scale:** Commands `75,923` GitHub stars and steady maintenance through `v1.0.238` (`2026-12-18`).
* **Name disambiguation:** Separate project from `TabbyML/tabby` (`Apache-2.0` self-hosted AI coding assistant with commercial `ee/` enterprise modules).
* **Terminal-only scope:** Provides zero code editor, `LSP`, agent orchestrator, CoW worktree engine, or OS sandbox primitives.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Launch flags and profile triggers only; no headless session daemon or CLI multiplexer. |
| TUI | None | Graphical `Electron` window only. |
| Desktop GUI | Full | Primary `Electron`/`Angular` app on macOS, Linux, and Windows. |
| IDE | None | Not an IDE; no code editor, `LSP`, `DAP`, or diff review UI. |
| Web | Partial | Older/experimental web client build (`tabby-web`) exists for remote `SSH` gateway setups. |
| Mobile | None | No official native mobile app. |
| Tablet | None | No official tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config location:** Stores `config.yaml` and plugin packages under platform user-config directories (`~/.config/tabby` on Linux, `~/Library/Application Support/tabby` on macOS).
* **Portable mode:** Supports portable data directory flags on Windows/desktop archives for thumb-drive setups.
* **Plugin ecosystem:** Plugins install from `npm` (`tabby-*` packages) and load straight into the `Electron`/`Node.js` runtime without sandbox boundaries.
* **No daemon attach:** Closing the GUI terminates local PTY ownership unless users manually wrap shells inside external `tmux` or `screen`.

---

## Architecture

```mermaid
flowchart LR
  User["Developer Desktop Window"] --> Elec["Electron Shell (Chromium + Angular)"]
  Elec --> Node["Node.js Host + Native C++ PTY Addons"]
  Node --> Plug["Unsandboxed npm JS Plugins"]
  Node --> Proto["Local Shell / SSH / Serial / Telnet / SFTP"]
  YAML["config.yaml + Credential Vault"] --> Node
```

* Embedding `Chromium`, `Angular`, `Node.js`, and unsandboxed `npm` plugins inside one terminal window trades startup speed, idle RAM, and plugin security for web-UI convenience.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `75,923` GitHub stars, release `v1.0.238`, pushed `2026-12-18`, license `MIT`.
* **Memory budget gap:** `Electron` + `Chromium` + `Angular` baseline memory and cold-start latency sit far above Sharbh's native pure-Rust budgets (`<50 MB` idle `srxd`, `<15 MB` base `srx-pty`, `<500 MB` active baseline).
* **Benchmark note:** Sharbh contains no direct measured idle-RSS comparison recorded against Tabby `v1.0.238`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`Electron`/`Angular` footprint:** Ships a full browser engine just to draw text grids, inflating disk size, idle RAM, and keystroke-to-photon latency.
* **Unsandboxed JS plugin risk:** Third-party `npm` plugins execute with full host filesystem, environment, and network privileges—lacking fuel-capped, default-deny `WASI 0.3` isolation.
* **No persistent session daemon:** Lacks crash-isolated PTY ownership surviving desktop UI restarts or remote detach/reattach workflows.
* **Missing semantic agent protocols:** No native `OSC 133`, `OSC 7501`, or `OSC 7577` agent status blocks, resume records, or `MCP`/`ACP` integrations.
* **Zero ADE capabilities:** No integrated editor, CoW worktree DAG, `Cedar` policy engine, or blind holdout verification (`srx-oracle`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines everyday `SSH`, serial, `Telnet`, and `SFTP` management with encrypted credential storage and cross-platform tabs under permissive `MIT` licensing.
* Accessible `YAML` config and rich theme ecosystem lower setup friction for ops-focused developers.
* Proven high community adoption (`75,923` stars) as a graphical connection manager.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Despite `MIT` licensing, Tabby's `Electron`/`Angular`/C++ addon stack conflicts directly with Sharbh's pure-Rust performance, startup, and idle-RSS targets and offers no reusable Rust crate.
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows.
* **Native pure-Rust replacement:** Provides `SSH` and remote attachment natively via `srx-pty`, the `Ratatui` CLI/TUI client, and a static remote `SSH` shim, while running extensions strictly as signed `SKILL.md` playbooks, out-of-process `MCP` tools, or capability-bounded `WASI 0.3` modules inside `srx-wasm`.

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
