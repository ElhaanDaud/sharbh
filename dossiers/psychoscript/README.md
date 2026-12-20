# `psychoscript`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anomalyco/psychoscript](https://github.com/anomalyco/psychoscript)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Confined, resumable JavaScript bytecode VM (`Runtime.make()`, `Host.fn`, `Host.namespace`, `toBytes` serialization; Rust `rune-psychoscript` integration + JS/Bun/Node host bindings)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`psychoscript`** (`anomalyco/psychoscript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/psychoscript` | SPDX `MIT` | release `v0.20.0` | stars `828` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`psychoscript` (`v0.20.0`) is a confined, resumable JavaScript bytecode VM built by `anomalyco` to run untrusted LLM-generated scripts safely for Programmatic Tool Calling (`PTC` / Code Mode) and lightweight automations.

* **Zero ambient OS access:** Compiles strict-mode JavaScript to custom bytecode executing with no built-in filesystem (`fs`), network (`fetch`), process-spawn, or timer (`setTimeout`/`setInterval`) globals.
* **Explicit host-capability injection:** Scripts reach external state exclusively through schema-described host functions registered via `Runtime.make()`, `Host.fn`, and `Host.namespace`.
* **Stack-as-data serialization:** Represents execution frames and runtime scopes as serializable structures so suspended VM state dumps to compact bytes (`toBytes`) or JSON snapshots.
* **Cross-restart resumability:** Suspends mid-script while awaiting async tool calls or human approval gates and resumes identically in the same or a fresh process after daemon restarts.
* **Modern JS ergonomics:** Supports `async/await`, promises, classes, and generators without pulling a full Node.js or V8 runtime.
* **In-flight call safety:** Categorizes suspended host calls as plain, idempotent, or durable to prevent unsafe double execution across crash recovery.
* **Bounded execution limits:** Enforces explicit timeouts (`timeoutMs`) and output volume limits (`maxOutputBytes`) to stop rogue LLM loops or memory exhaustion.
* **Single-script `PTC` efficiency:** Lets coding agents batch loops, filters, and multi-tool compositions into one compact script instead of spending 10–20 chat turns emitting individual JSON tool calls.
* **Structured cloning boundary:** Serializes values passed across the host/VM interface cleanly, preventing direct object-reference escapes.
* **Ecosystem adoption:** Built inside `anomalyco`'s agent ecosystem (including `OpenCode` and `Baku`) and integrable from Rust via `rune-psychoscript`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Embedded VM library invoked by host CLIs/agents (`OpenCode`, `Baku`, Sharbh). |
| TUI | None | Library runtime with no standalone TUI. |
| Desktop GUI | None | No standalone GUI. |
| IDE | Partial | Powers agent "Code Mode" scripting inside compatible ADEs/IDEs. |
| Web | Partial | Embeddable in JS/Node/Bun runtimes; no hosted web service. |
| Mobile | None | No dedicated mobile runtime app. |
| Tablet | None | No tablet surface. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Resource limit options:** Host embedders configure `timeoutMs`, `maxOutputBytes`, and explicit step/heap quotas when instantiating `Runtime.make()`.
* **Snapshot durability:** Serialized `toBytes` checkpoints pair cleanly with transactional SQLite step rows for DBOS-style crash-recoverable workflows.
* **Version pinning:** Pre-1.0 `v0.20.0` cadence moves quickly across `anomalyco/psychoscript` and `rune-psychoscript`; wrap behind a first-party trait and pin exact revisions.
* **Complementary `WASI 0.3` path:** Heavy polyglot or compiled plugins run inside `wasmtime` `WASI 0.3` sandboxes rather than inside the JS subset VM.

---

## Architecture

```mermaid
flowchart LR
  LLM["LLM Agent (Code Mode / PTC Script)"] --> Parse["Bytecode Compiler (Zero Ambient Globals)"]
  Parse --> VM["psychoscript VM (timeoutMs + maxOutputBytes)"]
  VM --> Gate["AgentPolicyGate (Cedar + TrustRank)"]
  Gate --> Tools["Explicit Host.fn / Host.namespace Tools"]
  VM --> Snap["toBytes Checkpoint (srx-kernel.db)"]
  Snap --> Resume["Resume After Approval or Restart"]
  Resume --> VM
```

* Treating the execution stack as serializable data lets multi-step agent scripts survive human approval pauses and daemon restarts without losing local variables.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `828` GitHub stars, release `v0.20.0`, pushed `2026-12-20`, license `MIT`.
* **Turn-reduction benefit:** Combining multi-step tool orchestration into one `PTC` script eliminates repeated LLM round trips; exact token savings depend on task branching depth.
* **Benchmark note:** Sharbh contains no internal RSS or latency benchmark comparing `psychoscript` against `wasmtime` `WASI 0.3` cold starts.

---

## Architectural Trade-offs, Security & User Pain Points

* **Not a standalone security boundary:** Parser bugs, VM DoS, or memory exhaustion still require outer OS isolation (`srx-sandbox` disposable worker process) plus strict gas/heap caps.
* **Subset JS limits:** Cannot run arbitrary npm packages, Node.js core APIs, or native C++ addons.
* **Pre-1.0 API churn:** Active `v0.20.x` evolution demands pinning exact revisions and isolating bindings behind an internal Sharbh trait.
* **Idempotency burden on host tools:** Resuming suspended scripts safely across crashes requires hosts to classify side-effecting tool calls accurately (plain vs idempotent vs durable).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates multi-turn JSON tool-calling overhead via compact, confined JavaScript scripts.
* Supports pause/serialize/resume cleanly across approvals and process restarts.
* Permissive `MIT` license and zero ambient OS globals align with least-privilege execution.

### How Sharbh Outperforms or Uses It
* **Candidate `PTC` runtime inside `srx-agent` (`Foundation`):** Runs inside a disposable worker process with explicit instruction-step budgets, heap quotas, and wall-clock timeouts—never as the sole defense-in-depth boundary.
* **Single `AgentPolicyGate` mediation:** Routes every bound `Host.fn` call through `Cedar` deny-wins policies and `TrustRank` taint checks before touching files, VCS, or egress proxies.
* **Durable SQLite checkpoints:** Stores `toBytes` VM snapshots inside transactional `srx-kernel.db` step rows so paused scripts survive `srxd` restarts and human approvals.
* **Paired with `WASI 0.3` (`wasmtime`):** Reserves `WASI 0.3` for typed, compiled polyglot plugins requiring Cranelift-verified isolation.

### Structural Weaknesses Sharbh Refuses to Inherit
* No treating an in-process JS VM as equivalent to a Tier 1 microVM or Tier 2 Landlock/namespace sandbox.
* No ambient Node.js/npm access, env vars, or unfiltered filesystem handles inside `PTC` scripts.
* No unbounded script execution lacking gas/step limits and heap caps.

---

## Primary Sources

* [anomalyco/psychoscript GitHub repository](https://github.com/anomalyco/psychoscript)
* [Psychoscript official site](https://psychoscript.com/)
* [anomalyco/psychoscript releases (v0.20.0)](https://github.com/anomalyco/psychoscript/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
