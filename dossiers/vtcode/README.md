# VT Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [vinhnx/VTCode](https://github.com/vinhnx/VTCode) | [VT Code Docs](https://vinhnx.github.io/VTCode/)
* **Access & License:** Open-source, **Apache-2.0** *(README states dual `MIT OR Apache-2.0`; GitHub API detects root `LICENSE` as `Apache-2.0`)*
* **Language / Stack:** **Rust** (`1.100.1+`) terminal TUI and native macOS `15+` `arm64` desktop app sharing one agent runloop
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VT Code** (`vinhnx/VTCode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vinhnx/VTCode` | SPDX `Apache-2.0` | release `0.192.4` | stars `934` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `vtcode init`, `vtcode exec` (full tool loop), `vtcode ask` (no tools), and `vtcode secret add`. |
| **TUI** | Full | Interactive terminal UI sharing the same Rust runloop as the desktop app. |
| **Desktop GUI** | Partial | Native macOS `15+` Apple Silicon (`arm64`) desktop client. |
| **IDE** | Partial | Publishes VS Code extension tags (`vscode-v0.50.14`, `vscode-v0.50.11`). |
| **Web** | None | No browser workbench documented in the root README. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install paths:** Ships `cargo install vtcode`, Homebrew tap `vinhnx/tap/vtcode`, shell `scripts/install.sh`, and PowerShell `scripts/install.ps1`.
* **Headless split:** `vtcode exec` executes tools non-interactively; `vtcode ask` strictly disables tool calls.
* **Project dotfiles:** Repo ships `.vtcode/`, `.vtcodegitignore`, `.oss-scanner`, `.filesnapignore`, `CONTEXT.md`, and `Cross.toml`.

---

## Core Concepts and Technical Mechanisms

* **Lean default tool surface:** The default profile exposes six tools (`apply_patch`, `exec_command`, `write_stdin`, `search_tools`, `record_decision`, and `message_user`) to keep prompts compact.
* **On-demand tool discovery:** `search_tools` loads `33` builtin registrations across `9` packs alongside `MCP` servers, skills, subagents, and plan modules dynamically.
* **Advanced profile expansion:** The advanced profile enables extra read, search, and web tools such as `code_search` when tasks need wider inspection.
* **Shared single runloop:** One `Rust` (`1.100.1+`) execution engine drives the terminal `TUI`, headless CLI commands, and native `macOS 15+ arm64` desktop client.
* **Headless execution split:** `vtcode exec` runs the full tool loop non-interactively, while `vtcode ask` disables all filesystem and shell tools.
* **OS-backed secret storage:** `vtcode secret add <provider>` saves API keys in OS secure storage instead of plaintext `.env` or `vtcode.toml` files.
* **Reviewable patch and shell gates:** `apply_patch` applies inspectable diffs while sandbox and approval policies gate every `exec_command` and `write_stdin` call.
* **Workspace scaffold command:** `vtcode init` generates `vtcode.toml`, `.vtcodegitignore`, `.vtcode/README.md`, and `AGENTS.md` inside a target project.
* **Project ignore and context files:** The repository ships `.vtcode/`, `.filesnapignore`, `.oss-scanner`, `CONTEXT.md`, and `Cross.toml` for build and context hygiene.
* **Multi-channel distribution:** Teams install binaries through `cargo install vtcode`, Homebrew `vinhnx/tap/vtcode`, `scripts/install.sh`, or `scripts/install.ps1`.
* **IDE tag synchronization:** Release automation pairs core `0.192.4` CLI builds with matching VS Code extension tags such as `vscode-v0.50.14`.

```mermaid
flowchart LR
    Tui["Terminal TUI"] --> Loop["Shared Rust Runloop"]
    Mac["macOS 15+ arm64 App"] --> Loop
    Headless["vtcode exec / ask"] --> Loop
    Loop --> Core6["6 Default Tools (apply_patch, exec_command, ...)"]
    Core6 --> Search["search_tools (33 Builtins in 9 Packs)"]
    Search --> Ext["MCP Servers / Skills / Subagents"]
    Loop --> Sec["OS Secure Storage (vtcode secret add)"]
```

---

## Release Notes and Feature Evolution

* **`0.192.4` (`2026-12-20`, `934` stars, `108` forks, `Apache-2.0`):** Active Rust `1.100.1+` agent harness with matching VS Code tags (`vscode-v0.50.14`). Consolidated the default model tool schema to `6` tools backed by `33` on-demand registrations in `9` packs, added `vtcode secret add` secure storage, and shipped a native macOS `15+` `arm64` desktop client.

---

## Application Settings, Keybindings, and Configuration Schema

* **Scaffold command:** `vtcode init` creates `vtcode.toml`, `.vtcodegitignore`, `.vtcode/README.md`, and `AGENTS.md`.
* **Secret hygiene rule:** Documentation warns users never to commit `.env` files or store API keys in `vtcode.toml`.
* **Profile tiers:** Default profile exposes `6` lean tools; advanced profile enables extra read, search, and web tools such as `code_search`.
* **Sandbox and approval gate:** Separates shell execution approvals and sandbox policy from patch review.

---

## Developer Workflow Analysis

1. **Install binary:** Developer installs via `cargo install vtcode`, Homebrew, or installer script.
2. **Scaffold workspace:** Developer runs `vtcode init` to generate `vtcode.toml`, `.vtcodegitignore`, and `AGENTS.md`.
3. **Store credentials:** Developer runs `vtcode secret add <provider>` to save keys in OS secure storage.
4. **Execute coding loop:** Developer uses the TUI, macOS desktop app, or headless `vtcode exec` with `apply_patch` diffs.
5. **Query without risk:** Developer runs `vtcode ask` when no filesystem or shell tools should run.

---

## Empirical Metrics and Benchmarks

* **Tool-schema compression:** Cuts initial prompt tool count from `33` builtins down to `6` default tools via `search_tools`.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native Rust binary avoids Node.js/Bun runtime).
* **GitHub traction:** `934` stars and `108` forks on `vinhnx/VTCode`, release `0.192.4` (`2026-12-20`).

