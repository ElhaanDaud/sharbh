# VS Code Copilot Agent Mode

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [microsoft/vscode-copilot-chat](https://github.com/microsoft/vscode-copilot-chat)
* **Access & License:** Extension **MIT** (`microsoft/vscode-copilot-chat`); official VS Code binary, Copilot cloud inference, and marketplace **Proprietary**
* **Language / Stack:** TypeScript/Electron (VS Code host) + `MIT` client extension + MCP `stdio`/HTTP servers (including MIT local GitHub MCP server)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VS Code Copilot Agent Mode** (`microsoft/vscode-copilot-chat`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/vscode-copilot-chat` | SPDX `MIT` | release `v0.43.0` | stars `9,930` | pushed `2026-05-20` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Separate terminal product (`github/copilot-cli`); this extension ran inside VS Code only. |
| **TUI** | None | No standalone terminal UI inside `microsoft/vscode-copilot-chat`. |
| **Desktop GUI** | Indirect | Rendered inside the Electron VS Code desktop workbench. |
| **IDE** | Full | Primary VS Code extension delivering Ask, Edit, and Agent modes. |
| **Web** | Indirect | Compatible with VS Code Web hosts where supported. |
| **Mobile** | None | No native mobile app inside this repository. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No TV display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Workspace MCP discovery:** Reads `.vscode/mcp.json` using `"servers"` or `"mcpServers"` keys alongside user-level MCP registries.
* **Agent mode toggles:** Controlled in `settings.json` via `github.copilot.chat.agent.enabled` and `github.copilot.chat.experimental.codeAgents`.
* **MIT open client split:** Separated orchestration, prompt layout, and MCP plumbing (`MIT`) from proprietary VS Code builds and Copilot cloud inference.

---

## Core Concepts and Technical Mechanisms

Microsoft open-sourced the client extension (`microsoft/vscode-copilot-chat`) under `MIT`, separating agent orchestration logic from the proprietary VS Code distribution and Copilot cloud inference service.

* **Unified Ask / Edit / Agent loop:** All three modes share one tool-calling state machine with codebase search, file patching, terminal execution, and lint/compiler self-correction loops.
* **Native MCP discovery:** Connects to local `stdio` and remote HTTP MCP servers (including the local `MIT` GitHub MCP server) inside workspace config.
* **Open prompt and retry reference:** Because the client extension is `MIT`, teams can audit its prompt layout, retry transitions, and MCP client plumbing under permissive terms.

```mermaid
flowchart LR
    Ide["VS Code Host (Electron / TS)"] --> Loop["Ask / Edit / Agent State Machine"]
    Loop --> Patch["File Patcher + Terminal Tool"]
    Patch --> Diag["Lint / Compiler Diagnostics Loop"]
    Loop --> Mcp["MCP Servers (.vscode/mcp.json)"]
    Loop --> Cloud["Copilot Cloud Inference (Proprietary)"]
```

---

## Release Notes and Feature Evolution

* **`v0.43.0` (`pushed 2026-05-20`, `9,930` stars, `ARCHIVED`):** Final standalone release before Microsoft archived `microsoft/vscode-copilot-chat` and folded core agent code directly into VS Code.
* **MCP and Agent Mode consolidation:** Unified Ask, Edit, and Agent execution around shared workspace MCP discovery and automatic diagnostic retry loops.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Agent mode enable** | `settings.json` `github.copilot.chat.agent.enabled` | Boolean enabling multi-step Agent Mode | `srx-agent` execution mode toggle |
| **Experimental code agents** | `settings.json` `github.copilot.chat.experimental.codeAgents` | Opt-in flag for newer code-agent features | Feature-gated `srx` profiles |
| **Workspace MCP config** | `.vscode/mcp.json` (`"servers"` / `"mcpServers"`) | Registers local `stdio` and remote HTTP MCP servers | `srx-mcp` lazy server registry |
| **Tool confirmation** | VS Code UI auto-approve dialogs | Extension-level prompt before tool calls | `Cedar` `AgentPolicyGate` + OS sandbox |

---

## Developer Workflow Analysis

1. **Workspace setup:** Developer opens a repository in VS Code and adds `stdio` or HTTP tool servers inside `.vscode/mcp.json`.
2. **Mode selection:** Developer switches between Ask (read-only questions), Edit (scoped changes), and Agent (autonomous multi-file loop).
3. **Multi-file execution:** Agent searches code, applies patches, and executes terminal commands through VS Code's extension host.
4. **Self-correction cycle:** Diagnostics from compilers and linters feed back into the state machine automatically until errors clear.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `9,930` GitHub stars (`microsoft/vscode-copilot-chat`, `v0.43.0`, archived `2026-05-20`).
* **Runtime footprint:** Electron plus VS Code extension host idle RSS remains `Unmeasured` inside Sharbh's CI harness relative to `srxd` (`<50 MB`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on extension-level confirmation dialogs inside the unsandboxed VS Code extension host; lacks OS-level `Landlock`/`Seatbelt`/microVM confinement around child terminals.
* **CVEs and advisories:** No standalone repository-wide CVE list curated here as of `2026-12-20`; archived status stops independent maintenance on this repo.
* **Proprietary backend coupling (pain point):** Core inference, billing, and telemetry stay bound to GitHub Copilot cloud endpoints.

---

## Architectural Trade-offs and Limitations

* **Proprietary host and inference boundary:** Full functionality depends on Microsoft's official VS Code build, proprietary Copilot cloud endpoints, telemetry, and seat billing.
* **Electron / TypeScript runtime weight:** Executes inside VS Code's Chromium/Node.js extension host rather than a single native Rust binary.
* **No host-level egress or policy kernel:** Lacks `Cedar` deny-wins policy checks, OS-level `Landlock`/microVM sandboxing across child terminals, or blind holdout verification (`srx-oracle`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Sharing one tool-calling state machine across Ask, Edit, and Agent modes avoids duplicating context loaders and patch logic.
* Tight lint/build self-correction loops reduce manual fix-up turns after edits.
* Permissive `MIT` licensing of `vscode-copilot-chat` makes its client-side loop design transparent and verifiable.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust Ask/Edit/Agent engine:** Sharbh implements a unified tool loop inside `srx-agent` directly tied to `srx-index` LSP diagnostics, `MIT` `ast-grep-core` structural checks, and Tier 0 (`<200 ms`) verification gates — with zero Electron or VS Code extension host overhead.
* **Local-first and multi-provider inference:** Routes through `srx-llm` (`mistral.rs`, Candle, `mlx-lm`, Ollama, `llama-server`, or BYOK remote endpoints) with deterministic prompt-cache prefix ordering, removing any mandatory Copilot cloud subscription.
* **Single-hop `AgentPolicyGate` + OS sandbox:** Every MCP call (`rmcp` + `agentgateway`) and terminal invocation runs inside `srx-sandbox` under Z3-checked `Cedar` policies and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling client agent loops to proprietary VS Code builds, cloud inference billing, or telemetry services.
* Electron/Node.js memory footprints duplicated per workspace window.
* Relying on extension-level confirmation dialogs instead of OS confinement and non-rewindable audit ledgers.

---

## Primary Sources

* [microsoft/vscode-copilot-chat GitHub Repository](https://github.com/microsoft/vscode-copilot-chat)
* [VS Code Copilot Agent Mode Docs](https://code.visualstudio.com/docs/copilot/chat/chat-agent-mode)
* [VS Code MCP Server Configuration](https://code.visualstudio.com/docs/copilot/chat/mcp-servers)

---

## Cross-References

* [GitHub Copilot CLI Dossier](../github-copilot-cli/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
