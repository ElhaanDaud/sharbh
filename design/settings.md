# Cross-ADE Application Settings, Defaults, and Keybindings Matrix

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.1.0-alpha.2`
* **Status:** Active Synthesis Reference
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Design Directory Index](./INDEX.md) | [Developer Journeys](./journeys.md) | [Sharbh Concept Brief](./sharbh.md) | [Sensible Defaults](../features/defaults.md) | [Security Spec](../specs/sandbox.md) | [Kernel Spec](../specs/kernel.md)

This document synthesizes live-verified application settings, configuration precedence orders, fail-closed defaults, trust scopes, and keybindings across ten flagship ADE rivals plus newly discovered 2026 peers. It maps every proven setting category to Sharbh's canonical `.srx/config.toml` contract.

---

## Configuration Precedence Architecture

```mermaid
flowchart LR
    Managed["1. Managed Enterprise Lock (read-only)"] --> Cli["2. CLI Flags (--config / --mode)"]
    Cli --> Env["3. Allowlisted Env Vars"]
    Env --> User["4. User Global (~/.srx/config.toml)"]
    User --> RepoLocal["5. Repo Local (.srx/config.local.toml, trusted)"]
    RepoLocal --> RepoShared["6. Repo Shared (.srx/config.toml, trusted)"]
    RepoShared --> Defaults["7. Built-In Fail-Closed Defaults"]
