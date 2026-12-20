# Goose (`aaif-goose/goose`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [aaif-goose/goose](https://github.com/aaif-goose/goose) *(formerly `block/goose`; governed by Linux Foundation AAIF)* | [goose-docs.ai](https://goose-docs.ai)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** core harness (`oi-kit`, `tokio` actors, native `OTLP`) + `MCP` / `MCP Apps` extensions + YAML Recipes + Electron desktop wrapper
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aaif-goose/goose` | SPDX `Apache-2.0` | release `v1.64.0` | stars `57,915` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pure-Rust interactive and headless CI runner executing YAML Recipes and MCP extensions. |
| **TUI** | Partial | Terminal session REPL driven by the Rust CLI binary. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop shell rendering interactive **MCP Apps** forms and buttons. |
| **IDE** | Companion | Exposes `ACP` mode so external editors (Zed, JetBrains) attach directly to Goose. |
| **Web** | Partial | Local web/desktop previews; `MCP Apps` render sandboxed UI widgets inside Goose Desktop. |
| **Mobile** | None | No first-party native mobile app. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Org transfer verified:** Upstream repository migrated from `block/goose` to **`aaif-goose/goose`** under the Linux Foundation **Agentic AI Foundation (AAIF)**.
* **Declarative Recipes (YAML):** Packages system prompts, required MCP extensions, typed parameters, retry policies, and subrecipes into Git-versioned YAML files.
* **Modular `oi-kit` extraction:** Factors core agent execution primitives into reusable Rust building blocks (`oi-kit`).
* **Native `OTLP` export:** Emits OpenTelemetry traces and metrics covering token burn, session duration, and tool-call latency.

---

## Core Concepts and Technical Mechanisms

* **No-framework Rust runtime (`tokio`):** Avoids bloated third-party Python orchestration frameworks in favor of a direct `tokio` async actor loop with `Arc`/`Mutex` state and schema-validated structured outputs.
* **MCP-everything extension model:** Connects `70+` built-in extensions and community MCP servers rather than proprietary plugin APIs, exposing tools, data sources, and interactive **MCP Apps** UI panels.
* **Version-controlled YAML Recipes:** Turns repeatable engineering workflows (triage, migrations, doc audits) into shareable declarative artifacts executable identically in local shells and CI/CD pipelines.
* **Parallel and sequential subagents:** Spawns isolated subagent instances with scoped extension allowlists and subrecipe profiles so specialized tasks do not pollute primary conversation context.
* **Defense-in-depth checks:** Combines prompt-injection heuristics, permission gates, sandboxed Code Mode execution, and adversarial reviewer loops.
* **ACP compatibility:** Acts as an ACP agent server so external editors reuse Goose sessions and MCP configs.

```mermaid
flowchart LR
    Cli["goose CLI / Desktop / ACP Host"] --> Core["Rust Core (oi-kit + tokio actors)"]
    Recipe["YAML Recipes + Subrecipes"] --> Core
    Core --> Sub["Isolated Subagents"]
    Core --> Mcp["70+ MCP Extensions + MCP Apps"]
    Core --> Otel["Native OTLP Traces & Metrics"]
