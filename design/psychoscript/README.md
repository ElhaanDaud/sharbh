# `psychoscript`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anomalyco/psychoscript](https://github.com/anomalyco/psychoscript)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Confined, resumable bytecode JS virtual machine (Rust `rune-psychoscript` integration + JS host bindings)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`psychoscript`** (`anomalyco/psychoscript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/psychoscript` | SPDX `MIT` | release `v0.20.0` | stars `828` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`psychoscript` is a confined, resumable JavaScript bytecode VM built specifically to execute untrusted code—such as model-generated scripts in **Programmatic Tool Calling (PTC) / Code Mode**, user automations, and lightweight plugins—without granting ambient OS capabilities:

* **Zero ambient access:** Compiles plain JavaScript down to bytecode executing on a VM with **no built-in filesystem, network, process-spawn, or timer APIs**. Every external effect must be injected explicitly as a typed host function.
* **Resumable suspended execution:** Can pause mid-script while awaiting an asynchronous host call, human approval, or external event, serialize VM state to bytes (`toBytes`), persist it across process restarts, and resume cleanly later.
* **Schema-described tool surface:** Pairs cleanly with multi-tool PTC workflows where an LLM writes a single compact script looping, filtering, and composing tool calls rather than wasting 10–20 chat turns emitting one JSON tool call per step.

---

## Architectural Trade-offs & Limitations

* **Never a sole security boundary:** An in-process bytecode VM reduces accidental authority, but memory-safety bugs, parser DoS, or CPU/allocation exhaustion still require OS-level isolation (`srx-sandbox` / disposable worker process) and hard step/memory caps.
* **Subset JS semantics & ecosystem limits:** Does not support arbitrary npm packages, Node.js APIs, or native addons—complex compute tasks belong in `WASI 0.3` guests or isolated `srx-sandbox` containers.
* **Pre-1.0 churn:** Rapid evolution across `anomalyco/psychoscript` and `rune-psychoscript` requires wrapping behind a stable Sharbh trait and pinning exact revisions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves the latency and token waste of turn-by-turn JSON tool calling via lightweight, zero-build JS scripts that suspend and serialize across restarts.
* MIT license and zero ambient OS access align cleanly with Sharbh's least-privilege kernel design.

### How Sharbh Outperforms or Uses It
* **Candidate sandboxed PTC / Code Mode runtime inside `srx-agent` (`Foundation`), paired with `WASI 0.3` (`wasmtime 48.0.x` LTS):**
  * Runs strictly inside a disposable worker process with explicit **instruction-step budgets, heap caps, and wall-clock timeouts**—never as the sole defense-in-depth layer.
  * Every host function bound into the VM passes through Sharbh's single **`AgentPolicyGate`** (`Cedar` deny-wins + `TrustRank × ActionRisk` check) before touching files, VCS, or network proxies.
  * Uses `toBytes` checkpointing inside transactional `srx-kernel.db` step rows so paused PTC scripts survive `srxd` restarts and human approval gates (matching Sharbh's DBOS-inspired local durability).
  * Exposes `WASI 0.3` side-by-side for typed/compiled polyglot plugins (Rust, MoonBit, Blood, Fire) requiring stronger ABI isolation and Cranelift-verified sandboxing.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never treats an in-process JS VM as equivalent to a Tier 1 microVM or Tier 2 namespace+Landlock OS sandbox.
* Never exposes raw Node.js/npm execution, ambient env vars, or unfiltered filesystem handles to model-generated PTC scripts.
* Never runs unbounded scripts without deterministic gas/step limits and heap quotas.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 17.1, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
