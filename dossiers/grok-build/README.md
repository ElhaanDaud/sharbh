# Grok Build (xAI)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [xai-org/grok-build](https://github.com/xai-org/grok-build)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (fullscreen mouse-interactive TUI pager, CLI harness, ACP server, MCP client)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `xai-org/grok-build` | SPDX `Apache-2.0` | stars `28,344` | pushed `2026-09-29` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `grok` interactive launch, headless `grok -p "<prompt>"` scripting, and `grok inspect`. |
| **TUI** | Full | Fullscreen, mouse-interactive Rust TUI with live diff scrollbacks and modal pickers. |
| **Desktop GUI** | Companion | Unified `Grok Build` desktop branding pairs with the Rust terminal harness. |
| **IDE** | Companion | Exposes `ACP` mode for external editors (`Zed`, JetBrains). |
| **Web** | None | Terminal and desktop client focus. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Source binary crate:** `cargo run -p xai-grok-pager-bin` runs the fullscreen TUI composition root directly.
* **Config inspection:** `grok inspect` dumps the resolved precedence stack across CLI flags, env vars, user config, and managed defaults.
* **Feature toggles:** `[features]` block in `config.toml` toggles MCP auto-restart, liveness watchers, and recursive config watching.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust TUI pager:** Compiles the fullscreen mouse-interactive composition root in `xai-grok-pager-bin`, launched directly via `cargo run -p xai-grok-pager-bin`.
* **Live terminal UI primitives:** Renders live diff scrollbacks, split outputs, modal dashboard pickers, and inline tool approval dialogs inside the terminal.
* **Unified three-mode engine:** Drives interactive `grok` TUI sessions, headless `grok -p` CI automation, and editor `ACP` mode from one Rust core.
* **Config precedence debugger:** Runs `grok inspect` to print the resolved stack across CLI flags, environment variables, user `config.toml`, and managed defaults.
* **TOML provider registry:** Configures custom endpoints in `~/.grok/config.toml` with `[endpoints]` (`models_base_url`) and `[models]` (`default`).
* **Per-model entry mapping:** Declares custom OpenAI-compatible targets under `[model.<id>]` with `model`, `name`, and `env_key` fields.
* **Feature-flag toggles:** Controls `MCP` auto-restart, liveness watchers, and recursive config watch inside the `[features]` block.
* **Reactive config updates:** Watches `config.toml` recursively for live reloads and removes deleted keys cleanly during updates.
* **Subagents and worktree forks:** Dispatches subagent tasks, cancels stalled background runs, and manages worktree forks from the dashboard.
* **Editor and desktop reach:** Exposes `ACP` integration for `Zed` and `JetBrains` alongside a companion `Grok Build` desktop surface under `Apache-2.0`.
* **Sharbh architectural upgrade:** Preserves `srx config inspect` and `Ratatui` speed on one `srxd` daemon and adds `gpui`, `Cedar`, `srx-sandbox`, and `Refinery` (`ADR-0007`).

```mermaid
flowchart LR
    Cli["grok CLI / -p / inspect"] --> Engine["Grok Build Rust Core"]
    Tui["Fullscreen Mouse TUI (xai-grok-pager-bin)"] --> Engine
    Acp["ACP Server"] --> Engine
    Cfg["~/.grok/config.toml ([endpoints], [models], [features])"] --> Engine
    Engine --> Sub["Subagents + Worktree Forks"]
    Engine --> Mcp["MCP (Auto-Restart + Liveness Watcher)"]
```

---

## Release Notes and Feature Evolution

* **`v0.96.0` (`2026-12-13`), `v0.95.0` (`2026-12-06`), `v0.94.0` (`2026-11-29`):** Weekly release cadence shipping brand unification under `Grok Build`, clean key removal when updating `config.toml`, stronger keyboard focus retention in dashboard modals and pickers, improved background task cancellation states, worktree fork handling, and large diff scrollback rendering optimizations.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config file:** `~/.grok/config.toml` (TOML format).
* **Precedence order:** CLI flags -> environment variables -> user `config.toml` -> managed defaults (inspectable with `grok inspect`).
* **Key sections:**
  * `[endpoints]`: `models_base_url` sets default provider endpoint.
  * `[model.<id>]`: `model`, `name`, `env_key` declare custom model entries.
  * `[models]`: `default` selects active default model.
  * `[features]`: toggles MCP auto-restart, liveness watchers, and recursive config watch.

---

## Developer Workflow Analysis

