# Gemini CLI (`google-gemini/gemini-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** *(2026 access shift: free individual, Google AI Pro/Ultra, and individual GitHub-org access moved off Gemini CLI toward alternatives such as Antigravity CLI / `agy`; official Gemini CLI targets Gemini Code Assist Standard/Enterprise or paid Google Cloud/API billing)*
* **Language / Stack:** **TypeScript / Node.js** (Node 20+)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Gemini CLI**

---

## Core Concepts & Technical Mechanisms

* **Native ACP server (`gemini --acp`):** Speaks JSON-RPC 2.0 over stdio (`packages/cli/src/acp/`), formerly `--experimental-acp`, alongside a native **MCP** client (`.gemini/settings.json`, `/mcp list|reload`).
* **Execution sandboxing (`-s/--sandbox`, `GEMINI_SANDBOX`):** Supports macOS **Seatbelt** (`sandbox-exec`, e.g. `permissive-open`) and cross-platform **Docker/Podman** containers.
* **Subagents & compaction:** Supports modular Markdown/YAML-frontmatter subagents with isolated contexts, scoped tools, and inline MCP servers, plus `/compress` and `/compress-fast` compaction and GitHub Actions hooks.

### Surfaces and Unofficial / Power-User Variations
* **Gemini Code Assist IDE extensions:** Official plugins run inside VS Code and JetBrains IDEs.
* **Web and cloud interfaces:** Companion web and cloud surfaces manage sessions outside the terminal.
* **Google Antigravity (`agy`):** Provides the companion `agy` CLI and IDE for individual and developer workflows.

---

## Architectural Trade-offs & Limitations

* **Node.js 20+ runtime dependency:** Cannot be embedded inside a pure-Rust Cargo binary; adds JS runtime overhead per spawned session.
* **2026 paid/enterprise credential gating:** Free individual tiers shifted off Gemini CLI, reducing out-of-the-box utility for solo local-first developers.
* **Docker MCP plumbing friction:** Containerized sandboxes require explicit network and env-var forwarding to reach Docker-backed MCP servers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reference Apache-2.0 implementation of native `gemini --acp` stdio framing, Markdown/YAML subagents, and dual Seatbelt/Docker sandbox modes.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Attached out of process exclusively via `gemini --acp` behind `srx-sandbox` and `AgentPolicyGate` — zero Node.js inside Sharbh's core.
* **Pure-Rust primary loop:** `srx-agent` executes Gemini and non-Gemini APIs (plus local weights) natively without enterprise credential lock-in or Node.js runtime weight.

### Structural Weaknesses Sharbh Refuses to Inherit
* Node.js 20+ mandatory dependency inside the core agent path.
* Single-vendor enterprise credential gating restricting solo offline/BYOK workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
