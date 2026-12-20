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

## Core Concepts & Technical Mechanisms

Microsoft open-sourced the client extension (`microsoft/vscode-copilot-chat`) under `MIT`, separating agent orchestration logic from the proprietary VS Code distribution and Copilot cloud inference service.

* **Unified Ask / Edit / Agent Loop:** All three interaction modes share one tool-calling state machine with codebase search, file patching, terminal execution, and automatic lint/compiler diagnostic self-correction loops.
* **Native MCP Discovery:** Discovers and invokes local `stdio` and remote HTTP MCP servers (such as the local GitHub MCP server) directly inside the workspace configuration.
* **Open Prompt/Loop Reference:** Because the client extension is `MIT`, its prompt layout, retry/error-correction state machine, and MCP client plumbing can be inspected under permissive terms.

---

## Architectural Trade-offs & Limitations

* **Proprietary host and inference boundary:** Full functionality depends on Microsoft's official VS Code build, proprietary GitHub Copilot cloud endpoints, telemetry, and seat billing.
* **Electron / TypeScript runtime weight:** Executes inside VS Code's Chromium/Node.js extension host rather than a single native Rust binary.
* **No host-level egress/policy kernel:** Lacks `Cedar` deny-wins policy checks, OS-level `Landlock`/microVM sandboxing across child terminals, or blind holdout verification (`srx-oracle`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Sharing one tool-calling state machine across Ask, Edit, and Agent modes avoids duplicating context loaders and patch logic.
* Tight lint/build self-correction loops reduce manual fix-up turns after edits.
* Permissive `MIT` licensing of `vscode-copilot-chat` makes its client-side loop design transparent and verifiable.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust Ask/Edit/Agent engine:** Sharbh implements a unified tool loop inside `srx-agent` directly tied to `srx-index` LSP diagnostics, `MIT` `ast-grep-core` structural checks, and Tier 0 (`<200 ms`) verification gates—with zero Electron or VS Code extension host overhead.
* **Local-first & multi-provider inference:** Routes through `srx-llm` (`mistral.rs`, Candle, `mlx-lm`, Ollama, `llama-server`, or BYOK remote endpoints) with deterministic prompt-cache prefix ordering, removing any mandatory Copilot cloud subscription.
* **Single-hop `AgentPolicyGate` + OS sandbox:** Every MCP call (`rmcp` + `agentgateway`) and terminal invocation runs inside `srx-sandbox` under Z3-checked `Cedar` policies and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling client agent loops to proprietary VS Code builds, cloud inference billing, or telemetry services.
* Electron/Node.js memory footprints duplicated per workspace window.
* Relying on extension-level confirmation dialogs instead of OS confinement and non-rewindable audit ledgers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
