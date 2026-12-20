# OpenAI Codex App

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenAI Codex App](https://openai.com/codex/)
* **Access & License:** Desktop app wrapper & hosted Codex Cloud **Proprietary** (tiered under ChatGPT Plus/Pro/Business/Enterprise); underlying CLI kernel **`openai/codex`** (`codex-rs`) **Apache-2.0**
* **Language / Stack:** Electron desktop shell (`pnpm` monorepo; macOS, Windows with PowerShell/WSL2, Linux preview `.deb`/`.rpm` x64/ARM64) wrapping the Rust `openai/codex` execution kernel (~95–96% Rust)
* **Sharbh Verdict:** **Supersede** *(clean-room replace the proprietary Electron desktop app; `openai/codex` CLI tracked separately in Section 4)*
* **Source Entry:** **OpenAI Codex App**

---

## Core Concepts & Technical Mechanisms

### Parallel Worktree Threads & Review Surface
* Hosts multiple concurrent long-running coding agent threads, each isolated in a linked Git worktree so diffs, test logs, and branch outputs never clobber one another.
* Centralizes review around structured diffs, test outputs, and PR handoffs rather than line-by-line manual editing.

### Split Electron UI / Rust Execution Kernel + Cloud Escape Hatch
* Delegates filesystem operations, shell execution, Git tracking, MCP connections, computer-use hooks, and OS sandbox/policy enforcement to the Apache-2.0 Rust `openai/codex` (`codex-rs`) kernel.
* Offers a "Codex Cloud" handoff to offload background runs when a laptop sleeps or loses connectivity.

---

## Architectural Trade-offs & Limitations

* **Proprietary desktop shell & subscription lock-in:** The Electron GUI, cloud handoff, and orchestration surface are closed source and bound to OpenAI subscriptions and rate limits.
* **Electron footprint & parallel resource spikes:** Chromium + Node desktop overhead compounds local CPU/RAM bursts when multiple worktree indexers and builds run simultaneously.
* **Uneven cross-platform sandbox maturity:** OS sandboxing relies on host primitives with reported Windows edge cases; Linux packaging remains preview-tier relative to macOS.
* **Diff-only ergonomics & laptop-uptime constraint:** Optimized for supervising bulk agent diffs rather than full sub-16 ms manual editing; local threads stall whenever the host sleeps unless pushed to OpenAI's proprietary cloud.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean split between a parallel worktree thread UI and a fast native Rust execution kernel (`codex-rs`) handling local tools, MCP, and OS sandbox policies.
* Diff/test-log/PR-first supervision layout plus optional background cloud offloading for long-running tasks.

### How Sharbh Outperforms or Uses It
* **Pure-Rust UI + kernel replacing Electron:** Clean-room implements parallel worktree threads, centralized diff/test review, and PR workflows natively inside `srx-ui` (in-process `ropey` + Tree-sitter editor with sub-16 ms typing alongside agent panes) and `srxd` (`<50 MB` idle RSS) — zero Chromium/Electron wrapper and zero vendor subscription lock-in.
* **Provider-neutral local + remote execution:** Runs local models (`srx-llm`) or any BYOK/remote API behind `srx-sandbox` egress proxies; replaces proprietary Codex Cloud with pluggable open `srx-cluster` bursts (`kagent`/`Argo`/`Tekton` or optional `E2B`/SSH targets) while keeping solo local workflows `Local-Full` offline.
* **Resource Lease Broker & Refinery merge queue:** Coordinates parallel worktree builds, VRAM, and CPU priority (`Interactive > Foreground > Batch`) through the host-wide Resource Lease Broker, enforces single-lease claiming in `srx-kernel` Task DAG IR, and integrates parallel branches sequentially via **Refinery** + `srx-oracle` blind holdouts.
* **Optional BYO-subscription interop:** Users with existing OpenAI subscriptions can still attach `codex` CLI (`codex-acp`) as an external `Interop` ACP worker without adopting the proprietary desktop shell.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source Electron shell tied to a single vendor's subscriptions, rate limits, and proprietary cloud offload.
* Heavy desktop RAM footprint competing with concurrent local compilers, LSP servers, and LLM inference.
* Asymmetric OS sandboxing without explicit `srx doctor` capability badging or fail-closed `Cedar` policy enforcement.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 4, 18.1, 19)
* [Codex CLI Dossier](../codex-cli/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
