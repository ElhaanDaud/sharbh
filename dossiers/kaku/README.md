# Kaku

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [tw93/Kaku](https://github.com/tw93/Kaku) (`brew install --cask kaku`, [kaku.fun](https://kaku.fun))
* **Access & License:** Open-source, **MIT** (customized WezTerm fork)
* **Language / Stack:** **Rust** (WezTerm core + Metal GPU), embedded **Lua** (`kaku.lua`), zsh shell kit
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`kaku`** (`tw93/Kaku`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tw93/Kaku` | SPDX `MIT` | release `V0.33.0` | stars `6,320` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kaku`, `kaku ai`, `kaku chat`, `kaku remote`, `kaku init`, `kaku doctor`, and `kaku cli` pane automation. |
| **TUI** | Partial | Bundles optional `Yazi` and `Lazygit` shortcuts inside PTY panes; no standalone SSH TUI. |
| **Desktop GUI** | Native (macOS only) | Metal-accelerated WezTerm fork for macOS; no Linux or Windows build. |
| **IDE** | None | Terminal workspace only; no integrated code editor or LSP client exists. |
| **Web** | Partial | `kaku remote` streams local terminal sessions into a browser link. |
| **Mobile** | None | README points to separate app `Clam` (`clam.day`). |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in LLM assistant:** `kaku ai` reads `assistant.toml` for BYO LLM keys; `Cmd+Shift+E` suggests fixes for failed commands; `# <description>` translates text into shell commands.
* **Shared chat store:** `Cmd+L` and `kaku chat` share one local conversation history across panes.
* **Tool shortcuts & alerts:** Launches `Yazi` (`Cmd+Shift+Y`) and `Lazygit` (`Cmd+Shift+G`), with `Claude Code` attention alerts in the top-right bar.
* **Sibling ecosystem:** README lists sibling tools `tw93/Waza`, `tw93/Kami`, and `Clam` (`clam.day`).

---

## Core Concepts & Technical Mechanisms

Kaku (`tw93/Kaku`, `6,315` stars) is an `MIT` macOS-only Metal-accelerated WezTerm fork with zero-config presets, embedded `kaku.lua` compatibility, optional `Yazi`/`Lazygit` shortcuts, `kaku ai`/`kaku chat` helpers, agent status alerts, and `kaku remote` browser links.

* **Zero-config WezTerm preset:** Bundles JetBrains Mono, auto light/dark theme sync, zsh completion, syntax highlighting, and `kaku.lua` compatibility.
* **Native splits & restore:** Supports tabs/splits (`Cmd+D`), session/CWD restore, right-click pane menus, and clickable wrapped URLs (`Cmd+Click`).
* **Integrated tool shortcuts:** Launches `Yazi` (`Cmd+Shift+Y`) and `Lazygit` (`Cmd+Shift+G`) directly inside terminal panes.
* **Agent status & AI Tools Config:** Top-right bar displays agent status and `Claude Code` attention alerts, covering `Claude Code`, `Codex`, `Gemini CLI`, `Copilot CLI`, and `Kimi Code`.
* **Built-in LLM helpers (`kaku ai`):** Reads `assistant.toml` for BYO keys, offers `Cmd+Shift+E` error fixes, and translates `# <description>` into shell commands.
* **Shared local chat (`kaku chat`):** `Cmd+L` opens one shared local conversation history across all terminal panes.
* **Remote attach & scripting:** `kaku remote` shares sessions via browser link while `kaku init`, `kaku doctor`, and `kaku cli` handle diagnostics and pane handoffs.
* **macOS-only lock-in:** Metal packaging excludes Linux, Windows, SSH TUI, Mobile, Tablet, and TV users completely.
* **Window-bound PTY lifetime:** WezTerm window owns child shells instead of a crash-isolated `<15 MB` daemon surviving UI restarts.
* **Embedded Lua attack surface:** Retaining `kaku.lua` widens runtime scripting risk and diverges from declarative `.srx/config.toml` defaults.

```mermaid
flowchart LR
    Cfg["kaku.lua + assistant.toml + zsh Kit"] --> WT["Kaku (macOS WezTerm Fork / Metal GPU)"]
    WT --> Panes["Splits (Cmd+D) + Yazi + Lazygit + Cmd+Click URLs"]
    WT --> AI["kaku ai (Cmd+Shift+E / #) + kaku chat (Cmd+L) + Agent Alerts"]
    WT --> Rem["kaku remote (Browser Link) + kaku cli"]
    Sharbh["Sharbh srx-ui (6 Surfaces + <15 MB srxd + Zero Lua + iroh QR)"] -.supersedes.-> WT
```

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `6,315` stars):** Active `MIT` macOS terminal pushed `2026-12-19` with zero tagged SPDX release snapshot recorded in API metadata.
* **Ecosystem growth:** Connected to sibling projects `tw93/Waza`, `tw93/Kami`, and `Clam`.
* **CLI ergonomics:** Expanded helper suite across `kaku init`, `kaku doctor`, `kaku cli`, `kaku ai`, `kaku chat`, and `kaku remote`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Cmd+D` / `Cmd+Click` | Terminal | Splits panes / opens wrapped URLs | Cross-OS splits + `INV-SURF-24` URLs |
| `Cmd+Shift+Y` / `Cmd+Shift+G` | Shortcuts | Launches `Yazi` / `Lazygit` | Built-in file tree & `ChangeId` UI |
| `Cmd+Shift+E` / `#` | AI helper | Fix failed cmd / text-to-shell | `srx-agent` inline suggestions |
| `Cmd+L` / `kaku chat` | Chat | Shared pane history (`assistant.toml`) | `srx-memory` + `srx-llm` HUD |
| `kaku.lua` | Config | Embedded Lua script config | Declarative `.srx/config.toml` (no Lua) |
| `kaku remote` | Remote | Browser link session share | `srx share --qr` (`iroh` QUIC E2EE) |

---

## Developer Workflow Analysis

1. **Zero-config install:** macOS developer installs `brew install --cask kaku` and runs `kaku init` / `kaku doctor`.
2. **Everyday shell & AI:** Developer uses `Cmd+D` splits, `Yazi`/`Lazygit` shortcuts, `Cmd+Shift+E` error fixes, `#` translation, and `kaku chat` (`Cmd+L`).
3. **Remote peek:** Developer shares active panes over `kaku remote` or watches `Claude Code` alerts in the top-right bar.
4. **Sharbh upgrade:** Pure-`MIT` `srx` brings six-surface parity (macOS/Linux/Windows/SSH TUI/Web/Mobile/Tablet/TV), `<15 MB` crash-isolated `srx-pty`, declarative `.srx/config.toml` (zero Lua), `INV-SURF-24` link safety, and `iroh` QUIC E2EE sharing (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `6,315` GitHub stars on `tw93/Kaku`, pushed `2026-12-19`, SPDX `MIT`.
* **Agent tools covered:** `5` named CLIs in AI Tools Config (`Claude Code`, `Codex`, `Gemini CLI`, `Copilot CLI`, `Kimi Code`).
* **Idle Metal RSS:** Exact memory footprint of WezTerm fork plus Lua runtime remains `Unmeasured`.
* **Remote link latency:** Browser RTT for `kaku remote` remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Embedded Lua risk (pain point):** Executable `kaku.lua` configs broaden supply-chain/script attack surfaces compared with declarative configs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `tw93/Kaku` as of `2026-12-20`.
* **Window-bound PTY drop (pain point):** Closing or crashing the terminal app terminates live coding agents and shells immediately.
* **Link safety gap (pain point):** Clickable wrapped URLs (`Cmd+Click`) require Punycode/`OSC 8` spoofing guards (`INV-SURF-24`).
* **Browser relay link risk (pain point):** `kaku remote` lacks E2E-encrypted `iroh` QUIC device pairing and `Cedar` gates.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Polished zero-config macOS WezTerm UX (`6,315` stars, `MIT`); JetBrains Mono + auto theme sync; practical `Cmd+Shift+E`/`#`/`kaku chat` helpers; `kaku doctor`/`init`/`cli`; `Yazi`/`Lazygit` shortcuts. |
| **Weaknesses** | macOS-only lock-in; window-bound PTY lifetime; embedded `kaku.lua` runtime; lacks `INV-SURF-24` link guards, `srx-editor`, CoW worktrees, `Cedar`, and `srx-oracle`; separate `Clam` mobile app. |
| **Opportunities** | Delivering zero-config polish, `Cmd+Shift+E` inline fixes, and `kaku doctor`-style diagnostics natively across all six surfaces with zero Lua. |
| **Threats** | WezTerm upstream divergence increasing fork upkeep; macOS-only scope limiting adoption across Linux/Windows/SSH engineering teams. |

### Strategic Takeaways

* **SO:** Ship zero-config sensible defaults, `srx doctor` diagnostics, and inline error-fix suggestions across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **WO:** Keep live PTYs inside crash-isolated `<15 MB` `srx-pty` daemons supporting `OSC 133`, `OSC 7501`, `OSC 7577`, and `INV-SURF-24` Punycode/`OSC 8` link safety.
* **ST:** Replace embedded Lua scripting and plain browser links with declarative `.srx/config.toml` and `srx share --qr` (`iroh` QUIC E2EE, `ADR-0006`).
* **WT:** Never tie a core terminal product to macOS-only builds or window-owned PTY lifetimes.

---

## Competitive Positioning and TCO

| Dimension | `Kaku` (`tw93/Kaku`) | `WezTerm` | `Sharbh` (`srx-ui` + `srx-pty`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`, macOS only) | `MIT` (`$0`, cross-OS) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | WezTerm + Lua (macOS) | Cross-OS WezTerm + Lua | `<15 MB` `srxd` + native UI | Low native RSS |
| **Offline / Air-Gap** | Local + BYO `assistant.toml` | Fully offline local | Full `AirgapLocal` default | Zero cloud needed |
| **Config Safety** | Executable `kaku.lua` | Executable `wezterm.lua` | Declarative `.srx/config.toml` | Zero Lua runtime |
| **Surfaces** | CLI, Desktop (macOS), Web link | Desktop + mux CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS Dev** | Open a gorgeous, zero-config AI terminal fast. | App crash kills live agents; no Windows/Linux. | Low; clean defaults transfer. | Cross-OS zero-config `srx`. |
| **Remote / SSH Dev** | Keep agent panes alive and share safely via phone. | Separate `Clam` app & plain browser links. | Low; standard VT workflow. | `srx share --qr` (`iroh` E2EE). |
| **Security Engineer** | Avoid executable Lua configs & spoofed URLs. | `kaku.lua` & unguarded `Cmd+Click`. | Zero; declarative TOML. | `.srx/config.toml` + `INV-SURF-24`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `OSC 8` URL spoofs clicked destination. | Clickable wrapped URLs. | `INV-SURF-24` Punycode/`OSC 8` verification. |
| **Tampering** | Malicious `kaku.lua` alters terminal behavior. | Local config ownership. | Declarative committed-`HEAD` `.srx/config.toml`. |
| **Repudiation** | Disputed shell fix run from `kaku ai`. | Local `kaku chat` history. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | `assistant.toml` BYO key leaked to agent pane. | Local config file only. | Brokered keys inside `srx-proxy --broker`. |
| **Denial of Service** | Heavy `kaku remote` output floods browser tab. | Local session streaming. | Backpressure ring buffers + frame pacing. |
| **Elevation of Privilege** | Unconfined wrapped CLIs alter host files. | Host user shell perms. | `srx-sandbox` + `Cedar` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Terminal window crash kills agent** | High | Medium | Lost live shell and work | App exit | Crash-isolated `<15 MB` `srx-pty` daemon. |
| **Phishing link clicked via `OSC 8`** | High | Medium | Credential theft in browser | Visual trick | `INV-SURF-24` Punycode/`OSC 8` confirmation. |
| **WezTerm fork falls behind upstream** | Low | Medium | Delayed macOS/font fixes | Version lag | Trait-wrapped `alacritty_terminal` core. |
| **Linux/Windows teammate excluded** | Medium | High | Split team terminal setup | Missing build | Cross-OS pure-Rust `srx` binaries. |
| **Unsafe `#` translation executed blind** | Medium | Medium | Broken local command | Non-zero exit | Preview + `srx-sandbox` + human confirm. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS developers and AI terminal power users who want a ready-made WezTerm setup with `Claude Code` alerts and quick shell helpers. |
| **Positioning & Messaging** | Zero-config `MIT` macOS Metal terminal (`V0.33.0`) that bundles JetBrains Mono, `Yazi`/`Lazygit` shortcuts, `kaku ai`, `kaku chat`, and `kaku remote`. |
| **Distribution & Acquisition Channels** | Homebrew (`brew install --cask kaku`), GitHub momentum (`tw93/Kaku`, `6,320` stars), `kaku.fun` portal, and cross-links with `tw93/Waza`, `tw93/Kami`, and `Clam`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source cask (`$0`). Users supply own `assistant.toml` API keys; commercial monetization or paid companion tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Instant single-command onboarding: install cask, run `kaku init` and `kaku doctor`, use `Cmd+Shift+E` fixes and `Cmd+L` chat, and share panes via `kaku remote`. |
| **Ecosystem, Partnerships & Moats** | Pre-configured `kaku.lua` compatibility, built-in zsh kit, `5`-CLI AI Tools Config alerts, and familiar `Cmd+D` splits lower WezTerm setup friction. |
| **Retention, Expansion & Risks** | Daily shell habits and `kaku.lua` customization lock in macOS users. Risks include macOS-only scope, window-bound PTY drops, Lua script risk, and missing `OSC 8` guards. |

### Sharbh Counter-GTM Playbook

* Trigger displacement among cross-OS teams (Linux, Windows, SSH) and macOS power users burned when a terminal window crash kills active `Claude Code` or `Codex` sessions.
* Deliver immediate zero-config parity via `<15 MB` crash-isolated `srx-pty` (`OSC 133`, `OSC 7501`, `OSC 7577`) and declarative `.srx/config.toml` (zero Lua). Add `INV-SURF-24` Punycode/`OSC 8` verification and `srx share --qr` over `iroh` QUIC E2EE (`ADR-0001`, `ADR-0006`).
* Counter-message on cross-platform reach and security: one `MIT` Rust binary spans CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV. Sharbh enforces `Cedar` confinement instead of macOS-only WezTerm forks and executable `kaku.lua`.

---

## How Sharbh Surpasses or Uses This

### What Makes Kaku Effective Today

* Gives macOS developers a fast, zero-config WezTerm fork with JetBrains Mono, theme sync, splits, and session restore (`6,315` stars, `MIT`).
* Adds practical inline AI helpers (`Cmd+Shift+E`, `#` translation, `kaku chat`) and `Claude Code` attention alerts directly inside the terminal.
* Simplifies onboarding with `kaku init`, `kaku doctor`, `kaku cli`, and optional `Yazi`/`Lazygit` shortcuts.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Six-surface pure-Rust parity:** Ships `MIT` binaries for macOS, Linux, Windows, SSH TUI (`Ratatui`), Web, Mobile, Tablet, and TV (`ADR-0001`).
* **Crash-isolated PTY daemon (`srx-pty`):** Keeps `<15 MB` base RSS live across UI crashes/upgrades with `OSC 133`, `OSC 7501`, `OSC 7577`, and `INV-SURF-24` Punycode/`OSC 8` link safety.
* **Zero Lua + E2E remote attach:** Uses declarative `.srx/config.toml` defaults and `srx share --qr` over `iroh` QUIC E2EE (`ADR-0006`), unified with `srx-editor`, CoW worktrees, `Cedar`, and blind `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit

* macOS-only binary distribution omitting Linux, Windows, SSH TUI, Mobile, Tablet, and TV.
* Embedded Lua scripting runtime beside declarative configuration files.
* Window-bound PTY lifetimes terminating live agents on exit or crash.
* Unconfined external CLI wrappers lacking `Cedar` policy or `INV-SURF-24` link guards.
* Clean-room boundary: Sharbh copies zero source code, assets, or prompts from Kaku.

---

## Primary Sources

* [tw93/Kaku GitHub repository](https://github.com/tw93/Kaku)
* [Kaku Website](https://kaku.fun/)
* [WezTerm Documentation](https://wezfurlong.org/wezterm/)

---

## Cross-References

* [WezTerm Dossier](../wezterm/README.md)
* [Canario Dossier](../canario/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [VibeTunnel Dossier](../vibetunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
