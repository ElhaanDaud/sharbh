# Claw Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [ultraworkers/claw-code](https://github.com/ultraworkers/claw-code)
* **Access & License:** Open-source, **MIT** *(agent-managed clean-room Rust reconstruction; crates.io stub is a notice placeholder only)*
* **Language / Stack:** **Rust** (`claw` binary) plus companion Python reference workspace
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ultraworkers/claw-code` | SPDX `MIT` | release `v0.1.206` | stars `194,222` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

* **Pure-Rust `claw` CLI harness:** Reconstructs terminal coding-agent `REPL` loops, prompt compaction, tool execution, and session state in `MIT`-licensed Rust.
* **Source-build Cargo workflow:** Compiles the native `claw` binary via `cd rust && cargo build --release` because `cargo install claw-code` publishes only a notice stub.
* **Built-in diagnostic slash verbs:** Exposes `/doctor`, `/context`, `/tasks`, `/mcp`, and `/telemetry` inside the interactive terminal loop to inspect runtime state.
* **Review and orchestration commands:** Provides `/review`, `/security-review`, `/advisor`, `/insights`, `/agents`, `/subagent`, `/team`, `/skills`, and `/cron` directly from the `REPL`.
* **Desktop and provider discovery:** Exposes `/desktop` and `/providers` slash commands and stays a terminal-first harness without a native GUI editor.
* **Multi-provider API routing:** Connects Anthropic, `OpenAI`, and local `OpenAI`-compatible backends (`Ollama`, `llama.cpp`, `vLLM`) without proprietary `OAuth` locks.
* **Borrowed `.claude.*` configuration:** Reads workspace defaults from `.claude.json` and local overrides from `.claude/settings.local`, mixing state with Anthropic's CLI namespace.
* **Ambient environment credentials:** Authenticates upstream model requests through plaintext environment variables such as `ANTHROPIC_API_KEY` visible to child tool processes.
* **Zero-human repository stewardship:** Operates `ultraworkers/claw-code` as an autonomous agent-managed repository without direct human commits or SSH-signed release trails.
* **Companion Python workspace:** Keeps a reference Python workspace alongside `rust/` and focuses active native CLI development inside the Rust crate tree.
* **Sharbh isolated `.srx/` replacement:** Supersedes `claw` with human-signed `Refinery` merges, `.srx/` isolation, `ByoProxyInjected` keyring secrets, `srx-sandbox`, `Landlock`/`Seatbelt`/`Cedar`, and `srx-audit.db` (`ADR-0001`, `ADR-0006`, `ADR-0007`).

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

## SWOT Analysis

* **Strengths:** Pure-Rust `MIT` harness with rich built-in diagnostic slash commands (`/doctor`, `/context`, `/security-review`, `/tasks`), local OpenAI-compatible routing, and `194,265` stars (`v0.1.188`).
* **Weaknesses:** "No human intervention" maintenance model weakens audit trust; crates.io stub hazard; borrows `.claude.*` config files; plaintext env-var API keys.
* **Opportunities:** Validates demand for first-party Rust CLI diagnostic parity (`doctor`, `context`, `tasks`, `security-review`, `providers`) inside `.srx/` (`ADR-0006`).
* **Threats:** Zero-human commits can introduce silent regressions or supply-chain exposure in enterprise deployments.

---

## Competitive Positioning and TCO

| Dimension | Claw Code (`v0.1.188`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | Native Rust binary (`unmeasured`) | Target `<15 MB` `srxd` base RSS |
| Stewardship | Zero-human autonomous commits | Human SSH-signed `Refinery` merges |
| Config namespace | Reuses `.claude.json` | Isolated `.srx/` namespace |
| Credential storage | Plaintext env-var API keys | OS keyring + `ByoProxyInjected` |
| OS sandbox | Unverified uniform confinement | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Human-reviewed releases and isolated `.srx/` configs prevent rival config collisions and cut regression-triage time.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants fast Rust coding-agent loops with built-in `/doctor`, `/context`, and `/security-review` commands.
* **Local-model operator:** Wants straightforward routing to `Ollama`, `llama.cpp`, and `vLLM` endpoints without vendor OAuth locks.
* **Enterprise security team:** Wants human-stewarded signed releases and OS-keyring credentials instead of plaintext env vars.
* **Switching costs:** Low; operators build Sharbh cleanly without source-build crates.io traps and keep local OpenAI-compatible routing with zero lock-in.

---

## STRIDE Threat Model

| Category | Risk in Claw Code (`v0.1.188`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Crates.io placeholder confuses installers | Publish verified signed official binaries |
| **Tampering** | Zero-human commits introduce silent regressions | Deterministic gates + cold review + SSH signing |
| **Repudiation** | Missing human approval trail on releases | Signed wave promotion + `srx-audit.db` |
| **Information Disclosure** | Env-var API keys exposed to agent children | Host-side `ByoProxyInjected` keyring vault |
| **Denial of Service** | Unchecked autonomous churn breaks builds | Pinned releases + rollback snapshots |
| **Elevation of Privilege** | Inherited `.claude.*` trust hazards | Isolated `.srx/` namespace + `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| User runs `cargo install claw-code` | Gets notice stub only | Low | Non-functional binary | Ship real signed crate & installer |
| Plaintext env-var key leak | API credential theft | High | Secret scanner / audit alert | Use OS keyring + egress proxy injection |
| Autonomous bad commit lands | Security or runtime regression | High | Missing human review receipt | Require human-signed `Refinery` merge |
| Shared `.claude.*` config collision | Unexpected trust inheritance | Medium | Config conflict check | Keep dedicated `.srx/` config root |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers and local-model operators (`Ollama`, `llama.cpp`, `vLLM`) who want a fast `MIT` Rust CLI with slash diagnostics. |
| **Positioning & Messaging** | Autonomous Rust `claw` binary reconstructs coding REPLs, `/doctor`, `/context`, `/security-review`, and `/cron` without Node.js bloat. |
| **Distribution & Acquisition Channels** | Viral `MIT` GitHub repository (`194,222` stars, `v0.1.206`) spread through source Cargo builds alongside a crates.io notice stub. |
| **Pricing, Packaging & Monetization** | Free `MIT` project (`$0`); operators bring `ANTHROPIC_API_KEY` or local OpenAI-compatible inference endpoints (`Undisclosed` monetization). |
| **Sales Motion & Adoption Loop** | Developers discover the viral "agent-managed museum exhibit," build `rust/` from source, run `/doctor`, and wire `.claude.json` defaults. |
| **Ecosystem, Partnerships & Moats** | Massive `194K+` star visibility, `.claude.json` familiarity, and wide `/mcp` and `/providers` slash commands create fast trial gravity. |
| **Retention, Expansion & Risks** | Broad slash diagnostics engage solo users; zero-human commit stewardship, crates.io stub traps, and plaintext env keys block enterprise trust. |

### Sharbh Counter-GTM Playbook

* Displace `claw` where zero-human commit stewardship, crates.io notice stubs, and shared `.claude.json` trust collisions prevent production rollout.
* Replace source-built `claw` with human-signed `MIT` `srx` binaries that deliver `doctor`, `context`, `tasks`, and `security-review` across six surfaces (`ADR-0001`, `ADR-0006`).
* Counter unverified autonomous churn with dedicated `.srx/` config isolation, `ByoProxyInjected` OS-keyring secrets, `Cedar` OS sandboxes (`ADR-0007`), and `Refinery` merges.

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