---

## Security Posture, CVEs, and User Pain Points

* **Strong baseline secret posture:** Moves API keys out of project TOML files into OS secure storage via `vtcode secret add`.
* **Tool-free read mode:** `vtcode ask` prevents accidental command execution on untrusted questions.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Desktop GUI targets macOS `15+` `arm64` only, leaving Linux and Windows desktop users on TUI/CLI only.

---

## Architectural Trade-offs and Limitations

* **Single-OS desktop GUI:** Native macOS desktop limits cross-platform parity across Linux, Windows, Web, and Mobile.
* **No CoW worktree orchestrator:** Focuses on one coding loop rather than multi-agent DAG execution and merge queues.
* **License metadata mismatch:** README advertises `MIT OR Apache-2.0` while GitHub detects root `LICENSE` as `Apache-2.0`; consumers must verify crate manifests before reuse.

---

## SWOT Analysis

* **Strengths:** Lean `6`-tool default surface with lazy `search_tools` discovery, OS-backed `vtcode secret add`, tool-less `vtcode ask` mode, shared Rust runloop across TUI and macOS, and Rust `1.100.1+` baseline.
* **Weaknesses:** macOS-only desktop GUI, no CoW worktree control plane, no `Refinery` merge queue, and smaller contributor community (`934` stars).
* **Opportunities:** Validates lazy tool-pack discovery and `exec` vs tool-free `ask` CLI ergonomics inside `srx` (`ADR-0006`).
* **Threats:** Fast release churn (`0.192.x`) and macOS-first GUI choices risk diverging UX across platforms.

---

## Competitive Positioning and TCO

