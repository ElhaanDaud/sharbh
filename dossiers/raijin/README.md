# Raijin

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [raijin-hq/raijin](https://github.com/raijin-hq/raijin)
* **Access & License:** **Unverified / `NOASSERTION`** (license terms undetermined upstream; zero code, shader, completion, or template reuse permitted)
* **Language / Stack:** **Rust** (Edition 2024, Cargo resolver 3, `1.94+`), custom **`Inazuma`** GPU UI framework, **Nushell** structured output
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`raijin`** (`raijin-hq/raijin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `raijin-hq/raijin` | stars `4` | pushed `2026-04-22` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Terminal-first launcher configured via `~/.config/raijin/config.toml`. |
| **TUI** | None | Renders custom GPU block grids instead of a terminal-based SSH client. |
| **Desktop GUI** | Native | Custom **`Inazuma`** GPU-accelerated desktop terminal workspace. |
| **IDE** | None | Focuses on structured command blocks rather than a full code editor or LSP host. |
| **Web** | None | No browser client or `wasm32` build ships upstream. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **TOML config file:** Reads user preferences and terminal layout options from `~/.config/raijin/config.toml`.
* **Compiled-in completions:** Embeds `715` CLI completion definitions directly inside the compiled binary.
* **Context chips:** Ships `97` compiled-in context chips to avoid external plugin startup overhead.
* **TUI-aware block mode:** Runs full-screen TUI apps inside structured command blocks while preserving scrollback.

---

## Core Concepts & Technical Mechanisms

Raijin (`raijin-hq/raijin`) is an experimental Rust terminal (`4` stars, Edition 2024, Cargo resolver 3) built on the custom **`Inazuma`** GPU UI framework. Its license is unverified (`NOASSERTION`), so Sharbh studies only public observable UX concepts under strict clean-room rules.

* **Per-command GPU block grids:** Renders each shell command and its output as an independent GPU-accelerated block inside the canvas.
* **Custom `Inazuma` GPU engine:** Replaces DOM or CPU-bound terminal render paths with a bespoke Rust GPU UI stack.
* **Nushell structured tables:** Parses and renders native Nushell tables and records without flattening data into plain text.
* **TUI-aware block mode:** Contains interactive full-screen TUI applications inside structured blocks while preserving scrollback history.
* **Compiled-in context chips:** Bundles `97` built-in context chips into the binary to eliminate plugin load delays.
* **Compiled-in CLI completions:** Embeds `715` CLI completion definitions directly in Rust rather than sourcing shell scripts.
* **Modern Rust baseline:** Targets Rust Edition 2024, Cargo resolver 3, and `1.94+` toolchain features.
* **Unverified license risk:** Missing SPDX license declaration (`NOASSERTION`) blocks code reuse, forks, and Cargo intake.
* **Bespoke UI maintenance cost:** Custom `Inazuma` framework multiplies accessibility, IME, and multi-platform upkeep burden.
* **Static completion churn:** Hard-coding `715` CLI specs ties every flag update to a full binary recompile and release.

```mermaid
flowchart LR
    Cfg["~/.config/raijin/config.toml"] --> Core["Raijin (Rust Edition 2024 / NOASSERTION)"]
    Core --> Inazuma["Inazuma Custom GPU UI Engine"]
    Inazuma --> Blocks["Per-Command Block Grids + TUI Mode"]
    Core --> Nu["Nushell Structured Tables"]
    Core --> Static["97 Context Chips + 715 Static Completions"]
    Sharbh["Sharbh srx-ui (MIT + Six Surfaces + Dynamic Completion Specs)"] -.supersedes.-> Core
```

---

## Release Notes and Feature Evolution

* **Snapshot (verified `2026-12-20`, `4` stars):** Last pushed `2026-04-22` with no verified permissive SPDX release tag.
* **Toolchain alignment:** Targets Rust Edition 2024, Cargo resolver 3, and `1.94+`.
* **License status:** Remains `NOASSERTION`; zero code or assets may enter Sharbh.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `~/.config/raijin/config.toml` | Config | User terminal and block settings | `.srx/config.toml` with fail-closed defaults |
| `Inazuma` GPU canvas | Rendering | Custom single-platform GPU toolkit | Six-surface `srx-ui` (`gpui` / `Ratatui` / `wasm32`) |
| Command blocks | Terminal UX | Structured output + TUI block mode | Cross-surface structured blocks in `srx-ui` |
| Nushell tables | Data UX | Typed table/record display | Typed table renderer inside `srx-ui` |
| `97` context chips | Prompt UX | Compiled into binary | Spec-driven extensible status chips |
| `715` CLI completions | Shell UX | Compiled into binary | Versioned external completion specs |

---

## Developer Workflow Analysis

1. **Local launch:** Developer opens the desktop GPU terminal configured via `~/.config/raijin/config.toml`.
2. **Structured command execution:** Shell and Nushell commands render inside independent GPU blocks alongside `97` context chips and `715` completions.
3. **Interactive TUI apps:** Full-screen TUIs run inside TUI-aware block containers without wiping scrollback.
4. **Sharbh upgrade:** Pure-`MIT` `srx-ui` delivers structured blocks and typed tables across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV with dynamic completion schemas and full ADE orchestration (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4` GitHub stars on `raijin-hq/raijin`, pushed `2026-04-22`, license `NOASSERTION`.
* **Built-in catalog:** `97` compiled-in context chips and `715` CLI completion definitions.
* **Frame pacing and RSS:** Verified GPU frame time and idle memory footprint remain `Unmeasured`.
* **Maintenance cadence:** Last push `2026-04-22` (`~8` months stale as of `2026-12-20`).

---

## Security Posture, CVEs, and User Pain Points

* **Legal compliance blocker:** `NOASSERTION` license creates severe IP/redistribution risk; strictly clean-room concept study only.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `raijin-hq/raijin` as of `2026-12-20`.
* **Stale development cadence (pain point):** Low adoption (`4` stars) and no pushes since `2026-04-22` signal sustainability risk.
* **Bespoke toolkit debt (pain point):** Maintaining a custom GPU UI engine (`Inazuma`) slows accessibility and cross-OS parity.
* **No ADE control plane (pain point):** Lacks CoW worktrees, `ChangeId` stacked diffs, Task DAG IR, `Cedar` policies, and `srx-oracle` proofs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Modern Rust baseline (Edition 2024, resolver 3); per-command GPU blocks; native Nushell structured tables; TUI-aware block mode; zero-plugin-lag chips (`97`) and completions (`715`). |
| **Weaknesses** | Unverified `NOASSERTION` license; very small community (`4` stars); stale since `2026-04-22`; bespoke `Inazuma` toolkit burden; desktop-only reach; static completion churn. |
| **Opportunities** | Adopting structured block UX, typed table rendering, and TUI-aware scrollback preservation inside clean `MIT` `srx-ui` across six surfaces. |
| **Threats** | IP contamination if contributors accidentally borrow code/completions from `NOASSERTION` repos; high maintenance cost for bespoke UI toolkits. |

### Strategic Takeaways

* **SO:** Render structured command blocks and typed tables natively inside pure-`MIT` `srx-ui` across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **WO:** Load versioned CLI completion schemas dynamically outside binary releases so updates never require recompiles.
* **ST:** Enforce `cargo-deny` SPDX allowlists strictly in CI so zero `NOASSERTION` crates or assets enter Sharbh.
* **WT:** Never build a core product on a single-surface bespoke GPU UI toolkit without shared accessibility support.

---

## Competitive Positioning and TCO

| Dimension | `Raijin` (`NOASSERTION`) | `Warp` / `WezTerm` | `Sharbh` (`srx-ui` + `srx-pty`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `NOASSERTION` (unusable) | Proprietary / `MIT` | `MIT` core (`$0`, `cargo-deny`) | Verified clean-room |
| **UI Stack** | Custom `Inazuma` GPU | Proprietary / custom Rust | Shared `gpui` / `Ratatui` / `wasm32` | Six-surface parity |
| **Structured Output** | Blocks + Nushell tables | Warp blocks / plain text | Blocks + typed tables + diffs | Unified rendering |
| **Completions** | `715` compiled-in static | Plugins / scripts | Versioned dynamic schemas | Zero recompile churn |
| **ADE Depth** | Terminal only | Terminal only | Editor + CoW + `Cedar` + `srx-oracle` | Full ADE kernel |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Power Shell User** | View structured Nushell tables in fast command blocks. | Stale `NOASSERTION` repo, desktop-only. | Low; clean `~/.config` concepts. | Clean `MIT` blocks across six surfaces. |
| **Compliance Officer** | Block unlicensed dependencies from product binaries. | `NOASSERTION` fails legal review instantly. | Zero; zero code reused. | Audited `MIT` + `cargo-deny` gate. |
| **ADE Operator** | Pair command blocks with stacked diffs and agents. | Terminal lacks worktrees, proofs, and policies. | Zero; native `srxd` integration. | Full ADE inside `srx-ui`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious shell escape mimics block delimiter. | Block framing logic. | Authenticated `OSC 133`/`7501` boundary tokens. |
| **Tampering** | Compiled-in completion drifts and passes unsafe flags. | Manual binary updates. | Signed versioned completion schemas. |
| **Repudiation** | Unrecorded command run inside desktop terminal. | Scrollback buffer only. | Optional structured logs in `srx-audit.db`. |
| **Information Disclosure** | Structured table caches secrets in scrollback. | Local rendering only. | Pre-write `srx-redact` masking options. |
| **Denial of Service** | Massive structured table exhausts GPU VRAM. | GPU block grid renderer. | Bounded virtualized rows and ring buffers. |
| **Elevation of Privilege** | Unsandboxed shell executes untrusted commands. | Standard host user rights. | `srx-sandbox` + `Cedar` isolation per session. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **License contamination from `NOASSERTION`** | Critical | Low | Legal violation inside `MIT` core | `cargo-deny` / license scan | Zero copied code, shaders, or specs. |
| **Static completion breaks on CLI upgrade** | Low | High | Bad tab-completion suggestions | User report | External versioned schema refresh. |
| **Upstream project stalls permanently** | Medium | High | Unfixed platform/OS bugs | Stale commit date | Pure-`MIT` actively maintained `srx-ui`. |
| **Custom GPU toolkit breaks accessibility** | Medium | Medium | Screen-reader/IME failures | Platform test | Standard accessible toolkit layer. |
| **Large TUI app corrupts block scrollback** | Low | Medium | Garbled history panel | Visual glitch | Strict `OSC 133` + `alacritty_terminal` state. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Experimental Rust and Nushell power users on desktop who want GPU-accelerated command blocks with zero plugin startup delay. |
| **Positioning & Messaging** | Modern Rust Edition 2024 terminal (`raijin-hq/raijin`) built on the custom `Inazuma` GPU engine with Nushell structured tables, `97` context chips, and `715` built-in completions. |
| **Distribution & Acquisition Channels** | Niche GitHub discovery (`raijin-hq/raijin`, `4` stars, pushed `2026-04-22`) with local `~/.config/raijin/config.toml` setup and `Undisclosed` binary release channels. |
| **Pricing, Packaging & Monetization** | **Unverified (`NOASSERTION`)** repository license; commercial pricing, distribution terms, and monetization plans remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-plugin-lag desktop launch appeals to terminal tinkerers, though missing SPDX terms and stale commits halt viral team adoption. |
| **Ecosystem, Partnerships & Moats** | Integrates Nushell structured record rendering and TUI-aware block scrollback, yet lacks IDE, Web, Mobile, or community plugin moats. |
| **Retention, Expansion & Risks** | Legal `NOASSERTION` blocker, `~8`-month inactivity since `2026-04-22`, bespoke `Inazuma` accessibility debt, and static recompile churn for `715` completions severely limit viability. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Win Nushell and structured-block terminal users blocked by `NOASSERTION` legal compliance failures, stale maintenance (`2026-04-22`), or desktop-only reach.
* **Migration & proof-of-value:** Deliver structured command blocks, typed tables, and `OSC 133` TUI containment natively in clean-room `MIT` `srx-ui` + `srx-pty` across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0001`).
* **Counter-messaging:** Pair `cargo-deny`-verified `MIT` licensing and dynamic external completion schemas with `srx-editor`, CoW worktrees, `Cedar` policies, and `srx-oracle`—copying zero code or assets from Raijin.

---

## How Sharbh Surpasses or Uses This

### What Makes Raijin Effective Today

* Targets modern Rust (Edition 2024, Cargo resolver 3, `1.94+`) for fast GPU block rendering.
* Pairs per-command block grids with native Nushell structured tables and TUI-aware block containment.
* Removes plugin startup lag using compiled-in context chips (`97`) and CLI completions (`715`).

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Verified `MIT` license boundary:** Ships auditable `MIT` Rust code checked by `cargo-deny` across all transitive crates (`ADR-0001`).
* **Six-surface structured blocks:** Exposes command blocks and typed tables across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV with dynamic external completion schemas.
* **Complete ADE plane:** Couples `srx-ui` blocks with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` policies, and blind `srx-oracle` proofs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unverified `NOASSERTION` licensing blocking safe adoption and auditability.
* Single-surface bespoke GPU rendering omitting TUI, Web, Mobile, Tablet, and TV.
* Clean-room boundary: Sharbh copies zero source code, shaders, completions, or templates from Raijin.

---

## Primary Sources

* [raijin-hq/raijin GitHub repository](https://github.com/raijin-hq/raijin)
* [Nushell Structured Data Documentation](https://www.nushell.sh/)
* [Cargo Editions and Resolver Reference](https://doc.rust-lang.org/cargo/reference/resolver.html)

---

## Cross-References

* [Warp Dossier](../warp/README.md)
* [WezTerm Dossier](../wezterm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
