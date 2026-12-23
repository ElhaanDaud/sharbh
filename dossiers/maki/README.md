# Maki

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [tontinton/maki](https://github.com/tontinton/maki) | [maki.sh](https://maki.sh)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** coding agent with Neovim-style **Lua** plugin hooks (`Cargo.toml`, `deny.toml`, `flake.nix`, `.stylua.toml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Maki** (`tontinton/maki`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tontinton/maki` | SPDX `MIT` | release `v0.8.1` | stars `1,594` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs via `curl -fsSL https://maki.sh/install.sh \| sh` plus Nix Flakes (`flake.nix`). |
| **TUI** | Full | Interactive terminal UI with OSC 9, terminal bell, and desktop notifications. |
| **Desktop GUI** | None | Terminal-first agent; integrates with external editors through `ACP`. |
| **IDE** | Partial | Speaks **ACP** for editors such as Zed. |
| **Web** | None | Documentation hosted at `maki.sh`. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict Anthropic ToS stance:** Accepts `ANTHROPIC_API_KEY` only (explicitly notes OAuth violates ToS) and supports Bedrock via `CLAUDE_CODE_USE_BEDROCK=1`.
* **Auth import helper:** Supports `maki auth login openai`, `maki auth login xai`, and `maki auth login copilot` (imports `~/.config/github-copilot/` or `GH_COPILOT_TOKEN`).
* **Other provider keys:** Uses `OPENAI_API_KEY`, `XAI_API_KEY`, and `GEMINI_API_KEY`.

---

## Core Concepts and Technical Mechanisms

* **Minimal context prompt:** Keeps system instructions, tool descriptions, and tool examples short so model turns preserve context window budget.
* **Neovim-style Lua hooks:** Executes `Lua` hook scripts (`maki.sh/docs/hooks/`) to rewrite tool arguments before execution or redact secrets from tool output.
* **Dual MCP transport:** Connects local `stdio` and remote `HTTP` `MCP` servers with `OAuth` support for external tool expansion.
* **Editor integration via ACP:** Exposes the `ACP` protocol so external editors such as `Zed` drive the `Rust` agent runtime directly.
* **Turn-end notifications:** Emits `OSC 9` escape sequences, terminal bells, and desktop alerts when a turn completes or requests user input.
* **Anthropic ToS compliance:** Accepts `ANTHROPIC_API_KEY` and `CLAUDE_CODE_USE_BEDROCK=1` only, and blocks OAuth token reuse that violates vendor terms.
* **Multi-provider auth commands:** Provides `maki auth login openai`, `maki auth login xai`, and `maki auth login copilot` subcommands alongside `OPENAI_API_KEY`, `XAI_API_KEY`, and `GEMINI_API_KEY`.
* **Copilot token import:** Reads saved GitHub Copilot credentials from `~/.config/github-copilot/` or the `GH_COPILOT_TOKEN` environment variable.
* **Supply-chain and lint gates:** Enforces Cargo dependency rules in `deny.toml`, Rust lints in `clippy.toml`, and Lua style rules in `.stylua.toml`.
* **Reproducible distribution:** Ships `flake.nix` and `flake.lock` for Nix builds alongside `install.sh` and `install.ps1` installer scripts.
* **Runtime scope boundary:** Runs a single-agent `TUI` loop without `WASI 0.3` plugin sandboxes, `Cedar` policies, or parallel Git worktree schedules.

```mermaid
flowchart LR
    Tui["Maki TUI + OSC 9 / Bell / Desktop Alerts"] --> Core["Maki Rust Engine (Concise Prompt)"]
    Acp["ACP (Zed / External Editors)"] --> Core
    Core --> Lua["Lua Hooks (Rewrite Tool Call / Redact Output)"]
    Lua --> Mcp["Skills + MCP (stdio / HTTP + OAuth)"]
    Core --> Prov["Anthropic Key / Bedrock / OpenAI / xAI / Gemini / Copilot"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.1` (`2026-12-21`, pushed `2026-12-21`, `1,594` stars, `258` forks, `MIT`):** Very active Rust coding agent shipping concise context prompts, Neovim-style Lua tool-rewrite and secret-redaction hooks, `OSC 9`/desktop notifications, `stdio`/HTTP `MCP` with OAuth, `ACP` for Zed, `maki auth login` helpers, and explicit Anthropic ToS compliance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Provider auth:** Configures Anthropic via `ANTHROPIC_API_KEY` or `CLAUDE_CODE_USE_BEDROCK=1`, Google via `GEMINI_API_KEY`, and OpenAI/xAI/Copilot via keys or `maki auth login`.
* **Hook authoring:** Configures Lua hooks formatted under `.stylua.toml` to intercept pre-call arguments and post-call outputs.
* **Supply-chain gates:** Tracks Cargo dependency policies in `deny.toml` and lints in `clippy.toml`.
* **Reproducible packaging:** Ships `flake.nix` / `flake.lock`, `install.sh`, and `install.ps1`.

---

## Developer Workflow Analysis

1. **Install binary:** Engineer runs `install.sh`, `install.ps1`, or builds via Nix Flakes.
2. **Authenticate provider:** Operator exports `ANTHROPIC_API_KEY` (or `GEMINI_API_KEY`) or runs `maki auth login openai`.
3. **Add Lua hooks and MCP:** Developer registers Lua hooks to filter secrets or rewrite tool calls and mounts `stdio`/HTTP `MCP` servers.
4. **Run TUI or `ACP`:** Developer works inside the TUI (receiving `OSC 9` alerts) or attaches from Zed over `ACP`.

---

## Empirical Metrics and Benchmarks

* **Context efficiency:** README highlights concise prompts and examples alongside a `Benchmarks` section (numeric ratios `Unmeasured` inside Sharbh's harness).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native pure-Rust binary).
* **GitHub traction:** `1,594` stars and `258` forks on `tontinton/maki` (`MIT`), release `v0.8.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Lua hook sandbox surface:** Powerful Lua hooks that rewrite tool calls and filter outputs need strict capability limits so malicious repo plugins cannot steal credentials or mutate commands.
* **Plaintext provider env vars:** Standard API-key routes rely on shell-exported variables visible to child processes.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `237` open issues reflect rapid pre-`1.0` churn; terminal-only UX lacks native GPU editor, CoW worktrees, and merge queue.

---

## Architectural Trade-offs and Limitations

* **Lua scripting vs `WASI 0.3`:** Neovim-style Lua delights power users yet lacks the cross-language capability isolation and type safety of `WASI 0.3` components.
* **Single-agent terminal loop:** Lacks parallel CoW Git worktree scheduling, `Refinery` merge validation, and blind oracle verification.
* **No cross-OS GUI or mobile parity:** Delegates visual editing entirely to external `ACP` editors like Zed.

---

## SWOT Analysis

* **Strengths:** Active pure-Rust `MIT` harness (`v0.8.1`, `1,594` stars), concise token-saving prompts, Lua pre-call rewrite and post-call secret-redaction hooks, `OSC 9` alerts, `stdio`/HTTP `MCP` with OAuth, `ACP`, and strict Anthropic ToS hygiene.
* **Weaknesses:** Pre-`1.0` issue backlog (`237`), Lua plugin security boundary, no CoW worktree orchestration, and no native GUI/Mobile/Web surfaces.
* **Opportunities:** Directly validates concise system prompts, pre-call policy hooks, post-call secret redaction, `OSC 9` alerts, and `ACP` ToS hygiene inside Sharbh (`ADR-0006`, `ADR-0007`).
* **Threats:** Untrusted Lua hooks rewriting tool arguments can bypass human intent if not isolated behind immutable `Cedar` policies.

---

## Competitive Positioning and TCO

| Dimension | Maki (`v0.8.1`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Hook / plugin layer | Neovim-style Lua hooks | `WASI 0.3` + `Cedar` (fail-closed) |
| Secret redaction | Lua post-call filter hooks | Built-in host redactor + `ByoProxyInjected` |
| Turn alerts | `OSC 9` / bell / desktop | `OSC 9` + `iroh` mobile push alerts |
| Protocols | `MCP` (`stdio`/HTTP) + `ACP` | `MCP`, `ACP v2`, `LSP`, `SCIP` |
| Multi-agent VCS | Single terminal loop | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Built-in secret redaction and fail-closed `Cedar` policies avoid brittle custom Lua scripts while preserving concise token efficiency.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Neovim-style engineer:** Wants programmable pre-call and post-call hooks plus `OSC 9` alerts inside a lean Rust agent.
* **ToS-conscious operator:** Wants clear Anthropic API-key/Bedrock compliance without risky OAuth proxies.
* **Security team:** Needs secret redaction before model sees tool outputs plus immutable capability enforcement.
* **Switching costs:** Low; `MCP`, `ACP`, and concise prompt workflows carry straight into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Maki (`v0.8.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Imported Copilot token reused without scope check | Scoped OS-keyring auth + explicit grants |
| **Tampering** | Malicious Lua hook silently rewrites shell args | Immutable `Cedar` policy outside plugin reach |
| **Repudiation** | Rewritten tool calls lack original audit record | Log pre-hook and post-hook in `srx-audit.db` |
| **Information Disclosure** | Disabled Lua filter leaks secrets to model | Mandatory built-in host redactor + proxy |
| **Denial of Service** | Infinite Lua hook loop stalls turn | Hard timeout and fuel limits in `WASI 0.3` |
| **Elevation of Privilege** | Plugin Lua executes host commands directly | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Repo Lua hook rewrites command | Silent arbitrary execution | High | Trust-tier scan | Disable untrusted repo hooks by default |
| Secret filter hook omitted | API key enters LLM context | High | Built-in redaction test | Always run host-side secret redactor first |
| OAuth ToS violation on Anthropic | Account suspension risk | High | Auth policy gate | Enforce API key or Bedrock/ACP compliance |
| Rapid `v0.8.x` breaking change | Custom Lua hook breaks | Low | Hook contract test | Versioned `WASI` WIT interface contracts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Neovim-style terminal engineers and ToS-conscious Rust practitioners seeking programmable pre-call and post-call tool hooks with concise prompt token usage. |
| **Positioning & Messaging** | Maki (`v0.8.1`, `maki.sh`) positions itself as a lean pure-Rust coding agent with minimal context prompts, Neovim-style Lua hooks, `OSC 9` turn alerts, and strict Anthropic API-key/Bedrock ToS hygiene. |
| **Distribution & Acquisition Channels** | Acquires adopters through `tontinton/maki` (`1,594` stars, `258` forks), `maki.sh/install.sh` and `.ps1`, Nix Flakes (`flake.nix`), and Zed `ACP` editor workflows. |
| **Pricing, Packaging & Monetization** | Distributes at `$0` open-source (`MIT`) with BYO keys (`ANTHROPIC_API_KEY`, `CLAUDE_CODE_USE_BEDROCK=1`, `OPENAI_API_KEY`, `XAI_API_KEY`, `GEMINI_API_KEY`, `maki auth login`); paid plans remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer installs via `install.sh` or Nix, authenticates provider keys, writes Lua hooks to rewrite tool calls or redact secrets, mounts `MCP` servers, and receives `OSC 9` notifications. |
| **Ecosystem, Partnerships & Moats** | Disciplined Rust hygiene (`deny.toml`, `clippy.toml`, `.stylua.toml`), dual `stdio`/HTTP `MCP` with OAuth, `ACP` Zed integration, and explicit anti-OAuth-ban compliance build developer trust. |
| **Retention, Expansion & Risks** | Pre-`1.0` churn (`237` open issues), un-sandboxed Lua argument-rewriting risk, plaintext shell env keys, and lack of CoW worktrees, merge queues, or GUI/Mobile surfaces cap expansion (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Trigger displacement when teams outgrow single-terminal `v0.8.x` pre-`1.0` churn, need parallel CoW worktrees and merge queues, or audit un-sandboxed Lua tool-rewrite hooks.
* Preserve `MCP` servers, `ACP` workflows, concise prompts, and Anthropic key/Bedrock ToS rules on `srx` and `srxd`. Upgrade Lua hooks into `WASI 0.3` + `Cedar` policies (`ADR-0007`) and `Refinery` queues (`ADR-0005`).
* Counter optional user scripts with host-enforced security: mandatory `srx-proxy` secret redaction, `ByoProxyInjected` keyring custody, and six-surface supervision combining `OSC 9` with `iroh` mobile push alerts (`ADR-0001`).

---

## How Sharbh Surpasses or Uses This

### What Makes Maki Effective Today

* Combines a crisp pure-Rust `MIT` codebase (`v0.8.1`) with concise context prompts, Neovim-style Lua pre/post hooks, `OSC 9` alerts, `stdio`/HTTP `MCP` with OAuth, `ACP`, and strict Anthropic ToS compliance.

### How Sharbh Outperforms or Uses It

* **Built-in redaction + immutable `Cedar`:** Turns optional Lua secret filtering and call rewriting into mandatory, host-enforced `srx-proxy` redaction and `WASI 0.3` + `Cedar` capability policies (`ADR-0007`).
* **CoW worktrees and six-surface parity:** Extends single-loop `TUI`/`ACP` workflows with parallel worktrees, `Refinery` merge queues, native GUI editor, Web, and Mobile alerts (`ADR-0001`, `ADR-0005`).
* **Keeps ToS hygiene and concise prompts:** Matches Maki's strict Anthropic API-key/Bedrock rule and minimal token budgets under pure `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on optional user Lua scripts for security-critical secret redaction.
* Allowing untrusted plugins to rewrite tool arguments below policy gates.
* Terminal-only surface lacking native worktree and merge-queue primitives.

---

## Primary Sources

* [tontinton/maki Repository (MIT)](https://github.com/tontinton/maki)
* [Maki Official Site](https://maki.sh)
* [tontinton/maki Releases](https://github.com/tontinton/maki/releases)

---

## Cross-References

* [AIChat Dossier](../aichat/README.md)
* [rpi (pi-rust) Dossier](../pi-rust/README.md)
* [xibe Dossier](../xibe/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
