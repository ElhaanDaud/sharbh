# Grok Build (xAI)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [xai-org/grok-build](https://github.com/xai-org/grok-build)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (fullscreen mouse-interactive TUI pager, CLI harness, ACP server, MCP client)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `xai-org/grok-build` | SPDX `Apache-2.0` | stars `28,333` | release `v0.96.0` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `grok` interactive launch, headless `grok -p "..."` scripting, and `grok inspect`. |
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

* **Pure-Rust TUI pager architecture:** Built around `xai-grok-pager-bin` providing mouse interaction, live diff scrollbacks, split outputs, modal dashboard pickers, and inline tool confirmations.
* **Three runtime modes from one core:** Interactive fullscreen TUI, headless CI (`grok -p "..."`), and editor `ACP` integration share one Rust engine.
* **Subagents and worktree forks:** Supports spawning subagent workflows, background task cancellation, and worktree forks directly from the terminal dashboard.
* **Declarative custom provider registry:** Allows mapping arbitrary custom OpenAI-compatible endpoints via `[endpoints]` and `[model.<name>]` sections inside `config.toml`.
* **Reactive config watching:** Watches `config.toml` recursively and deletes keys cleanly during updates.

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
