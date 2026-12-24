# Athas

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [athasdev/athas](https://github.com/athasdev/athas)
* **Access & License:** Open-source copyleft, **AGPL-3.0** (clean-room study only; incompatible with Sharbh `Apache-2.0` core)
* **Language / Stack:** **Rust**, Zed **`gpui`** (rewritten from Tauri and React), **`ACP`**, **`LSP`**, Docker / SSH / cloud sandboxes
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`athas`** (`athasdev/athas`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `athasdev/athas` | SPDX `AGPL-3.0` | release `v0.21.3` | stars `3,365` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches editor windows and remote sandbox targets; no standalone terminal multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal UI ships upstream. |
| **Desktop GUI** | Native (`gpui`) | Cross-platform GPU-rendered native Rust desktop application. |
| **IDE** | Full | Ships editor buffers, Vim keybindings, LSP, Git/worktree panels, Markdown preview, terminal, and command palette. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in Athas Agent:** Pairs a first-party editor agent alongside external `ACP`-compatible coding CLIs.
* **Cloud sandbox targets:** Executes project commands locally, in Docker, over SSH, or inside `E2B`, `Daytona`, and `Boat`.
* **Local model support:** Connects local `Ollama` endpoints alongside `GitHub Copilot`, `Claude Code`, `Gemini CLI`, `OpenAI`, `Codex`, and `OpenCode`.
* **Vim modal layer:** Provides Vim keybindings, LSP diagnostics, Markdown previews, and a command palette inside `gpui`.

---

## Core Concepts & Technical Mechanisms

Athas (`athasdev/athas`) is an `AGPL-3.0` Rust and `gpui` agentic code editor (`3,359` stars) rewritten from Tauri and React to lower memory use and project load latency. It connects multi-vendor agents over `ACP` and targets local, Docker, SSH, and cloud sandboxes.

* **Tauri-to-`gpui` rewrite:** Migrated away from Tauri and React to pure Rust `gpui`, cutting idle memory and speeding project loads.
* **Native `ACP` integration:** Connects `GitHub Copilot`, `Claude Code`, `Gemini CLI`, `OpenAI`, `Codex`, `OpenCode`, and local `Ollama` via `ACP`.
* **Built-in Athas Agent:** Ships an integrated coding assistant alongside external `ACP` provider adapters.
* **Multi-target execution:** Runs builds and tests locally, in Docker containers, over SSH, or in `E2B`, `Daytona`, and `Boat`.
* **Core IDE ergonomics:** Includes Vim keybindings, `LSP` diagnostics, Git panels, worktree isolation, Markdown preview, terminal, and command palette.
* **Copyleft license barrier:** `AGPL-3.0` blocks code reuse, linking, or direct embedding inside Sharbh `Apache-2.0` core crates.
* **Desktop-only reach:** Omits SSH TUI, Web (`wasm32`), Mobile, Tablet, and TV client surfaces.
* **Window-bound terminals:** Integrated terminals attach to editor windows instead of a crash-isolated multiplexer daemon.
* **External sandbox friction:** Relies on Docker or cloud sandboxes instead of default host `Seatbelt`, `Landlock`, or `WASI 0.3` confinement.
* **No orchestrator proof plane:** Focuses on single-editor agent panels without CoW worktree DAGs, `ChangeId` stacked diffs, or blind `srx-oracle` gates.

```mermaid
flowchart LR
    UI["Athas Desktop (Rust + Zed gpui / AGPL-3.0)"] --> IDE["Editor (Vim / LSP / Git / Worktrees / Terminal)"]
    UI --> ACP["ACP Hub (Athas Agent / Copilot / Claude / Codex / Gemini / OpenCode / Ollama)"]
    UI --> Run["Targets (Local / Docker / SSH / E2B / Daytona / Boat)"]
    Sharbh["Sharbh srx-ui (MIT + srxd Daemon + Cedar + CoW + srx-oracle)"] -.supersedes.-> UI
```

---

## Release Notes and Feature Evolution

* **`v0.21.3` (verified `2026-12-20`, `3,359` stars):** Active `AGPL-3.0` Rust/`gpui` release pushed `2026-12-15` following the Tauri/React rewrite.
* **Protocol pivot:** Standardized external coding agents around `ACP` plus local `Ollama`.
* **Execution reach:** Added Docker, SSH, `E2B`, `Daytona`, and `Boat` sandbox targets inside one editor shell.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `gpui` desktop window | UI | Native GPU rendering | Six-surface `srx-ui` (`gpui`/`Ratatui`/`wasm32`) |
| `ACP` agents | Providers | Copilot, Claude, Codex, Gemini, OpenCode, Ollama | Native `srx-agent` + optional `ACP v2` |
| Vim modal bindings | Editor | Keyboard-first navigation | `srx-editor` (`ropey` + modal maps) |
| Integrated terminal | PTY | Window-bound shell lifetime | Crash-isolated `srx-pty` in `srxd` |
| Sandbox targets | Exec | Local, Docker, SSH, `E2B`, `Daytona`, `Boat` | Native OS sandbox default + `srx-cluster` |
| Git / worktrees | VCS | Basic Git source control panel | CoW worktrees + `ChangeId` stacked diffs |

---

## Developer Workflow Analysis

1. **Open project:** Developer launches the native Rust `gpui` editor and navigates buffers with Vim keys and `LSP` diagnostics.
2. **Select agent and target:** Developer connects an `ACP` agent or local `Ollama` model and picks local, Docker, SSH, or cloud execution.
3. **Edit and commit:** Integrated terminals and Git panels handle tests, diffs, and commits inside one window.
4. **Sharbh upgrade:** Pure-`MIT` `srx-editor` and `srx-pty` decouple live runs inside `srxd`, add default kernel sandboxes, CoW worktrees, `ChangeId` stacked diffs, and blind `srx-oracle` gates across all six surfaces (`ADR-0001`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,359` GitHub stars on `athasdev/athas`, release `v0.21.3`, pushed `2026-12-15`, SPDX `AGPL-3.0`.
* **Rewrite outcome:** Upstream reports lower idle memory and faster load times after moving from Tauri/React to Rust/`gpui`; exact RSS delta remains `Unmeasured`.
* **Multi-agent throughput:** Concurrent remote sandbox latency across `E2B`/`Daytona`/`Boat` remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license risk (pain point):** `AGPL-3.0` prevents permissive `MIT` redistribution or code borrowing inside Sharbh.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `athasdev/athas` `v0.21.3` as of `2026-12-20`.
* **Window-bound PTY loss (pain point):** Closing or crashing the desktop window terminates integrated agent sessions.
* **Docker/cloud friction (pain point):** Local isolation requires container or remote sandbox setup instead of zero-config OS sandboxes.
* **Desktop-only gap (pain point):** Remote SSH operators and mobile reviewers have no TUI, Web, Mobile, Tablet, or TV clients.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validates Tauri-to-`gpui` Rust speedups (`3,359` stars, `v0.21.3`); clean `ACP` multi-agent roster; Vim/LSP/Git ergonomics; local, Docker, SSH, and cloud targets (`E2B`, `Daytona`, `Boat`). |
| **Weaknesses** | `AGPL-3.0` copyleft license; desktop-only reach (no TUI/Web/Mobile/Tablet/TV); window-bound terminals; lacks default OS sandboxes, `Cedar` policies, `ChangeId` stacks, and `srx-oracle` proofs. |
| **Opportunities** | Delivering `gpui`-class pure-Rust speed under `MIT` with decoupled `srxd` daemons, kernel sandboxes, and full six-surface parity. |
| **Threats** | `AGPL-3.0` adoption friction in enterprises; pure-`MIT` Rust ADEs matching editor speed with multi-agent DAGs built in. |

### Strategic Takeaways

* **SO:** Ship pure-`MIT` `gpui` desktop ergonomics backed by `srx-editor`, `LSP`, Vim keys, and `ACP v2` (`ADR-0001`).
* **WO:** Decouple `srx-pty` and `srx-editor` state inside `srxd` so UI restarts never kill live agent runs.
* **ST:** Default to zero-Docker `Seatbelt`/`Landlock`/`WASI 0.3` + `Cedar` isolation ahead of optional cloud targets (`ADR-0007`).
* **WT:** Keep a strict clean-room boundary with zero copied code from `AGPL-3.0` editors.

---

## Competitive Positioning and TCO

| Dimension | `Athas` (`v0.21.3`) | `Zed` / `Lapce` | `Sharbh` (`srx-ui` + `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` (`$0`, copyleft) | Mixed / `Apache-2.0` | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Rust/`gpui` (`Unmeasured`) | Rust native | `<15 MB` `srxd` + `gpui` | Low native RSS |
| **Offline / Air-Gap** | Local + `Ollama` | Local editor | Full `AirgapLocal` default | Zero cloud requirement |
| **Daemon Lifetime** | Window-bound PTY | Editor-bound | Crash-isolated `srxd` | Survives UI restarts |
| **Surfaces** | Desktop GUI + IDE | Desktop GUI + IDE | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Vim / Rust Engineer** | Edit code fast with `ACP` agents inside a native GPU app. | `AGPL-3.0` and window-bound terminals. | Low; standard `ACP` + `LSP`. | `MIT` `srx-editor` + `srxd` persistence. |
| **Enterprise Architect** | Adopt an agentic editor safely under `MIT`. | `AGPL-3.0` fails permissive license reviews. | Zero; clean-room `MIT` core. | Audited `MIT` + `cargo-deny`. |
| **Multi-Agent Lead** | Run parallel worktree DAGs with blind checks. | Single-editor panels omit proof gates. | Low; standard Git/JJ flows. | CoW worktrees + `srx-oracle`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `ACP` adapter sends forged tool status. | Local process launch boundary. | Authenticate `ACP v2` IPC with `SO_PEERCRED`. |
| **Tampering** | Agent edits `.git/hooks` or IDE tasks silently. | Optional Docker/cloud sandboxes. | Default-deny OS sandboxes + `Cedar` rules. |
| **Repudiation** | Disputed edit made by built-in vs external agent. | Git history panels only. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | External `ACP` agent reads host credentials. | Remote sandbox targets when enabled. | Brokered keys inside `srx-proxy --broker`. |
| **Denial of Service** | Heavy `LSP` or build task freezes editor UI. | Native Rust/`gpui` UI thread. | Separate worker leases inside `srxd`. |
| **Elevation of Privilege** | Local agent executes host shell unsandboxed. | Manual sandbox opt-in. | Fail-closed local `Seatbelt`/`Landlock` default. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Desktop window crash kills active agent** | High | Medium | Lost PTY and running build | Exit event | Decoupled `srxd` keeps sessions alive. |
| **License contamination from `AGPL-3.0`** | Critical | Low | Legal violation in `MIT` core | License scan | Strict clean-room study only. |
| **Cloud sandbox outage stalls tests** | Medium | Low | Remote execution halted | Timeout error | Local OS sandbox fallback stays live. |
| **No SSH TUI on headless server** | Low | High | Cannot edit remotely | Surface gap | Full `Ratatui` `srx-tui` parity. |
| **Agent writes conflicting branch changes** | Medium | Medium | Merge conflict pain | Git error | CoW worktrees + `ChangeId` stacks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Keyboard-first solo developers and Vim users who want a native GPU-rendered Rust desktop editor wired to `ACP` coding agents and remote sandboxes. |
| **Positioning & Messaging** | Pitches a fast Rust and `gpui` rewrite (which replaced Tauri and React) that unites Vim, `LSP`, `ACP` agents, and `E2B`/`Daytona`/`Boat` targets in one window. |
| **Distribution & Acquisition Channels** | Spreads via `athasdev/athas` (`3,365` stars, `v0.21.3`), `athas.dev`, and multi-agent communities (`Claude Code`, `Codex`, `Gemini CLI`, `OpenCode`, `Ollama`). |
| **Pricing, Packaging & Monetization** | `$0` `AGPL-3.0` open-source desktop app; users fund external model tokens and third-party cloud sandboxes (`Undisclosed` commercial plans). |
| **Sales Motion & Adoption Loop** | Product-led desktop download: developers drop in existing `ACP` CLIs or `Ollama`, pick Docker/SSH/cloud runners, and use Vim bindings immediately. |
| **Ecosystem, Partnerships & Moats** | Native Zed `gpui` responsiveness, broad `ACP` agent interoperability, and pre-wired connectors to `E2B`, `Daytona`, and `Boat` sandboxes. |
| **Retention, Expansion & Risks** | `AGPL-3.0` blocks permissive corporate embedding; window-bound PTYs die on crashes; zero TUI, Web, Mobile, Tablet, or TV surfaces limits team reach. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target enterprise teams blocked by `AGPL-3.0` legal reviews and operators who lose live builds when desktop windows crash or SSH lacks TUI parity.
* **Migration & proof-of-value motion:** Keep `ACP v2` and Vim ergonomics as you move editors and terminals to `MIT` `srx-editor`, `srx-pty` inside `srxd` (`<15 MB`), and six-surface `srx-ui` (`ADR-0001`, `ADR-0007`, `ADR-0008`).
* **Counter-messaging:** Replace `AGPL-3.0` desktop-only editors with a permissive `MIT` ADE that offers crash-isolated `srxd` daemons, `Seatbelt`/`Landlock`/`Cedar` sandboxes, CoW worktrees, and blind `srx-oracle` gates.

---

## How Sharbh Surpasses or Uses This

### What Makes Athas Effective Today

* Shows clear gains from rewriting Tauri/React editors into pure Rust and `gpui` (`3,359` stars, `v0.21.3`).
* Connects multiple coding CLIs and local `Ollama` cleanly through the open `ACP` protocol.
* Supports local, Docker, SSH, and cloud sandbox targets (`E2B`, `Daytona`, `Boat`) inside one lightweight editor.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Permissive `MIT` core across six surfaces:** Ships `MIT` pure-Rust clients across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV (`ADR-0001`).
* **Decoupled `srxd` daemon:** `srx-pty` and `srx-editor` survive UI crashes, upgrades, and SSH disconnects across every client surface.
* **Built-in kernel sandboxes and orchestration:** Enforces `Seatbelt`, `Landlock`, `seccompiler`, and `Cedar` policies locally before optional microVMs, paired with CoW worktrees, `ChangeId` stacked diffs, and blind `srx-oracle` gates (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing blocking permissive embedding and clean adoption.
* Desktop-only reach lacking TUI, Web, Mobile, Tablet, or TV clients.
* Window-bound terminal lifetimes without first-class multi-agent DAG orchestration.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Athas.

---

## Primary Sources

* [athasdev/athas GitHub repository](https://github.com/athasdev/athas)
* [Athas Releases (`v0.21.3`)](https://github.com/athasdev/athas/releases)
* [Athas Website](https://athas.dev/)

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [ACP Dossier](../acp/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