| Dimension | VT Code (`0.192.4`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` (README notes dual MIT) | Clean-room `MIT` core |
| Default tool count | `6` tools (`33` lazy registrations) | Dynamic capability-scoped tool packs |
| Secret storage | OS secure storage (`vtcode secret add`) | OS keyring + `ByoProxyInjected` |
| Desktop OS support | macOS `15+` `arm64` only | Linux, macOS, Windows, Web, Mobile |
| Headless split | `vtcode exec` vs `vtcode ask` | `srx run` vs read-only `srx ask` |
| Multi-agent control | Single shared runloop | `srxd` fleet DAG + `Refinery` |

* **Operational TCO:** Keeping `6` default tools cuts input token burn on every turn and speeds local model routing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Token-conscious engineer:** Wants minimal tool schemas per turn so context windows serve code rather than JSON definitions.
* **Security-minded macOS user:** Wants OS-keychain API keys and explicit read-only `ask` mode.
* **Cross-platform team:** Needs identical desktop and TUI behavior across Linux, Windows, and macOS.
* **Switching costs:** Low; `AGENTS.md` and standard TOML conventions map cleanly to `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in VT Code (`0.192.4`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Untrusted MCP server loaded via `search_tools` | Signed MCP registry + allowlist policy |
| **Tampering** | Malicious patch outside project scope | `apply_patch` path confinement + CoW worktrees |
| **Repudiation** | Missing signed audit receipts for `record_decision` | Tamper-evident `srx-audit.db` decision log |
| **Information Disclosure** | Child process reading injected secrets | Host-side `ByoProxyInjected` egress proxy |
| **Denial of Service** | Unbounded `exec_command` or tool search loops | Step/time/token budgets inside `srxd` |
| **Elevation of Privilege** | Broad local shell approvals | Default-deny `Cedar` policies + OS sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Model fails to discover needed tool | Extra turns or task failure | Medium | `search_tools` miss counter | Pre-warm task-class tool packs deterministically |
| User stores key in `vtcode.toml` | Secret committed to Git | High | Pre-commit secret scanner | Reject plaintext keys in config parser |
| Desktop feature lag on Linux/Windows | Inconsistent team UX | Low | Platform matrix audit | Share one cross-OS `srx-gui` surface |
| Unverified root license | Compliance ambiguity | Medium | `cargo deny` / SPDX check | Enforce single unambiguous `MIT` core |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Token-conscious terminal engineers and macOS `15+` `arm64` developers who want a fast Rust agent loop with OS-keyring secrets. |
| **Positioning & Messaging** | Positions `VT Code` (`0.192.4`, `934` stars) as a lean Rust (`1.100.1+`) harness that trims prompt bloat with `6` default tools and `search_tools`. |
| **Distribution & Acquisition Channels** | Distributes via `cargo install vtcode`, Homebrew tap `vinhnx/tap/vtcode`, shell/PowerShell installers, `vinhnx/VTCode`, and VS Code tags (`vscode-v0.50.14`). |
| **Pricing, Packaging & Monetization** | Ships free open-source binaries (`Apache-2.0` root license; README states `MIT OR Apache-2.0`) with `BYOK` provider spend (`$0` software fee). |
| **Sales Motion & Adoption Loop** | Lands bottom-up via `vtcode init` (`vtcode.toml`, `AGENTS.md`) and `vtcode secret add`, splitting tool-free `vtcode ask` from `vtcode exec`. |
| **Ecosystem, Partnerships & Moats** | Differentiates through `6`-of-`33` lazy tool-pack discovery across `9` packs, a shared TUI/macOS runloop, and `apply_patch` diff review. |
| **Retention, Expansion & Risks** | Risks include macOS-only desktop GUI (leaving Linux/Windows on CLI/TUI), no CoW worktree DAG or `Refinery` merge queue, and README vs. root `LICENSE` drift. |

### Sharbh Counter-GTM Playbook

* Win cross-platform engineering teams and multi-agent builders blocked by macOS-only desktop GUI coverage, single-loop execution, and `MIT` versus `Apache-2.0` license metadata ambiguity.
* Map `AGENTS.md` and `vtcode.toml` into `.srx/config.toml` to gain `srx run` vs. `srx ask` and `Cedar`-gated tool packs (`ADR-0006`, `ADR-0007`). Add `ByoProxyInjected` egress and parallel CoW worktrees with `Refinery` (`ADR-0005`).
* Retain lean prompt token budgets while delivering identical CLI, TUI, Linux/macOS/Windows `srx-gui`, Web, and Mobile parity from one unambiguous `MIT` `srxd` daemon (`ADR-0001`).

---

## How Sharbh Surpasses or Uses This

### What Makes VT Code Effective Today

* Cuts prompt bloat sharply with `6` default tools and lazy `search_tools` discovery across `33` registrations in `9` packs.
* Ships clean security defaults (`vtcode secret add`, tool-free `vtcode ask`, reviewable `apply_patch` diffs) on a modern Rust `1.100.1+` runloop.

### How Sharbh Outperforms or Uses It

* **Lazy tool-pack discovery with `Cedar` gates:** Adopts the lean default tool-surface pattern inside `srx-agent` while gating every dynamically loaded tool behind fail-closed `Cedar` policy (`ADR-0007`).
* **Cross-platform parity:** Drives CLI, TUI, Linux/macOS/Windows desktop, Web, and Mobile from one `srxd` daemon (`ADR-0001`).
* **Worktree orchestration and `Refinery`:** Extends single-loop coding into parallel CoW worktrees with deterministic merge validation (`ADR-0005`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* macOS-only desktop GUI coverage.
* Ambiguous root `LICENSE` vs README dual-license wording.
* Plaintext config risk when TOML files accept inline secrets alongside OS storage.

---

## Primary Sources

* [vinhnx/VTCode Repository (Apache-2.0)](https://github.com/vinhnx/VTCode)
* [VT Code Documentation](https://vinhnx.github.io/VTCode/)
* [vinhnx/VTCode Releases](https://github.com/vinhnx/VTCode/releases)

---

## Cross-References

* [Claw Code Dossier](../claw-code/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [ForgeCode Dossier](../forgecode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
