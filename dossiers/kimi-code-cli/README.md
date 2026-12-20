# Kimi Code CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [MoonshotAI/kimi-cli](https://github.com/MoonshotAI/kimi-cli) (archived `2026-09-22`; successor: `MoonshotAI/kimi-code`, `@moonshot-ai/kimi-code`)
* **Access & License:** Open-source, **Apache-2.0** (archived `MoonshotAI/kimi-cli` snapshot verified via GitHub SPDX API)
* **Language / Stack:** Legacy `kimi-cli` built in **Python** (`uv tool`, archived); active successor `kimi-code` rebuilt with standalone compiled binaries and Node.js/TypeScript packaging
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kimi Code CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `MoonshotAI/kimi-cli` | SPDX `Apache-2.0` | release `1.52.0` | stars `11,373` | pushed `2026-09-22` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kimi Code CLI connects terminal coding workflows, `ACP` editor attachment, and `MCP` tool servers around Kimi long-context models. The original Python `MoonshotAI/kimi-cli` (`1.52.0`) was archived on `2026-09-22` and superseded by `MoonshotAI/kimi-code`.

* **Archived Python predecessor (`kimi-cli`):** Distributed via `uv tool install kimi-cli`; now read-only and deprecated in favor of `kimi-code` (`@moonshot-ai/kimi-code`).
* **Migration command (`kimi migrate`):** Scans legacy `~/.kimi/` settings to carry over saved `MCP` server definitions and config files while requiring fresh `/login` re-authentication.
* **Native `ACP` server mode (`kimi acp`):** Runs as a stdio background agent server for compatible editors and ADEs (including Zed and JetBrains clients).
* **`MCP` tool hosting:** Attaches external `MCP` servers for repository actions, APIs, and custom tooling.
* **Scoped subagents:** Splits exploration and execution across subagent turns inside long-context (`1M+` token) model workflows.
* **Multi-provider successor (`kimi-code`):** Expanded beyond Kimi-only endpoints to support OpenAI, Anthropic, and Gemini API routing with faster startup.
* **Multi-surface ecosystem:** Spans CLI, TUI, Desktop App, Web interface, and IDE integrations (`VS Code` and `ACP`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Legacy Python `kimi-cli` (archived) replaced by `kimi-code` (`npm install -g @moonshot-ai/kimi-code` or standalone installer). |
| TUI | Full | Interactive terminal session UI with streaming tool calls and slash commands (`/login`). |
| Desktop GUI | Partial | Companion desktop wrapper offered around Kimi Code workflows. |
| IDE | Full | Native `kimi acp` server integrates with Zed, JetBrains, and VS Code extensions. |
| Web | Partial | Companion web session interface outside core CLI runtime. |
| Mobile | None | No official mobile coding IDE. |
| Tablet | None | No official tablet coding IDE. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **ACP mode command:** `kimi acp` launches the stdio Agent Client Protocol endpoint for IDE/ADE attachment.
* **Legacy config migration:** `kimi migrate` imports saved `MCP` configs from `~/.kimi/` when upgrading off archived `kimi-cli`.
* **Auth reset note:** Migration intentionally skips stored login tokens, requiring explicit `/login` re-authorization in `kimi-code`.
* **Deprecated install path:** `uv tool uninstall kimi-cli` removes the archived Python package before installing `@moonshot-ai/kimi-code`.

---

## Architecture

```mermaid
flowchart LR
  User["BYO-Subscription User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> ACP["stdio ACP Escape Hatch (kimi acp)"]
  ACP --> CLI["External kimi-code (or Archived kimi-cli)"]
  CLI --> Proxy["Host Egress Proxy (egress_tier Control)"]
  Alt["Native Sharbh srx-agent + srx-llm"] --> Direct["Compatible Kimi / Local Open-Weight API"]
```

* Treating `kimi-code` purely as an optional `ACP` escape hatch keeps Python/Node.js runtimes outside `srxd` while native `srx-agent` handles Kimi endpoints directly.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `11,373` GitHub stars, release `1.52.0`, pushed `2026-09-22`, status `ARCHIVED`, SPDX license `Apache-2.0` (`MoonshotAI/kimi-cli`).
* **Context target:** Designed around `1M+` token context workflows for repository-wide exploration.
* **Benchmark note:** Sharbh contains no measured startup or token-cost comparison between archived Python `kimi-cli`, successor `kimi-code`, and native pure-Rust `srx-agent`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived upstream repo:** `MoonshotAI/kimi-cli` is read-only since `2026-09-22` — referencing or pinning it without noting `kimi-code` causes stale installs and missing fixes.
* **External runtime weight:** Legacy Python/`uv` and successor Node.js/standalone distributions cannot link inside Sharbh's pure-Rust Cargo graph.
* **Missing native kernel sandbox:** Relies on external wrappers for `Landlock`, `seccomp`, or microVM isolation rather than built-in ADE confinement.
* **Long-context cost burn:** Feeding `1M+` raw tokens without `CAS` slicing, `FTS5` retrieval, or KV-cache prefix pinning inflates latency and API bills.
* **No Task DAG or blind oracle:** Lacks Sharbh's CoW worktree DAG, Refinery merge queue, and `srx-oracle` holdout verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `Apache-2.0` CLI lineage implementing open **`ACP`** (`kimi acp`), **`MCP`**, and scoped subagent primitives cleanly.
* Smooth `kimi migrate` path transitioning archived Python `kimi-cli` users to faster `kimi-code`.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop`:** Attaches user-installed `kimi-code` out-of-process over `stdio` `ACP` behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy.
* **Pure-Rust primary runtime:** Calls Kimi-compatible APIs or local open-weight models directly from `srx-agent` and `srx-llm` with `Cedar` policies, CoW worktrees, and `srx-oracle` verification.
* **Token discipline:** Replaces brute-force `1M+` context dumps with `srx-index` `FTS5`/`BM25` slicing, lossless `CAS`, and KV-cache prefix pinning.

### Structural Weaknesses Sharbh Refuses to Inherit
* No archived Python (`kimi-cli`) or Node.js (`kimi-code`) vendor CLI embedded inside Sharbh's `MIT` core.
* No unbounded CLI tool execution lacking kernel-level `Landlock`/`seccomp`/microVM confinement.
* No brute-force `1M+` context consumption replacing indexed retrieval and lossless `CAS`.

---

## Primary Sources

* [MoonshotAI/kimi-cli archived GitHub repository](https://github.com/MoonshotAI/kimi-cli)
* [Kimi Code CLI documentation](https://code.kimi.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