1. **Startup and inspection:** Developer runs `grok` (or `grok inspect` to debug config precedence) inside a repository.
2. **Interactive steering:** Mouse-interactive TUI displays live diff scrollbacks, subagent status, and inline tool approval modals.
3. **Parallel exploration:** Developer forks worktrees and dispatches background tasks, cancelling stalled runs from the dashboard.
4. **Headless CI automation:** Team runs `grok -p "..."` inside automated scripts using custom `[endpoints]` providers.
5. **IDE embedding:** External editors connect over `ACP` using the same Rust harness.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** Exact idle RSS is `Unmeasured` inside Sharbh's harness (Rust binary avoids Electron/Node.js overhead).
* **GitHub traction:** `28,333` stars on `xai-org/grok-build` (`Apache-2.0`), weekly release cadence (`v0.94.0`–`v0.96.0`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Supports inline tool confirmation modals; OS-level kernel sandboxing (`Landlock`/`Seatbelt`/microVM) and `Cedar` policy verification are not equivalent to Sharbh's uniform proxy boundary.
* **CVEs and advisories:** No Grok Build-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Early `0.x` weekly churn, TUI modal keyboard focus regressions fixed across `v0.9x`, and no native GPU desktop editor or mobile approval app.

---

## Architectural Trade-offs and Limitations

* **Terminal-first ceiling:** Ships a strong Rust TUI and ACP harness but lacks a unified 6-surface native GPU IDE, mobile relay, and blind verification oracle.
* **Interactive approval reliance:** Lacks Z3-verified `Cedar` policy layers and host-side secret-injecting egress proxies.
* **No local merge queue:** Offers worktree forks without a `Refinery` batched bisection queue.

---

## SWOT Analysis

* **Strengths:** Pure-Rust fullscreen mouse-interactive TUI pager (`xai-grok-pager-bin`), live diff scrollbacks, crisp `grok inspect` precedence debugger, TOML `[endpoints]`/`[features]` schema, `ACP` mode, `Apache-2.0`, and `28,333` stars (`v0.96.0`).
* **Weaknesses:** Early `0.x` weekly churn; terminal-first ceiling without native GPU desktop editor or mobile approval app; interactive approvals without `Cedar` or host egress proxy; no `Refinery` merge queue.
* **Opportunities:** Ports the `grok inspect` precedence-dump UX cleanly into `srx config inspect` across all 6 surfaces (`ADR-0001`, `specs/kernel.md`).
* **Threats:** Modal keyboard focus regressions during rapid `0.x` releases erode operator trust in fullscreen TUI dashboards.

---

## Competitive Positioning and TCO

| Dimension | Grok Build (`v0.96.0`) | Sharbh `srx-tui` + `srx-ui` |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Idle footprint | Native Rust binary (`unmeasured`) | Target `<15 MB` `srxd` base |
| Config inspection | `grok inspect` TOML dump | `srx config inspect` (all layers) |
| Policy / sandbox | Interactive modal approvals | `Cedar` + OS sandbox (`ADR-0007`) |
| Worktree landing | Forks without merge queue | Sequential `Refinery` bisection |
| Surface reach | CLI, TUI, companion desktop, `ACP` | All 6 surfaces incl. Web/Mobile/TV |

* **Operational TCO:** Unifying `srx-tui` and 3-OS `gpui` desktop on one `srxd` daemon removes multi-client duplication while `Refinery` prevents unverified branch merges.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal-first engineer:** Wants responsive Rust mouse-interactive diff scrollbacks and `grok inspect`-style config debugging.
* **CI automation operator:** Wants headless `grok -p "..."` scripting mapped to custom OpenAI-compatible `[endpoints]`.
* **Security engineer:** Wants uniform OS sandboxing and host-side secret injection beyond interactive confirmation modals.
* **Switching costs:** Low; migrating off `~/.grok/config.toml` keeps custom OpenAI-compatible provider routing and `ACP` parity with zero lock-in.

---

## STRIDE Threat Model

| Category | Risk in Grok Build (`v0.96.0`) | Mitigation in Sharbh (`srx-sandbox`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured `[endpoints]` redirects traffic | Trust-gate repo configs + allowlisted egress |
| **Tampering** | Forked worktree merges without blind check | Sequential `Refinery` + `srx-oracle` gate |
| **Repudiation** | Interactive modal lacks immutable audit trail | Record approvals in `blake3` `srx-audit.db` |
| **Information Disclosure** | Env-key lookup exposes secrets to child shell | OS keyring + `ByoProxyInjected` egress |
| **Denial of Service** | Stalled background subagent consumes quota | Dashboard cancel + SQLite circuit breakers |
| **Elevation of Privilege** | Approval-only model lacks kernel confinement | Uniform `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Modal focus regression | Wrong approval/deny keypress | Medium | TUI UI test suite | Deterministic focus-trap tests in `srx-tui` |
| Weekly `0.x` config churn | Broken automated scripts | Low | Schema validation fail | Versioned `.srx/config.toml` + `config inspect` |
| Forked worktrees clash on merge | Unverified `main` break | High | Post-merge CI failure | Sequential `Refinery` merge queue |
| Approval-only tool bypass | Unintended host file edit | High | Missing sandbox policy | Enforce `srx-sandbox` (`ADR-0007`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, CI automation operators (`grok -p`), and `ACP` editor users who want a responsive Rust TUI with custom OpenAI-compatible endpoints. |
| **Positioning & Messaging** | Positions `Grok Build` (`xai-org/grok-build`, `v0.96.0`) as a pure-Rust mouse-interactive TUI pager (`xai-grok-pager-bin`), headless script runner, and `ACP` harness. |
| **Distribution & Acquisition Channels** | High-velocity GitHub repository (`28,344` stars), Cargo workspace (`cargo run -p xai-grok-pager-bin`), weekly `v0.9x` releases, companion desktop app, and `ACP` editor plugins. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` CLI/TUI harness (`$0`) paired with user-configured `[endpoints]` API keys (`env_key`). Commercial `grok.com` plan tiers are `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Self-serve terminal install, `~/.grok/config.toml` provider maps, and `grok inspect` pull xAI and BYO-endpoint users into daily terminal loops. |
| **Ecosystem, Partnerships & Moats** | `ACP` mode integrates `Zed` and JetBrains, while `MCP` auto-restart, liveness watchers, and worktree forks lock in terminal power users. |
| **Retention, Expansion & Risks** | Custom `[endpoints]` and `[features]` configs anchor teams. Weekly `0.x` churn, modal focus bugs, absent GPU/mobile surfaces, and no `Refinery` queue risk churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Capture `Grok Build` users blocked by modal focus bugs, terminal-only limits without a GPU editor or mobile relay, and unverified worktree merges.
* **Migration & proof-of-value motion:** Port `~/.grok/config.toml` providers into `.srx/config.toml` via `srx config inspect`. Run `srx-tui` (`Ratatui`) and `srx-ui` (`gpui`) on one `<15 MB` `srxd` daemon with `Refinery` and `srx-oracle` (`ADR-0001`, `ADR-0004`, `ADR-0006`, `ADR-0007`, `specs/kernel.md`).
* **Counter-messaging:** Keep Rust TUI speed while you gain `MIT` core governance, `Cedar` plus `srx-sandbox` kernel isolation, `ByoProxyInjected` key custody, and six-surface parity.

---

## How Sharbh Surpasses or Uses This

### What Makes Grok Build Effective Today

* High-craft pure-Rust fullscreen mouse-interactive TUI with live diff scrollbacks.
* Crisp `grok inspect` config-precedence debugger and clean TOML `[endpoints]`/`[features]` schema.

### How Sharbh Outperforms or Uses It

* **Pure-Rust 6-surface parity (`srx-tui` + `srx-ui` + `srx-agent`):** Matches `grok-build`'s Rust TUI responsiveness (`Ratatui`) while sharing one `srxd` daemon across 3-OS `gpui` desktop, web, mobile, and CLI (`ADR-0001`, `ADR-0004`).
* **`srx config inspect` provenance dump:** Adopts the `grok inspect` precedence-inspection UX across Sharbh's managed, user, repo-safe, env, and CLI layers (`specs/kernel.md`).
* **Hardened MCP and sandbox boundary (`srx-sandbox` + `srx-policy`):** Combines MCP liveness/auto-restart with OS confinement, `Cedar` rules, and `Refinery` merge queues (`ADR-0006`, `ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Interactive-only tool approvals without uniform kernel sandboxing.
* Single-surface TUI architecture lacking native GPU editor and mobile approval parity.
* Forking worktrees without a deterministic `Refinery` landing queue.

---

## Primary Sources

* [xai-org/grok-build Repository (Apache-2.0)](https://github.com/xai-org/grok-build)
* [xai-org/grok-build Releases](https://github.com/xai-org/grok-build/releases)
* [Grok Build Product Page](https://grok.com)

---

## Cross-References

* [Codex CLI Dossier](../codex-cli/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
