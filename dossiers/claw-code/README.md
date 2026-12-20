# Claw Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [ultraworkers/claw-code](https://github.com/ultraworkers/claw-code)
* **Access & License:** Open-source, **MIT** *(agent-managed clean-room Rust reconstruction; crates.io stub is a notice placeholder only)*
* **Language / Stack:** **Rust** (`claw` binary) plus companion Python reference workspace
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ultraworkers/claw-code` | SPDX `MIT` | stars `194,265` | release `v0.1.188` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `claw` binary supports one-shot prompt execution and diagnostic subcommands. |
| **TUI** | Partial | Interactive terminal REPL with slash commands. |
| **Desktop GUI** | None | References `/desktop` command discovery; terminal-first harness. |
| **IDE** | None | No built-in code editor or IDE extension. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Crates.io placeholder warning:** `cargo install claw-code` installs a notice stub only; users must build from source via `cd rust && cargo build --release`.
* **Built-in slash diagnostics:** Exposes `/doctor`, `/mcp`, `/agents`, `/skills`, `/tasks`, `/context`, `/desktop`, `/review`, `/advisor`, `/insights`, `/security-review`, `/subagent`, `/team`, `/telemetry`, `/providers`, and `/cron`.

---

## Core Concepts and Technical Mechanisms

* **Autonomous Rust CLI harness:** Reconstructs terminal coding-agent REPL loops, prompt compaction, tool execution, and session state in pure Rust.
* **Wide slash-command diagnostic surface:** Ships first-class inspection verbs (`/doctor`, `/context`, `/tasks`, `/security-review`, `/providers`, `/telemetry`) inside one terminal loop.
* **Multi-provider API routing:** Connects Anthropic, OpenAI, and local OpenAI-compatible endpoints (`Ollama`, `llama.cpp`, `vLLM`) through environment-variable API keys.
* **Agent-maintained repository experiment:** Positioned explicitly as an "agent-managed museum exhibit" evolved without direct human edits.

```mermaid
flowchart LR
    Cli["claw Binary (Rust)"] --> Loop["REPL Loop + Prompt Compaction"]
    Loop --> Slash["/doctor /context /tasks /review /security-review /cron"]
    Loop --> Prov["Anthropic / OpenAI / Ollama / vLLM"]
    Cfg[".claude.json + .claude/settings.local + Env Vars"] --> Cli
```

---

## Release Notes and Feature Evolution

* **`v0.1.188` (`2026-12-20`):** Rapid autonomous release cadence reaching `194,265` GitHub stars (`MIT`). Added Rust rewrite under `rust/`, `/doctor` environment diagnostics, `/security-review`, `/subagent`, `/team`, `/cron`, `/providers`, and `/insights` slash commands, plus OpenAI-compatible local backend support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Shared config file:** Reads `.claude.json` for shared workspace defaults.
* **Local overrides:** Reads `.claude/settings.local` for local environment adjustments.
* **Authentication:** Uses environment variables (`ANTHROPIC_API_KEY`, OpenAI-compatible keys) rather than proprietary subscription OAuth logins.

---

## Developer Workflow Analysis

1. **Source build:** Developer clones the repo and runs `cd rust && cargo build --release` to produce `claw` (avoiding the crates.io stub).
2. **Health check:** Developer executes `/doctor` to verify API keys, model access, and tool availability.
3. **Interactive loop:** Developer runs coding prompts in the terminal REPL, inspecting state via `/context`, `/tasks`, and `/mcp`.
4. **Review and automation:** Developer invokes `/review`, `/security-review`, `/subagent`, or `/cron` directly from slash commands.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native Rust binary avoids Node.js/Bun footprint).
* **GitHub traction:** `194,265` stars on `ultraworkers/claw-code` (`MIT`), release `v0.1.188` (`2026-12-20`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on environment-variable keys and harness checks; lacks verified uniform `Landlock`/`Seatbelt`/microVM confinement and `Cedar` policies.
* **Supply-chain note:** Crates.io name holds a placeholder stub; autonomous zero-human commits raise code-audit and regression-review concerns.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-20`.
* **User pain points:** Reading `.claude.json` / `.claude/settings.local` risks inheriting rival config-trust hazards; zero-human maintenance creates unpredictable churn.

---

## Architectural Trade-offs and Limitations

* **No human security stewardship:** "No human intervention" repository model weakens trust for enterprise or security-critical adoption.
* **Single-surface CLI/REPL:** Lacks native GPU editor, CoW worktrees, `Refinery` merge queue, mobile companion, and blind oracle.
* **Borrowed config namespace:** Reusing `.claude.*` filenames mixes tool state with Anthropic's CLI.

---

## How Sharbh Surpasses or Uses This

### What Makes Claw Code Effective Today

* Proves massive demand for a pure-Rust, `MIT`-licensed terminal coding agent with rich built-in diagnostic slash commands (`/doctor`, `/context`, `/security-review`, `/tasks`).
* Supports local OpenAI-compatible backends cleanly via API keys.

### How Sharbh Outperforms or Uses It

* **Dedicated `.srx/` config namespace + human-signed `Refinery`:** Keeps Sharbh's state isolated from `.claude.*` and promotes code only through deterministic gates, cold review, and human SSH signatures (`ADR-0006`, `ADR-0007`).
* **Unified `srx` diagnostic parity:** Builds first-party `doctor`, `context`, `tasks`, `security-review`, and `providers` commands across CLI, TUI, Desktop, Web, and Mobile (`ADR-0001`).
* **OS sandbox + OS-keyring vault:** Eliminates plaintext env-var API key exposure with host-side `ByoProxyInjected` auth and `srx-sandbox`. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Autonomous zero-human maintenance with unverified supply-chain guarantees.
* Reusing another vendor's `.claude.json` config files.
* Environment-variable plaintext API key handling inside agent processes.

---

## Primary Sources

* [ultraworkers/claw-code Repository (MIT)](https://github.com/ultraworkers/claw-code)
* [ultraworkers/claw-code Releases](https://github.com/ultraworkers/claw-code/releases)
* [Kaino Claw Code Technical Overview](https://kaino.dev)

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [Grok Build Dossier](../grok-build/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
