# Google Antigravity

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** Google product (closed-source `Code - OSS`/Electron desktop fork, IDE extensions, `agy` CLI, Python SDK)
* **Language / Stack:** TypeScript/Electron desktop fork + proprietary Shared Agent Harness, cloud sync, Gemini-tuned runtime *(internal harness implementation unverified)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Google Antigravity**

---

## Core Concepts & Technical Mechanisms

Google Antigravity inverts the traditional IDE layout by promoting an asynchronous **Agent Manager** alongside the synchronous code editor.

* **Dual Manager / Editor Surfaces:** Users dispatch and monitor multiple concurrent agent conversations in the Agent Manager while dropping into the synchronous Editor View for manual inspection or edits.
* **Parallel Dynamic Subagents:** Spawns specialized child agents inside a durable Plan-Execute-Verify loop.
* **Native Browser Actuation:** Launches dev servers, drives Chrome directly to exercise rendered flows, and captures console logs, screenshots, and video recordings as verification evidence.
* **Artifact-Driven Review:** Replaces raw scrolling chat logs with structured Markdown plans, diagrams, diffs, and walkthrough artifacts rendered for human sign-off.
* **Ecosystem Primitives (Antigravity 2.0):** Adds `AGENTS.md` instruction loading, modular skills, MCP tool support, and **Scheduled Tasks** (cron/interval/one-shot runs).

Internal implementation details of Google's closed-source Shared Agent Harness are not publicly documented and could not be verified as of December 2026.

---

## Architectural Trade-offs & Limitations

* **Proprietary Google/Gemini coupling:** Closed-source binary, cloud sync, and Gemini-tuned harness tie core functionality to Google infrastructure and Terms of Service.
* **Electron fork overhead:** Ships Chromium/Node.js alongside an actuated browser instance, amplifying memory footprint on 16 GB developer laptops.
* **Uncredited fork scrutiny:** Initial launch drew community scrutiny over `Code - OSS` attribution handling.
* **Opaque sandboxing and verification:** Does not expose auditable `Cedar` policy graphs, blind holdout isolation (`ade-oracle`), or open `MIT OR Apache-2.0` kernel internals.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Promoting an asynchronous Agent Manager next to the editor view matches multi-agent supervision workflows better than single-sidebar chat.
* Structured review artifacts (plans, diffs, diagrams, walkthroughs) reduce cognitive load compared to raw terminal transcripts.
* Closing the loop with live browser actuation (dev server + DOM/console/screenshot checks) and scheduled tasks catches UI regressions early.

### How Sharbh Outperforms or Uses It
* **Native progressive-disclosure surfaces (`ade-ui`):** Sharbh delivers three core views (*Code/Diff*, *Terminal/Agents*, *Review/Factory*) inside a single GPU-accelerated Rust client (`gpui`/`rune`/`iced`/`floem`) plus Ratatui TUI baseline, keeping `ade-daemon` `<50 MB` idle RSS and avoiding two stacked Chromium engines for routine editing.
* **Open browser QA via MCP + isolated `ade-oracle`:** Instead of proprietary browser actuation wired into a closed harness, Sharbh integrates Playwright/CDP/browse through standard `MCP` boundaries (`rmcp` + `agentgateway`), gated by `Cedar` policies and Resource Lease Broker caps, while isolating blind holdout tests inside `ade-oracle` with `VerificationEnvelope` summaries.
* **First-party DAG, `AGENTS.md`, `SKILL.md`, and scheduler:** `ade-kernel` manages parallel subagents as durable Task DAG IR waves in CoW worktrees with 5 SQLite circuit breakers, native `AGENTS.md` + CAS-pinned `SKILL.md` loading, and cron/event triggers—all offline-capable with zero cloud vendor lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary Google cloud/model lock-in or closed Shared Agent Harness binaries.
* Running duplicate Electron/Chromium shells for idle editing and chat management.
* Unisolated browser actuation capable of leaking credentials or violating `Airgap-Local` egress limits.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