```

Untrusted repository files never relax sandbox boundaries, never execute hooks, and never redirect provider base URLs before explicit cryptographic trust approval.

### Precedence Comparison Across ADEs

| Tool | Config Files & Format | Precedence (Highest to Lowest) | Inspection Command | Repo Trust Gate |
| :--- | :--- | :--- | :--- | :--- |
| **Cursor** | `.cursor/mcp.json`, `~/.cursor/mcp.json`, `CURSOR_CONFIG_DIR` | Org Dashboard -> User -> Repo | UI Settings | Partial (historical `CVE-2025-54135` dotfile write) |
| **Claude Code** | `managed-settings.json`, `.claude/settings.local.json`, `.claude/settings.json`, `~/.claude/settings.json` | Managed -> CLI -> Repo Local -> Repo Shared -> User | `claude doctor` | Prompt (`CVE-2025-59536` pre-trust regression patched) |
| **Codex CLI / App** | `~/.codex/config.toml`, `.codex/config.toml` | Managed -> CLI -> User -> Trusted Repo | CLI flags + validation | Explicit trust or `--trust` (`CVE-2026-19592`) |
| **Windsurf / Devin** | `.windsurfrules`, `.windsurf/rules/`, `.devin/rules/` | Org -> User -> Repo Rules (`Always On`/`Glob`/`Model`/`Manual`) | `Settings -> AI Rules` | Partial |
| **Antigravity 2.0** | `.agents/` (`rules`, `skills`, `hooks.json`) | Enterprise Policy -> User -> Repo | Settings Search | Preset (`Request Review` default) |
| **Zed** | `~/.config/zed/settings.json`, `.zed/settings.json`, `keymap.json` | User/Project Settings + `agent.profiles` | `agent: open settings` | Profile + `tool_permissions.default = "confirm"` |
| **Ghostty** | `~/.config/ghostty/config.ghostty` (`key = value`) | CLI -> User Config -> Defaults | `ghostty +show-config --default --docs` | N/A (terminal emulator) |
| **Conductor** | `~/conductor/workspaces/...`, `conductor.json` | Local App Settings -> Repo `conductor.json` | Settings UI | Weak (setup scripts run on create) |
| **Superset / Paradev** | `.superset/config.json` / `.paradev/config.json` | App Settings -> Repo Lifecycle Hooks | Settings UI | Weak (`setup`/`run`/`teardown` scripts) |
| **OpenCode v2.6** | `~/.config/opencode/opencode.json`, `opencode.json`, `cli.json` | Org `policies` -> Repo -> User -> Defaults | JSON Schema (`$schema`) | Ordered `permissions[]` (`last match wins`) |
| **Grok Build** | `~/.grok/config.toml` | CLI -> Env -> User -> Managed Defaults | `grok inspect` | Inline modal prompts |
| **Sharbh (`srx`)** | `~/.srx/config.toml`, `.srx/config.local.toml`, `.srx/config.toml` | Managed -> CLI -> Allowlisted Env -> User -> Trusted Repo Local -> Trusted Repo Shared -> Defaults | `srx config inspect` | Fail-closed OS + `Cedar` + signed trust receipt |

---

## Twelve-Category Settings Matrix (`Rivals -> .srx/config.toml`)

| # | Category | Observed Rival Controls | Canonical `.srx/config.toml` Key | Fail-Closed Default | Trust Scope | Owner Crate / Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **OS Sandbox Mode** | Codex `sandbox_mode`; Antigravity `Request Review` / `Auto` / `Turbo`; Claude `bwrap`/`Seatbelt` | `[sandbox].mode` | `"workspace-write"` (`network = false`) | `managed-lock` | `srx-sandbox` ([sandbox.md](../specs/sandbox.md)) |
| 2 | **Tool Approval Policy** | Codex `approval_policy`; Zed `tool_permissions.default`; OpenCode `permissions[]` | `[policy].approval` | `"on-request"` (`deny > ask > allow`) | `managed-lock` | `srx-policy` ([security.md](../features/security.md)) |
| 3 | **Network Egress & SSRF** | Cursor org domain allowlists; Claude `allowedHttpHookUrls`; OpenCode cross-site controls | `[sandbox.network].allow` | `[]` (`AirgapLocal` zero egress) | `managed-lock` | `srx-proxy` ([sandbox.md](../specs/sandbox.md)) |
| 4 | **Untrusted Repo Hooks & Scripts** | Claude `allowManagedHooksOnly`; Conductor `conductor.json`; Paradev `.superset/config.json` | `[trust].allow_repo_hooks` | `false` (require signed trust grant) | `user-only` | `srx-kernel` ([kernel.md](../specs/kernel.md)) |
| 5 | **MCP Server Budget & Trust** | Cursor `~40` tool cap; AiderDesk dual `mcp-servers.json`; Grok Build MCP auto-restart | `[mcp].max_active_tools` | `40` (untrusted repo MCP disabled) | `user-only` | `srx-mcp` ([sandbox.md](../specs/sandbox.md)) |
| 6 | **Model Routing & Budgets** | Kepler task spend caps; Grok Build `[endpoints]`; Zed `agent.profiles.<id>.default_model` | `[llm].campaign_usd_cap` | `50.0` (local-first `AirgapLocal`) | `user-only` | `srx-llm` ([auth.md](../features/auth.md)) |
| 7 | **Context Compaction & Cache** | OpenCode `compaction.buffer = "20%"`; Claude staleness telemetry; Codex append-only history | `[agent].compact_buffer` | `"20%"` (monotonic prefix pinning) | `repo-safe` | `srx-agent` ([tokens.md](../features/tokens.md)) |
| 8 | **Worktree Lifecycle & Ports** | Kepler `.worktreeinclude`; AiderDesk symlinks; Paradev `setup`/`run`/`teardown` | `[worktree].isolation` | `"cow-clone"` (zero `.env` copy) | `user-only` | `srx-vcs` ([vcs.md](../features/vcs.md)) |
| 9 | **Terminal, Clipboard & Shell** | Ghostty `clipboard-read = ask`, `clipboard-paste-protection = true`, `shell-integration = detect` | `[pty].clipboard_read` | `"ask"` (`paste_protection = true`) | `user-only` | `srx-pty` ([terminal.md](../features/terminal.md)) |
| 10 | **Follow-Up Delivery Mode** | JetBrains Air `Queue` vs. `Send now`; OpenCode `steer` vs. `queue` inbox modes | `[agent].followup_mode` | `"queue"` (explicit `steer` opt-in) | `user-only` | `srxd` ([orchestration.md](../features/orchestration.md)) |
| 11 | **Remote Control & Sleep** | Cursor `Keep this computer awake`; JetBrains Air `Agent Hosts` kill switch; Conductor QR | `[remote].enabled` | `false` (`keep_awake = false`) | `user-only` | `srx-relay` ([collaboration.md](../features/collaboration.md)) |
| 12 | **Rules, Skills & Profiles** | Windsurf `Always On`/`Glob`/`Model`/`Manual`; Zed `write`/`ask`/`minimal`; Antigravity `.agents/` | `[rules].activation` | Declarative only (zero exec hooks) | `repo-safe` | `srx-flow` ([agent.md](../specs/agent.md)) |

---

## Cross-Surface Keybindings and Ergonomic Shortcuts

| Action | Observed Rival Bindings | Sharbh Target Binding (Desktop / TUI) | Parity Note |
| :--- | :--- | :--- | :--- |
| **Quick fuzzy file / task jump** | Agentastic `Cmd+P` | `Mod+P` / `Ctrl+P` | Works across active CoW worktrees. |
| **Toggle Plan vs. Execute mode** | Verdent `Shift+Tab`, `Ctrl+.` | `Shift+Tab` | Enforced at OS/Cedar boundary, not prompt only. |
| **Toggle sidebar / workspace tree** | Codex CLI `Ctrl+X o` | `Ctrl+X o` / `Mod+B` | Shared across `srx-tui` and `srx-ui`. |
| **Rapid deny blocked prompt** | Claude Code `ctrl + x d` | `Ctrl+X d` | Records structured denial reason in `srx-audit.db`. |
| **Voice push-to-talk / steer** | Conductor `Option+V`; Codex App `F8`; Claude `Spacebar` | `Option+V` (hold) / `F8` (toggle) | Routes locally through `srx-voice` by default. |
| **Send vs. newline in composer** | OpenCode `Mod+Enter` send, `Enter` newline | `Mod+Enter` send / `Enter` newline | Prevents accidental half-written agent prompts. |
| **Quick terminal overlay** | Ghostty `global:ctrl+grave_accent` | `Ctrl+\`` (configurable global) | Drops down `srx-pty` surface on all 3 OSes. |
| **Live config reload** | Ghostty `Cmd+Shift+,` / `ghostty +reload` | `Mod+Shift+,` / `srx config reload` | Validates TOML schema before swapping state. |
| **Config precedence dump** | Grok Build `grok inspect`; Ghostty `+show-config` | `srx config inspect` | Prints exact winning layer per setting key. |
| **Environment health audit** | Claude `claude doctor`; Claw Code `/doctor` | `srx doctor` | Checks sandbox backend, keyring, LSP, and hooks. |

---

## Cross-References

* [End-to-End Developer Journeys](./journeys.md)
* [ADE Landscape Matrix](./landscape.md)
* [Sharbh Sensible Defaults](../features/defaults.md)
* [Design Directory Index](./INDEX.md)
