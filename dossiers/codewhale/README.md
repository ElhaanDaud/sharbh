# Codewhale

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [codewhale-hq/Codewhale](https://github.com/codewhale-hq/Codewhale) (crates.io `codewhale-cli`, npm `codewhale`; formerly `deepseek-tui`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** workspace (`crates/cli`, `crates/tui`, `crates/engine`, `crates/sandbox`), **`Ratatui`**, **`Seatbelt`**, **`Bubblewrap`**, **`Landlock`**, **`MCP`**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`codewhale`** (`codewhale-hq/Codewhale`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `codewhale-hq/Codewhale` | SPDX `MIT` | release `v0.10.5` | stars `41,300` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive CLI plus headless `codewhale exec` mode for scripting and CI. |
| **TUI** | Full | Rich full-screen `Ratatui` terminal UI with sub-agent fleet views. |
| **Desktop GUI** | Native | Signed macOS (Apple Silicon & Intel) and Linux (AppImage & `apt`) desktop apps. |
| **IDE** | None | Agent workspace only; no full LSP code editor or symbol debugger exists. |
| **Web** | Partial | Workspace includes web UI components for remote browser views. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Opt-in Linux `Bubblewrap`:** `crates/sandbox` runs `landlock.rs` plus `bwrap.rs` (when `prefer_bwrap` is set) and `process_hardening.rs`.
* **Headless automation:** Ships `codewhale exec` for non-interactive pipeline execution.
* **Credential path guards:** Blocks reads of `~/.ssh`, `~/.aws`, and `.env` files inside sandbox mode.
* **Session receipts & rollback:** Logs file edits, commands, exit codes, web requests, `MCP` calls, sub-agents, approvals, and token costs with undo.

---

## Core Concepts & Technical Mechanisms

Codewhale (`codewhale-hq/Codewhale`, `41,289` stars, formerly `deepseek-tui`) is an `MIT` Rust coding agent workspace (`crates/cli`, `crates/tui`, `crates/engine`, `crates/sandbox`) pairing multi-provider support, session receipts, undo/rollback, sub-agent fleets, and native `Seatbelt`/`Bubblewrap`/`Landlock` sandboxes.

* **Multi-provider Rust engine:** Supports `OpenAI`, `Anthropic`, `DeepSeek`, `Ollama`, and custom endpoints from one Rust core.
* **OS sandbox crate (`crates/sandbox`):** Runs `seatbelt.rs` on macOS and `landlock.rs`, `bwrap.rs` (`prefer_bwrap`), and `process_hardening.rs` on Linux.
* **Sensitive credential guards:** Denies sandboxed reads of `~/.ssh`, `~/.aws`, and local `.env` files automatically.
* **Detailed session receipts:** Records modified files, shell commands, exit codes, web requests, `MCP` calls, sub-agent actions, approvals, and token costs.
* **Turn undo and rollback:** Structured snapshots let operators rewind failed workspace edits quickly.
* **Sub-agent fleets & `MCP`:** Coordinator spawns parallel sub-agents and loads external tools through `MCP` plugins.
* **Signed multi-surface builds:** Publishes signed macOS (arm64/x64) and Linux (AppImage/`apt`) apps alongside `Ratatui` TUI and `crates.io` CLI.
* **No Windows OS sandbox:** `crates/sandbox` omits a native Windows backend, falling back to prompt-based approvals.
* **Coarse Full-Access toggle:** Binary Full Access vs sandbox modes miss fine-grained argument-scoped `Cedar` ABAC policies.
* **Unblinded receipts & missing IDE:** Receipts audit history well yet omit blind `srx-oracle` proofs, `ropey` editing, CoW worktrees, and `ChangeId` stacks.

```mermaid
flowchart LR
    UI["CLI / codewhale exec / Ratatui TUI / Desktop / Web"] --> Eng["crates/engine (Multi-Provider + Sub-Agents + MCP)"]
    Eng --> SB["crates/sandbox (seatbelt.rs / landlock.rs / bwrap.rs / No Win)"]
    Eng --> Rcpt["Session Receipts (Files / Cmds / Costs / Undo)"]
    Sharbh["Sharbh srxd (blake3 Merkle + Blind srx-oracle + Win Parity + Cedar)"] -.supersedes.-> Eng
```

---

## Release Notes and Feature Evolution

* **`v0.10.5` (verified `2026-12-20`, `41,289` stars):** Widely adopted `MIT` Rust release pushed `2026-12-20` with signed desktop builds and sandbox receipts.
* **Rebrand history:** Evolved from `deepseek-tui` into multi-provider `Codewhale` (`codewhale-cli` on `crates.io`, `codewhale` on `npm`).
* **Desktop expansion:** Added signed macOS (Intel & Apple Silicon) and Linux (`AppImage` & `apt`) distributions.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Crate | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `crates/sandbox` | Isolation | `seatbelt.rs`, `landlock.rs`, `bwrap.rs` | `srx-sandbox` + Windows `AppContainer` |
| `prefer_bwrap` | Linux option | Switches to `bubblewrap` isolation | Unified `Landlock`/`seccomp`/microVM |
| `codewhale exec` | CLI | Headless non-interactive execution | `srx exec` inside `srxd` |
| Session receipts | Audit | Logs edits, cmds, web, `MCP`, cost | `blake3` Merkle + `DSSE` receipts |
| Undo / rollback | Recovery | Rewinds failed session edits | Zero-copy `srx-vcs` `ChangeId` rollback |
| Sub-agent fleets | Orchestration | Coordinator spawns parallel workers | Typed `srx-kernel` DAG + CoW |

---

## Developer Workflow Analysis

1. **Install & pick provider:** Developer installs via `cargo`, `npm`, or signed macOS/Linux package and connects `OpenAI`, `Anthropic`, `DeepSeek`, or `Ollama`.
2. **Execute in sandbox:** `codewhale` runs turns inside `crates/sandbox` (blocking `~/.ssh`, `~/.aws`, `.env`), recording full session receipts.
3. **Inspect or rewind:** Operator reviews costs, `MCP` calls, and exit codes in receipts or rolls back broken turns cleanly.
4. **Sharbh upgrade:** `srxd` signs immutable `blake3` Merkle receipts, adds Windows `AppContainer` parity, enforces `Cedar` ABAC instead of Full-Access toggles, and validates patches with blind `srx-oracle` across six surfaces (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `41,289` GitHub stars on `codewhale-hq/Codewhale`, release `v0.10.5`, pushed `2026-12-20`, SPDX `MIT`.
* **Providers & crates:** `4+` named model providers (`OpenAI`, `Anthropic`, `DeepSeek`, `Ollama`) across `4` core crates (`cli`, `tui`, `engine`, `sandbox`).
* **Idle RSS & startup latency:** Exact resident memory across `Ratatui` TUI and signed desktop apps remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong default credential guard:** Blocking `~/.ssh`, `~/.aws`, and `.env` inside `crates/sandbox` raises baseline safety sharply.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `codewhale-hq/Codewhale` `v0.10.5` as of `2026-12-20`.
* **Windows sandbox gap (pain point):** Windows falls back to prompt-based approvals, triggering alert fatigue and weaker containment.
* **Binary Full-Access mode (pain point):** Lacks granular path/arg/domain-scoped `Cedar` ABAC policies.
* **Unblinded verification (pain point):** Session receipts prove what happened, not whether hidden holdout tests pass.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`41,289` stars, `v0.10.5`, `MIT`); high-signal session receipts + undo/rollback; real `Seatbelt`/`Landlock`/`Bubblewrap` sandboxes blocking `~/.ssh`/`~/.aws`/`.env`; signed macOS/Linux apps; `Ratatui` TUI. |
| **Weaknesses** | Missing Windows OS sandbox; coarse Full-Access vs sandbox toggle; lacks `ropey` editor, `ChangeId` stacked diffs, CoW worktrees, blind `srx-oracle`, Mobile, Tablet, and TV. |
| **Opportunities** | Combining `Codewhale`-grade session receipts and rollback UX with `blake3` Merkle chains, `Cedar` ABAC, Windows `AppContainer`, and blind `srx-oracle`. |
| **Threats** | Prompt fatigue on Windows driving users to disable safety gates; ADE-integrated harnesses absorbing standalone CLI/TUI agents. |

### Strategic Takeaways

* **SO:** Make rich session receipts (files, commands, exits, `MCP`, approvals, costs) immutable `blake3` Merkle + `DSSE` records in `srx-audit.db`.
* **WO:** Deliver true Windows `AppContainer`/`WFP` parity alongside macOS `Seatbelt` and Linux `Landlock`/`seccomp` (`ADR-0007`).
* **ST:** Replace binary Full-Access toggles with path-, argument-, and domain-scoped `Cedar` ABAC policies and blind `srx-oracle` checks.
* **WT:** Never fall back silently to prompt-only approval on Windows without explicit reduced-isolation warnings.

---

## Competitive Positioning and TCO

| Dimension | `Codewhale` (`v0.10.5`) | `jcode` (`v1.11.7`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Pure Rust (`Unmeasured`) | `10–30 MB`/session (reported) | `<15 MB` base `srxd` | Low native RSS |
| **Offline / Air-Gap** | `Ollama` + local sandbox | Local daemon | Full `AirgapLocal` default | Zero cloud needed |
| **OS Sandbox Parity** | macOS + Linux (no Win) | None default | macOS + Linux + Win + `WASI 0.3` | All 3 desktop OSes |
| **Surfaces** | CLI, TUI, Desktop, partial Web | CLI + `Ratatui` TUI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Agent Dev** | Audit costs, commands, and roll back bad turns. | No `ChangeId` stacks or blind oracle proofs. | Low; standard `MCP` + providers. | Signed receipts + `srx-oracle`. |
| **Windows Engineer** | Run sandboxed Rust agents on Windows safely. | Missing Windows backend -> prompt fatigue. | Zero; native `AppContainer`. | Cross-OS `srx-sandbox`. |
| **Team Tech Lead** | Monitor receipts and approvals from Mobile/Web. | No Mobile, Tablet, or TV clients. | Low; open `ACP v2` streams. | Six-surface `iroh` P2P UI. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `MCP` plugin spoofs receipt fields. | Engine records `MCP` calls. | Sign receipts with daemon `DSSE` keys. |
| **Tampering** | Compromised session alters prior local receipts. | Structured session log files. | `blake3` Merkle chain in `srx-audit.db`. |
| **Repudiation** | Disputed Full-Access override during incident. | Approval recorded in receipt. | Biometric-signed `Cedar` grant trail. |
| **Information Disclosure** | Windows agent reads `~/.ssh` or `.env`. | Blocked on macOS/Linux only. | Enforce Windows `AppContainer` + brokered keys. |
| **Denial of Service** | Unbounded sub-agent fleet burns API budget. | Cost logged in receipts. | Hard `srx-llm` 5-breaker budget cap. |
| **Elevation of Privilege** | Full-Access mode bypasses all path guards. | Separate opt-in toggle. | Eliminate coarse bypass; use scoped `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Windows user clicks through prompt fatigue** | High | High | Unintended secret/file access | Audit log | Native `AppContainer` + `Cedar` rules. |
| **Receipt log lacks tamper evidence** | Medium | Low | Weak post-incident forensics | Hash check | `blake3` Merkle + `DSSE` signing. |
| **Sub-agent modifies shared checkout** | Medium | Medium | Conflicting edits in fleet | Undo diff | Dedicated CoW worktree per worker. |
| **Missing `bwrap` falls back silently** | Low | Medium | Slightly different Linux isolation | Preflight probe | Report active tier clearly in HUD. |
| **High-cost sub-agent finishes without tests** | High | Medium | Plausible bug committed | Manual check | Blind `srx-oracle` gate ahead of merge. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first Rust developers, multi-provider CLI agent operators, and macOS/Linux engineers who demand auditable session receipts and undo. |
| **Positioning & Messaging** | Positions `Codewhale` (`v0.10.5`, `41,300` stars) as an open `MIT` multi-provider agent (`OpenAI`, `Anthropic`, `DeepSeek`, `Ollama`) with native OS sandboxes. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`codewhale-hq/Codewhale`), `crates.io` (`codewhale-cli`), `npm` (`codewhale`), and signed macOS (`arm64`/`x64`) plus Linux (`AppImage`/`apt`) installers. |
| **Pricing, Packaging & Monetization** | Ships completely free under `MIT` (`$0` software cost, BYO provider API keys or local `Ollama`); commercial revenue or paid tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction CLI/desktop install lets users inspect costs, commands, and `MCP` receipts immediately and rewind bad turns cleanly. |
| **Ecosystem, Partnerships & Moats** | Builds community trust through rebrand reach (formerly `deepseek-tui`), `Ratatui` TUI ergonomics, `crates/sandbox` credential guards, and `MCP` plugins. |
| **Retention, Expansion & Risks** | Retains users via transparent receipts and sub-agent fleets, but exposes Windows operators to prompt fatigue and lacks a unified editor or blind oracle. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target `Codewhale` teams blocked on Windows by missing OS sandboxing, coarse Full-Access toggles, or standalone CLI scope outside an editor and VCS stack.
* **Migration & proof-of-value:** Migrate `MCP` tools and provider keys into `<15 MB` `srxd` (`ADR-0001`), adding Windows `AppContainer` parity (`ADR-0007`), `blake3` Merkle + `DSSE` receipts in `srx-audit.db`, and blind `srx-oracle` merge gates.
* **Counter-messaging:** Keep `Codewhale`'s crisp receipt auditability while upgrading to signed Merkle evidence, fine-grained `Cedar` ABAC, CoW worktrees, and six-surface `srx-ui` parity.

---

## How Sharbh Surpasses or Uses This

### What Makes Codewhale Effective Today

* Ships high-signal **session receipts** (edits, commands, exit codes, `MCP`, approvals, costs) plus clean undo/rollback (`41,289` stars, `v0.10.5`).
* Enforces real kernel sandboxes (`Seatbelt`, `Bubblewrap`, `Landlock`) blocking `~/.ssh`, `~/.aws`, and `.env` reads.
* Reaches CLI, `Ratatui` TUI, partial Web, and signed macOS/Linux desktop users under `MIT`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Signed immutable receipts + blind `srx-oracle`:** Upgrades session receipts with `blake3` Merkle chains, `DSSE` signatures, and hidden holdout verification tests (`ADR-0001`).
* **Cross-OS sandbox parity (`srx-sandbox`):** Enforces `Cedar` ABAC policies with `WASI 0.3`, `AppContainer`, `Seatbelt`, and `Landlock` across macOS, Linux, and Windows (`ADR-0007`).
* **Full ADE unification across six surfaces:** Fuses `srx-editor`, `srx-pty`, CoW worktrees, `ChangeId` stacked diffs, and `iroh` P2P across CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Windows sandbox gaps degrading to manual prompt fatigue.
* Coarse Full-Access toggles replacing default-deny `Cedar` capability policies.
* Standalone agent scope separated from an editor, multiplexer daemon, and stacked-diff VCS.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Codewhale.

---

## Primary Sources

* [codewhale-hq/Codewhale GitHub repository](https://github.com/codewhale-hq/Codewhale)
* [Codewhale Releases (`v0.10.5`)](https://github.com/codewhale-hq/Codewhale/releases)
* [codewhale-cli on crates.io](https://crates.io/crates/codewhale-cli)

---

## Cross-References

* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
