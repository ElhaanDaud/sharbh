# GitHub Copilot CLI (`github/copilot-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [github/copilot-cli](https://github.com/github/copilot-cli)
* **Access & License:** **Proprietary**
* **Language / Stack:** Node.js / standalone binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot CLI** (`github/copilot-cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/copilot-cli` | SPDX `NOASSERTION` | release `v1.0.129` | stars `11,598` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official `github/copilot-cli` terminal agent in local Git worktrees with scripting flags (`--json`). |
| **TUI** | Full | Interactive terminal prompt, diff view, and approval controls. |
| **Desktop GUI** | None | No standalone desktop app for Copilot CLI. |
| **IDE** | Separate | VS Code, JetBrains, Xcode, and Visual Studio ship separate Copilot extensions. |
| **Web** | Separate | GitHub web offers Copilot Agent HQ cloud tasks. |
| **Mobile** | Separate | GitHub Mobile exposes cloud task review, not local CLI. |
| **Tablet** | None | No dedicated tablet client exists for Copilot CLI. |
| **TV** | None | No TV client exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config root override:** `COPILOT_HOME` relocates `~/.copilot/config.json` and `~/.copilot/mcp-config.json` (`%USERPROFILE%\.copilot\` on Windows).
* **Enterprise host flag:** `--host` targets custom GitHub Enterprise endpoints; `--global` and `--local` scope config writes.
* **Automation output:** `--json` emits machine-readable lists and responses for shell scripts and CI hooks.
* **MCP helper subcommand:** `copilot mcp add` updates MCP server entries without manual JSON edits.

---

## Core Concepts and Technical Mechanisms

* **Worktree-aware terminal agent:** Runs interactive or scripted tasks inside local Git repositories integrated with GitHub Copilot seats and PR workflows.
* **Folder trust gate:** Stores explicitly approved directories inside `trustedFolders` in `~/.copilot/config.json` before loading project-level configs.
* **Portable MCP wiring:** Reads user `~/.copilot/mcp-config.json` and portable workspace `.mcp.json` using `"mcpServers"` definitions.

```mermaid
flowchart LR
    User["Developer / Script (--json)"] --> Cli["github/copilot-cli (Proprietary)"]
    Cli --> Cfg["~/.copilot/config.json (trustedFolders)"]
    Cli --> Mcp["~/.copilot/mcp-config.json / .mcp.json"]
    Cli --> Gh["GitHub Cloud / Enterprise (--host)"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.129` (`pushed 2026-12-18`, `11,598` stars, `Proprietary`):** Active terminal agent release line tying local Git-worktree execution, `copilot mcp add`, and interactive diff approvals to GitHub Copilot subscriptions.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `~/.copilot/config.json` (`COPILOT_HOME`) | JSON containing `trustedFolders` directory list | Signed repo trust receipts (`srx-kernel`) |
| **MCP registry** | `~/.copilot/mcp-config.json`, `.mcp.json` | Top-level `"mcpServers"` (`stdio` / HTTP); `copilot mcp add` | `srx-mcp` lazy server registry |
| **Enterprise & scope flags** | `--host`, `--global`, `--local` | Selects GitHub Enterprise host and config scope | `srx config` profile layers |
| **Machine output** | `--json` | Outputs structured JSON responses for automation | `srx --json` output contract |

---

## Developer Workflow Analysis

1. **Trust repository:** Developer adds a project path to `trustedFolders` inside `~/.copilot/config.json` before running autonomous tasks.
2. **Register MCP tools:** Developer invokes `copilot mcp add` to wire Playwright or database servers into `~/.copilot/mcp-config.json`.
3. **Interactive worktree run:** Developer launches the TUI inside a local Git worktree, inspects diffs, and answers approval prompts.
4. **Scripted or enterprise run:** CI scripts pass `--json` for structured output and `--host` to target GitHub Enterprise instances.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `11,598` GitHub stars (`github/copilot-cli`, `v1.0.129`, pushed `2026-12-18`).
* **Runtime footprint:** Proprietary Node.js/standalone binary idle RSS remains `Unmeasured` inside Sharbh CI compared to `srx-agent` (`<40 MB` target).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Uses `trustedFolders` checks and interactive terminal approvals; lacks kernel-enforced `Landlock`/`Seatbelt`/microVM isolation and `Cedar` policies around child commands.
* **CVEs and advisories:** No standalone NVD CVE catalogued here as of `2026-12-20`; closed-source packaging blocks independent auditing.
* **Subscription lock-in (pain point):** Requires paid GitHub Copilot authentication and cloud endpoints with zero offline local-model mode.

---

## Architectural Trade-offs and Limitations

* **Closed-source and GitHub subscription lock-in:** Requires paid Copilot authentication and GitHub-hosted cloud endpoints; zero reusable crates or offline local-model execution.
* **External runtime dependency:** Runs as a closed binary/Node.js tool outside Sharbh's immutable `Cedar` policy and `srx-oracle` holdout boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Familiar terminal workflow for developers already paying for GitHub Copilot seats and working inside GitHub-hosted repositories.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy for users bringing existing Copilot subscriptions.
* **Offline-capable pure-Rust primary runtime:** Sharbh delivers CoW worktree execution, Task DAG IR orchestration, local LLM routing (`srx-llm`), and sequential **Refinery** merges with zero Copilot seat or cloud dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source vendor binary requiring cloud seat billing for core local terminal coding tasks.

---

## Primary Sources

* [github/copilot-cli GitHub Repository](https://github.com/github/copilot-cli)
* [GitHub Copilot CLI Configuration Docs](https://docs.github.com/en/copilot)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 4, 19)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [GitHub Agentic Workflows (`gh-aw`)](../gh-aw/README.md)
* [VS Code Copilot Agent Dossier](../vscode-copilot-agent/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
