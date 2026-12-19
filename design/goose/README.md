# Goose (`block/goose` / `aaif-goose/goose`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** *(originally created by Block; governed under the Linux Foundation's Agentic AI Foundation — AAIF)*
* **Language / Stack:** **Rust** (core runtime framework **`oi-kit`** / Open Intelligence Kit), supporting 85+ LLM providers plus in-process local model loading
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Goose** (`block/goose` / `aaif-goose/goose`)

---

## Core Concepts & Technical Mechanisms

### Vendor-Neutral Rust Agent Runtime (`oi-kit`)
* Provides an Apache-2.0 pure-Rust agent execution loop governed under AAIF, decoupled from any single model vendor and wired to 85+ remote LLM providers plus local inference backends.
* Implements native **MCP** client/extension hosting and native **ACP** server/client roles (driving editors such as Zed, JetBrains, and VS Code or delegating out to external ACP agents).

### Subagents, Recipes & Template Compaction
* Runs orchestrator-worker **subagents** with isolated context windows, instantiated either from ad-hoc prompts or reusable declarative recipes.
* Manages long-horizon context thresholds using built-in **compaction** driven by `compaction.md` templates that retain diffs, modified file states, and handoff summaries.

### Surfaces and Unofficial / Power-User Variations
* **Goose Desktop (`ui/desktop/`):** Provides an Electron and React GUI. It renders interactive widgets through `MCP-UI` and `MCP Apps` (`io.modelcontextprotocol/ui`). It also includes visual recipes and a task scheduler.
* **`goosed` server and `goose` CLI:** Exposes HTTP, SSE, and ACP endpoints from `goosed` beside the `goose` CLI.
* **Experimental environment variables:** `GOOSE_LEAD_MODEL` enables dual-model lead and worker routes. `GOOSE_RECIPE_PATH` sets custom directories for reusable recipe files.

---

## Architectural Trade-offs & Limitations

* **Broad general-purpose scope:** Targets general developer and non-coding automation beyond pure code editing, pulling extra dependencies unless feature-gated or stripped inside a cargo workspace.
* **Unverified OS kernel sandboxing depth:** Public documentation does not verify kernel-level confinement (`Landlock`/`seccomp`/Seatbelt/`bwrap`) comparable to `codex-rs`, so untrusted tool execution cannot rely on Goose alone.
* **Single HTTP/prompt stack selection:** Linking Goose alongside other LLM client crates (`genai`, `opencode-ai`) would duplicate HTTP clients, retry policies, and prompt abstractions if not consolidated via an ADR.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0, AAIF-governed Rust runtime (`oi-kit`) natively speaking both **MCP** and **ACP** across 85+ providers plus local models.
* Reusable subagent recipes and template-driven context compaction preserving diffs and handoff state.

### How Sharbh Outperforms or Uses It
* **ADR-gated `Foundation` candidate for `AgentRuntime`:** Sharbh evaluates `oi-kit` against `genai` + `opencode-ai` via ADR so **`srx-agent`** ships exactly one HTTP, streaming, and prompt-serialization stack — isolating upstream API churn behind Sharbh's internal `AgentRuntime` trait so `srxd` (`<50 MB` idle RSS) never carries LLM client dependencies.
* **Hardened sandbox & policy wrapper:** Wraps every Goose tool invocation and subagent turn behind Sharbh's single **`AgentPolicyGate`** hop (`cedar-policy` monotonic deny-wins), `srx-sandbox` (`Landlock` + `seccompiler` / Seatbelt / microVM), and host credential-injecting egress proxy.
* **Upgraded coding primitives:** Pairs Goose's loop with Sharbh's Task DAG IR, single-lease claiming, **hash-anchored edits**, LSP/DAP tool bindings, **PTC** (`psychoscript` / `WASI 0.3`), and `srx-oracle` blind holdout verification.
* **Cache-safe compaction & provenance:** Adds `cacheRetention: "none"` transient compaction discipline, `TrustRank × ActionRisk` memory non-amplification, and `ChangeId`-keyed edit provenance.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unsandboxed tool execution without verified OS kernel confinement (`Landlock`/`seccomp`/microVM).
* Feature creep from general-purpose automation dependencies inflating binary size or idle RSS.
* Duplicating multiple competing HTTP/provider stacks inside the same ADE workspace.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 17.1, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
