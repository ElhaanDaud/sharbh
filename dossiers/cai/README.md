# CAI (Cybersecurity AI)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aliasrobotics/cai](https://github.com/aliasrobotics/cai)
* **Access & License:** **Split / tiered license (non-permissive)** — GitHub SPDX `NOASSERTION`; legacy `CAI FREE` (~`v0.5.10`) framed for research use; `CAI PRO` (`v1.1.5+`) **Proprietary commercial**; repo archived
* **Language / Stack:** **Python** CLI/TUI over LiteLLM multi-provider routing
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CAI** (`aliasrobotics/cai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aliasrobotics/cai` | SPDX `NOASSERTION` | stars `9,902` | pushed `2026-08-22` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

CAI (Cybersecurity AI) provided an offensive and defensive security agent harness in Python before Alias Robotics archived the repository in August 2026 and shifted development to **CSI (Cybersecurity Superintelligence)**.

* **Multi-provider LiteLLM backend:** Routes security agent loops across 300+ remote and local LLMs, including OpenAI, Anthropic, Ollama, and Alias Robotics' proprietary `alias1`–`alias3` models.
* **Red-team and blue-team agent roles:** Ships preconfigured agent profiles for reconnaissance, exploitation, forensics, and defensive triage.
* **Session audit trails:** Records agent prompts, shell tool executions, and evidence artifacts inside a workspace directory for post-run inspection.
* **Commercial tier gating:** `CAI PRO` unlocked Alias Robotics' fine-tuned cybersecurity models and commercial license rights via `ALIAS_API_KEY`.
* **Air-gapped bypass mode:** Legacy community builds supported local or BYO-key execution without a commercial key by setting `CAI_LICENSE_OFF=1`.
* **Iterative streaming TUI:** Streams model reasoning and command output directly into terminal panes controlled by `CAI_STREAM`.
* **Shell tool execution loop:** Executes offensive and diagnostic CLI tools directly from agent tool calls inside the operator environment.
* **Workspace scoping:** Centralizes logs, captures, and generated reports under the path defined by `CAI_WORKSPACE`.
* **Archival successor migration:** Consolidated CAI into CSI, a multi-scaffold combiner that mixes CAI, Claude Code, and external harnesses via `CSI_BACKEND`.
* **Research-artifact freeze:** Archived `aliasrobotics/cai` (`v1.1.5` final snapshot) as read-only with no active issue triage or security patches.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (archived) | Python CLI (`cai`) driving LiteLLM-backed security agents. |
| TUI | Supported (archived) | Streaming terminal output inside interactive sessions. |
| Desktop GUI | Not shipped | No native desktop application. |
| IDE | Not shipped | No editor extension or LSP integration. |
| Web | Not shipped | No native hosted IDE or web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment variables:** `ALIAS_API_KEY` (PRO model auth), `CAI_LICENSE_OFF=1` (bypass startup license check in legacy OSS mode), `CAI_MODEL` (LiteLLM identifier such as `alias/alias1`, `openai/gpt-4o`, or `anthropic/claude-3-5-sonnet`), `CAI_STREAM`, and `CAI_WORKSPACE`.
* **Provider keys:** Reads standard LiteLLM keys (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `OLLAMA_API_BASE`) from `.env` files or shell exports.
* **Successor variable:** Migrated deployments in CSI replace standalone CAI configuration with `CSI_BACKEND`.

---

## Architecture

```mermaid
flowchart LR
    Operator["Security Operator"] --> CLI["CAI Python CLI / TUI"]
    CLI --> Gate["License Gate (ALIAS_API_KEY / CAI_LICENSE_OFF)"]
    CLI --> Router["LiteLLM Router (300+ models)"]
    Router --> Models["Alias Models / External APIs / Ollama"]
    CLI --> Tools["Shell & Security Tools"]
    CLI --> Store["CAI_WORKSPACE Evidence Logs"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no reproducible memory, cold-start latency, or container-isolation benchmarks (`unmeasured` runtime overhead).
* **Repository baseline:** Reached `9,902` GitHub stars before archiving in August 2026 (final public push `2026-08-22`, snapshot `v1.1.5`).
* **Model routing breadth:** Claims support for `300+` LLM endpoints through LiteLLM abstraction overhead.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived and unpatched codebase:** Read-only archive status leaves Python dependencies, LiteLLM adapters, and shell execution loops without security fixes.
* **Ambiguous split licensing:** `NOASSERTION` SPDX metadata, research-only framing on `CAI FREE`, and proprietary `CAI PRO` terms fail Sharbh's `MIT` compliance allowlist.
* **Python + LiteLLM blast radius:** Inherits dynamic Python runtime overhead and LiteLLM supply-chain risk for sensitive security operations.
* **Offensive workflow scope mismatch:** Targets penetration testing and bug bounties rather than defensive ADE code review, AST policy checks, or verified worktree edits.
* **Unsandboxed shell execution risk:** Running LLM-generated offensive commands without kernel-level microVM or Landlock isolation risks accidental damage to operator hosts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrated compact multi-provider CLI ergonomics and structured workspace audit logging for security operators.
* Popularized air-gapped local model routing for repeatable security triage loops.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `aliasrobotics/cai` from its `MIT` core, Cargo dependency graph, and default interop integrations.
* **Native defensive security in Rust:** Sharbh implements AST policy gates, secret scanning, and tamper-evident SQLite audit logs (`srx-audit.db`) in pure Rust with permissive licensing.
* **Fail-closed sandboxing:** Every agent tool invocation runs inside OS-native sandboxes (`landlock`, `seccompiler`, or microVMs) instead of unrestricted Python shells.

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on archived repositories whose active development moved behind proprietary commercial tiers.
* Embedding `NOASSERTION` or research-restricted prompt packs inside a permissive developer tool.
* Running offensive command-execution loops without default-deny isolation boundaries.

---

## Primary Sources

* [aliasrobotics/cai GitHub repository (archived)](https://github.com/aliasrobotics/cai)
* [Alias Robotics CAI documentation](https://aliasrobotics.github.io/cai/)
* [Alias Robotics official website](https://aliasrobotics.com)
* [Athena OS CAI integration documentation](https://athenaos.org)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Artiphishell Dossier](../artiphishell/README.md)
* [Design Directory Index](../README.md)