```

---

## Release Notes and Feature Evolution

* **`v1.61.0` – `v1.64.0` (Dec 2026, AAIF Governance):** Following transfer from `block/goose` to Linux Foundation **AAIF** (`aaif-goose/goose`), added robust **ACP** server support (hosting inside Zed, JetBrains, and VS Code), declarative YAML provider specs for custom gateways, improved session imports and compaction, refined tool-approval states, and Databricks/OAuth token fixes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** `~/.config/goose/config.yaml` (macOS/Linux) or `%APPDATA%\Block\goose\config\config.yaml` (Windows), alongside companion `permission.yaml` and `secrets.yaml`.
* **Key YAML fields:** `active_provider`, `providers:`, `mcpServers:`, `GOOSE_TEMPERATURE`, and `GOOSE_MAX_TOKENS`.
* **Execution modes (`GOOSE_MODE` or `/mode`):**
  * `auto` (default): runs edits, shell commands, and tools autonomously without prompts.
  * `approve`: pauses for manual confirmation before every tool call.
  * `smart_approve`: auto-approves read-only/low-risk calls and prompts on structural writes.
* **Context files:** Reads `AGENTS.md` then `.goosehints` (global `~/.config/goose/.goosehints`); override search list with `CONTEXT_FILE_NAMES='["CLAUDE.md",".goosehints","AGENTS.md"]'`.
* **Recipes CLI:** `goose recipe validate recipe.yaml` and `goose run --recipe recipe.yaml --params key=value`.

---

## Developer Workflow Analysis

1. **Extension and hint setup:** Developer configures MCP servers in `config.yaml` and repo guidelines in `AGENTS.md` or `.goosehints`.
2. **Mode selection:** Developer toggles `/mode` between `approve`, `smart_approve`, and `auto` matching task risk.
3. **Interactive or Recipe run:** For repeatable tasks (migrations, triage, audits), developer validates and runs a Git-versioned YAML Recipe with typed `--params`.
4. **Subagent delegation:** Goose spawns scoped subagents with restricted extension allowlists to protect main context.
5. **Telemetry & editor hosting:** Native `OTLP` exports token/latency traces; external IDEs attach directly via `ACP`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `57,915` GitHub stars (`aaif-goose/goose`, `v1.64.0`, pushed `2026-12-19`).
* **Extension ecosystem:** `70+` built-in MCP extensions alongside community servers.
* **Idle RSS and startup:** Exact CLI idle RSS and `oi-kit` latency vs. Sharbh `srx-agent` remain `Unmeasured` inside Sharbh's benchmark harness (note desktop shell uses Electron).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on human-in-the-loop permission prompts, prompt-injection heuristics, and optional sandboxed Code Mode. Local host extensions still execute inside host user context unless externally containerized or OS-jailed.
* **CVEs and advisories:** No critical core Rust memory-corruption CVEs disclosed in NVD summaries as of `2026-12-20`; primary risk tracks untrusted third-party MCP server descriptions and broad local extension permissions.
* **Electron desktop weight (pain point):** Ships an Electron shell for Goose Desktop despite having a lean pure-Rust agent core.
* **No local multi-worktree DAG or blind oracle (pain point):** Recipes orchestrate sequential/parallel subagents inside one workspace rather than CoW worktrees, `Refinery` merge queues, and isolated `srx-oracle` custody.

---

## Architectural Trade-offs and Limitations

* **Desktop shell mismatch:** Pairing a pure-Rust engine with an Electron desktop UI forfeits native `<50 MB` idle RSS on desktop.
* **Heuristic vs. formal policy:** Prompt-injection detection and adversarial LLM review cannot guarantee the deterministic invariants of Z3-analyzable `Cedar` policies.
* **No integrated editor, LSP, or VCS stack:** Focuses strictly on general-purpose agent execution and MCP extensions.
* **Repo migration tracking:** Downstream tooling referencing `block/goose` should update to `aaif-goose/goose`.

---

## How Sharbh Surpasses or Uses This

### What Makes Goose Effective Today

* Validates the pure-Rust, no-framework `tokio` agent core (`oi-kit`), native `OTLP` observability, and `Apache-2.0` Linux Foundation (`AAIF`) governance.
* Sets the reference standard for `MCP Apps` interactive widgets and Git-versioned declarative YAML Recipes.

### How Sharbh Outperforms or Uses It

* **`Foundation` candidate behind `LlmTransport` / `srx-agent`:** Evaluates `oi-kit` (`Apache-2.0`) alongside `opencode-ai` (`MIT`) and `genai` inside Sharbh's `LlmTransport` ADR (`ADR-0002`, `ADR-0004`), adopting native `OTLP` (`AdeSpanEvent`) and `MCP Apps` with TUI fallback.
* **Pure-Rust desktop without Electron:** Pairs the Rust agent core with native `gpui` / `Ratatui` surfaces (`srx-ui` / `srx-tui`) instead of Electron.
* **Hard `Cedar` + OS sandboxing:** Replaces heuristic reviewer loops with Z3-verifiable `Cedar` policies, `Landlock`/`Seatbelt`/microVM confinement, and blind `srx-oracle` gates. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron desktop UI wrapping a pure-Rust core runtime.
* Heuristic prompt-injection guards standing in for deterministic OS + `Cedar` boundaries.
* Single-workspace subagents lacking CoW worktrees and sequential `Refinery` merge queues.

---

## Primary Sources

* [Goose GitHub Repository (`aaif-goose/goose`)](https://github.com/aaif-goose/goose)
* [Goose Official Documentation](https://goose-docs.ai)
* [Goose Subagents Documentation](https://goose-docs.ai)
* [Goose Releases (`v1.64.0`)](https://github.com/aaif-goose/goose/releases)

---

## Cross-References

* [MCP Dossier](../mcp/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
