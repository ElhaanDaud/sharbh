# AIChat

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [sigoden/aichat](https://github.com/sigoden/aichat)
* **Access & License:** Open-source, **Apache-2.0** *(dual `LICENSE-APACHE` and `LICENSE-MIT`; GitHub API detects `Apache-2.0`)*
* **Language / Stack:** **Rust** single binary (`Cargo.toml`, `models.yaml`, `config.example.yaml`, `config.agent.example.yaml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **AIChat** (`sigoden/aichat`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigoden/aichat` | SPDX `Apache-2.0` | release `v0.30.0` | stars `10,665` | pushed `2026-02-23` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships CMD mode, Shell Assistant, and scriptable pipes from one static binary. |
| **TUI** | Full | Interactive Chat-REPL mode with roles, sessions, and macros. |
| **Desktop GUI** | None | Terminal-only Rust CLI tool. |
| **IDE** | None | No built-in editor or IDE extension documented in the root README. |
| **Web** | None | No browser workbench UI. |
| **Mobile** | Partial | Packages cleanly for Android Termux (`pkg install aichat`). |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Broad package matrix:** Installs via `cargo install aichat`, `brew install aichat`, `scoop install aichat`, `pkg install aichat` (Termux), and prebuilt release binaries.
* **Shell task automation:** Ships `Argcfile.sh` and `scripts/` alongside `config.example.yaml` and `config.agent.example.yaml`.
* **Declarative model catalog:** Maintains provider and model definitions inside root `models.yaml`.

---

## Core Concepts and Technical Mechanisms

* **All-in-one Rust LLM CLI:** Combines Shell Assistant, CMD mode, interactive REPL mode, Roles, Sessions, Macros, RAG, AI Tools, and Agents in one static executable.
* **Multi-provider YAML routing:** Declares heterogeneous LLM backends inside `models.yaml` and `config.example.yaml` with zero code edits.
* **Composable Roles and Macros:** Packages a prompt and model configuration into reusable Roles and repeatable Macros.
* **Multi-form input:** Accepts piped stdin, files, and terminal queries across CMD and REPL workflows.
* **Built-in local RAG and Tools:** Pairs document retrieval with external AI tools and agent YAML configs (`config.agent.example.yaml`).
* **Cross-platform install paths:** Supports `cargo install aichat`, `brew install aichat`, `scoop install aichat`, and `pkg install aichat`.
* **Task automation layout:** Uses `Argcfile.sh` and helper scripts inside `scripts/` to build and maintain releases.
* **Dual permissive license:** Ships under `MIT` (`LICENSE-MIT`) or `Apache-2.0` (`LICENSE-APACHE`).
* **Workspace config baseline:** Uses `Cargo.toml` with zero external runtime daemon requirements in `sigoden/aichat`.
* **Sharbh parity boundary:** Targets `.srx/config.toml` with `Cedar` policy, `Landlock`, and `Seatbelt` isolation instead of an unguarded shell wrapper.

```mermaid
flowchart LR
    Cli["aichat Single Binary (Rust)"] --> Modes["CMD / REPL / Shell Assistant"]
    Modes --> Cfg["models.yaml + config.example.yaml"]
    Modes --> Roles["Roles + Sessions + Macros"]
    Modes --> Ext["Local RAG + AI Tools + Agents"]
```

---

## Release Notes and Feature Evolution

* **`v0.30.0` (`2025-07-06`, pushed `2026-02-23`, `10,665` stars, `771` forks, `Apache-2.0`):** Mature dual-licensed (`Apache-2.0` / `MIT`) Rust CLI covering multi-provider routing, Shell Assistant, CMD/REPL modes, Roles, Sessions, Macros, local RAG, and YAML-configured AI Tools & Agents across Linux, macOS, Windows Scoop, and Android Termux.

---

## Application Settings, Keybindings, and Configuration Schema

* **Base configuration:** Mirrors `config.example.yaml` for provider credentials, default models, and CLI behavior.
* **Agent configuration:** Uses `config.agent.example.yaml` for tool-enabled agent definitions.
* **Model catalog:** Lists supported provider endpoints and model capabilities inside `models.yaml`.
* **Cross-OS packaging:** Publishes Cargo, Homebrew, Linuxbrew, Scoop, Termux, and prebuilt binary artifacts.

---

## Developer Workflow Analysis

1. **Install single binary:** Engineer runs `cargo install aichat`, `brew install aichat`, `scoop install aichat`, or `pkg install aichat`.
2. **Configure providers:** Operator populates provider keys and models based on `config.example.yaml` and `models.yaml`.
3. **Run CMD or Shell Assistant:** Developer pipes files or asks for shell commands directly from the terminal.
4. **Launch Chat-REPL or Agent:** User switches to REPL mode with saved Roles, Sessions, Macros, RAG, or YAML Agents.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native Rust binary avoids JS/Python runtime baseline).
* **GitHub traction:** `10,665` stars and `771` forks on `sigoden/aichat` (`Apache-2.0`), release `v0.30.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Shell Assistant and tool execution:** Generating and executing shell commands or agent tools from YAML requires host OS sandboxing (`Landlock`/`Seatbelt`) to prevent destructive runs.
* **Slowing release cadence:** Last tagged release is `v0.30.0` (`2025-07-06`), with last push `2026-02-23`; lags newer `MCP` and `ACP v2` standards.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `114` open issues; YAML config stores plaintext secrets if users avoid external helpers; lacks native code editing, CoW worktrees, and merge queues.

---

## Architectural Trade-offs and Limitations

* **General LLM CLI vs coding ADE:** Built around single-user chat, shell commands, and macros rather than multi-agent CoW worktrees, `Tree-sitter`/`SCIP` indexing, and `Refinery` merge queues.
* **No `MCP`/`ACP` core:** Relies on custom YAML tool schemas instead of modern open `MCP` and `ACP v2` ecosystems.
* **Terminal-only surface:** Provides no Desktop GUI, native editor, Web portal, or mobile companion app beyond Termux CLI.

---

## SWOT Analysis

* **Strengths:** Battle-tested dual-licensed (`Apache-2.0` / `MIT`) Rust single binary (`10,665` stars), zero-friction Unix pipe/CMD/REPL UX, Roles/Macros, Termux/Scoop/Brew packaging, and clean YAML config.
* **Weaknesses:** Stagnant release tag since `2025-07-06`, custom tool schema instead of `MCP`/`ACP`, no uniform OS sandbox default, and no CoW worktree or GUI ADE features.
* **Opportunities:** Validates keeping a fast static-binary CMD/REPL/pipe mode (`srx ask`, `srx run`) with reusable Roles and Macros inside Sharbh (`ADR-0006`).
* **Threats:** Newer Rust coding harnesses supporting `MCP`, `ACP`, OS sandboxes, and Lua/WASM extensions rapidly supersede static 2025 LLM CLIs.

---

## Competitive Positioning and TCO

| Dimension | AIChat (`v0.30.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` (dual `MIT`) | Clean-room `MIT` core |
| Runtime binary | Static Rust binary | Static Rust `srx` / `srxd` |
| Protocol support | Custom YAML tools | `MCP`, `ACP v2`, `LSP`, `SCIP` |
| OS sandbox | Operator-managed shell | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Credential storage | YAML / env vars | OS keyring + `ByoProxyInjected` |
| Multi-agent VCS | Single CLI session | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** A unified `srx` binary keeps AIChat's Unix-pipe speed while adding `MCP`, `ACP`, OS sandboxing, and multi-surface parity.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants fast Unix-pipe CMD queries, Shell Assistant prompts, and saved Roles in one static binary.
* **Mobile/Termux operator:** Wants a tiny Rust CLI that runs cleanly on constrained hardware with zero Node/Python setup.
* **Enterprise security team:** Needs `MCP`/`ACP`, OS-keyring credentials, and default OS sandboxing beyond YAML shell tools.
* **Switching costs:** Low; YAML roles, model catalogs, and pipe workflows map cleanly into `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in AIChat (`v0.30.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale `models.yaml` routes to deprecated endpoints | Live verified route catalog in `srx-router` |
| **Tampering** | Untrusted YAML agent modifies host files | Repo trust gates + CoW worktrees |
| **Repudiation** | Local session logs lack signing | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Plaintext API keys inside YAML config | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded RAG/tool loops drain budget | Hard token and step caps inside `srxd` |
| **Elevation of Privilege** | Shell Assistant executes destructive command | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| User runs suggested shell command blindly | Destructive host action | High | Command safety check | Sandbox execution + explicit blast-radius card |
| API key stored in tracked YAML file | Credential leak in Git | High | Pre-commit secret scanner | Reject plaintext keys in config parser |
| Stale `v0.30.0` misses new model APIs | Broken provider calls | Medium | Release drift alert | Keep active `srx-llm` provider registry |
| Custom tool format locks users in | Migration friction | Low | Protocol check | Standardize on `MCP` and `WASI 0.3` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal power users, DevOps engineers, and Android Termux operators who want a fast static Rust binary for piped LLM prompts and shell commands. |
| **Positioning & Messaging** | Markets an all-in-one Rust LLM CLI that unites CMD mode, Shell Assistant, interactive Chat-REPL, Roles, Sessions, Macros, and local RAG. |
| **Distribution & Acquisition Channels** | Distributes broadly via `cargo install aichat`, Homebrew, Scoop, Termux (`pkg install aichat`), and GitHub (`sigoden/aichat`, `10,665` stars, `771` forks). |
| **Pricing, Packaging & Monetization** | Ships completely free under dual `Apache-2.0` and `MIT` terms (`v0.30.0`); users bring their own provider keys inside `models.yaml` and `config.example.yaml`. |
| **Sales Motion & Adoption Loop** | Pure bottom-up CLI loop: install static binary, populate `models.yaml`, pipe stdin into CMD mode, and save reusable Roles or Macros. |
| **Ecosystem, Partnerships & Moats** | Broad multi-provider YAML model catalog and unmatched cross-OS package availability (Linux, macOS, Windows Scoop, Android Termux). |
| **Retention, Expansion & Risks** | No tagged release since `v0.30.0` (`2025-07-06`, last pushed `2026-02-23`), `114` open issues, custom YAML tools instead of `MCP`/`ACP`, plaintext keys, and no OS sandbox. |

### Sharbh Counter-GTM Playbook

* Win over terminal engineers who like `aichat`'s Unix-pipe speed yet hit its `2025-07-06` release freeze and absent `MCP`/`ACP` tool ecosystem.
* Migrate `models.yaml` and Roles into `.srx/config.toml` with `srx-router`, `srx-llm`, `ByoProxyInjected` OS-keyring secrets, `Landlock`/`Seatbelt` confinement, and `Refinery` worktrees (`ADR-0005`, `ADR-0006`, `ADR-0007`).
* Message Sharbh as the active `MIT` pure-Rust successor that keeps single-binary CLI velocity and adds `MCP`, `ACP v2`, `WASI 0.3`, and `srx-audit.db` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes AIChat Effective Today

* Proves enduring demand (`10,665` stars) for a compact, pure-Rust single binary uniting Unix pipes, CMD mode, Chat-REPL, Roles, Macros, and Termux/Scoop/Brew distribution.

### How Sharbh Outperforms or Uses It

* **Modern open protocols:** Replaces custom YAML tool definitions with first-class `MCP`, `ACP v2`, `LSP`, `SCIP`, and `WASI 0.3` components (`ADR-0006`).
* **Hardened defaults:** Adds `Landlock`/`Seatbelt`/`Cedar` sandboxing and OS-keyring `ByoProxyInjected` auth around every shell and agent call (`ADR-0007`).
* **Full ADE workflow:** Keeps fast single-binary CLI/pipe ergonomics while adding CoW worktrees, `Refinery` merge queues, and cross-OS GUI/Web/Mobile surfaces under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom non-`MCP` tool YAML schemas isolated from open standards.
* Stagnant release cycles (`2025-07-06`) lagging active model protocols.
* Plaintext YAML credential storage and un-sandboxed shell execution.

---

## Primary Sources

* [sigoden/aichat Repository (Apache-2.0 / MIT)](https://github.com/sigoden/aichat)
* [sigoden/aichat Releases](https://github.com/sigoden/aichat/releases)

---

## Cross-References

* [LLM (Simon Willison) Dossier](../simonw-llm/README.md)
* [Maki Dossier](../maki/README.md)
* [xibe Dossier](../xibe/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
