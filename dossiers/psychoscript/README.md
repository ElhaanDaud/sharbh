# `psychoscript`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anomalyco/psychoscript](https://github.com/anomalyco/psychoscript)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Confined, resumable JavaScript bytecode VM (`Runtime.make()`, `Host.fn`, `Host.namespace`, `toBytes` serialization; Rust `rune-psychoscript` integration + JS/Bun/Node host bindings)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`psychoscript`** (`anomalyco/psychoscript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/psychoscript` | SPDX `MIT` | release `v0.20.0` | stars `837` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.20.0` (verified `2026-12-20`, `828` stars):** Advances `anomalyco/psychoscript` (`MIT`) as a confined, resumable JS bytecode VM for agent `PTC` / Code Mode.
* **Zero ambient OS globals:** Executes strict-mode JS with no built-in `fs`, `fetch`, process-spawn, or timer globals; all I/O arrives via `Host.fn` and `Host.namespace`.
* **Stack-as-data snapshots (`toBytes`):** Serializes paused frames and locals so scripts survive async tool calls, human approvals, and daemon restarts.
* **In-flight call safety:** Classifies suspended calls as plain, idempotent, or durable to prevent unsafe double execution on crash replay.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Runtime.make()` + `Host.fn` / `Host.namespace` | Embedder API | Exposes explicit schema-described host tools only | Mediated by single `AgentPolicyGate` |
| `timeoutMs` / `maxOutputBytes` | Sandbox cap | Bounds script runtime and stdout volume | Mandatory quotas per `PTC` run |
| `toBytes` checkpoint export | Persistence | Serializes paused stack state to compact bytes | Stored in `srx-kernel.db` step rows |
| Call safety class (`plain`/`idempotent`/`durable`) | Host tool | Guards replay safety across process restarts | Verified on `srxd` crash recovery |
| `rune-psychoscript` binding | Rust crate | Bridges VM into Rust agent hosts | Pinned behind trait inside `srx-agent` |

---

## Developer Workflow Analysis

1. **Multi-tool batching (`PTC`):** Agents emit one compact JS script combining loops, filters, and tool calls instead of 10–20 sequential JSON turns.
2. **Policy-gated host calls:** Every `Host.fn` invocation crosses `Cedar` deny-wins policies and `TrustRank` taint checks inside `AgentPolicyGate`.
3. **Approval pause and resume:** When a script hits a gated action, `toBytes` saves state in `srx-kernel.db` until the human approves or restarts `srxd`.
4. **Heavy plugin handoff:** Compiled polyglot plugins still route to `wasmtime` `WASI 0.3` for Cranelift-verified isolation.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT` VM (`v0.20.0`, `828` stars); zero ambient OS globals; stack-as-data `toBytes` resumability; `async/await`/classes/generators without V8/Node; cuts multi-turn `PTC` overhead. |
| **Weaknesses** | Not a standalone OS security boundary; subset JS lacks npm/Node/native addons; pre-1.0 `v0.20.x` API churn; hosts must classify call idempotency accurately. |
| **Opportunities** | Lets `srx-agent` pause, approve, and resume batched `PTC` scripts cleanly across `srxd` restarts (`ADR-0002`). |
| **Threats** | Treating the VM as equivalent to Tier 1 microVM / Tier 2 OS sandboxes; parser DoS or heap exhaustion on hostile LLM scripts. |

### Strategic Takeaways

* **SO:** Embed `psychoscript` inside disposable `srx-agent` workers (`ADR-0002`) with `toBytes` checkpoints stored in `srx-kernel.db`.
* **WO:** Reserve `wasmtime` `WASI 0.3` for compiled polyglot plugins while `psychoscript` handles compact agent `PTC` scripts.
* **ST:** Mediate every `Host.fn` through `AgentPolicyGate` (`Cedar` + `TrustRank`) inside an outer `srx-sandbox` process.
* **WT:** Pin pre-1.0 revisions behind a first-party trait and enforce strict `timeoutMs`, heap, step, and `maxOutputBytes` quotas.

---

## Competitive Positioning and TCO

| Dimension | `psychoscript` (`v0.20.0`) | Alternatives (`V8`/Node, `wasmtime` `WASI 0.3`, JSON turns) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT`); slashes multi-turn LLM tokens | Multi-turn JSON burns extra input tokens | Lower `PTC` token spend |
| **Idle Footprint** | Lean bytecode VM (no V8/Node runtime) | Node/V8 heavy baseline RSS | Disposable worker inside `srx-agent` |
| **Offline / Air-Gap** | `100%` offline zero-egress VM | Same for `WASI 0.3` | `AirgapLocal` default |
| **Extensibility** | JS subset (`async/await`, `toBytes` resume) | `WASI 0.3` polyglot compiled guests | `psychoscript` `PTC` + `WASI 0.3` |
| **Governance / License** | `MIT` (`anomalyco/psychoscript`) | `Apache-2.0 WITH LLVM-exception` (`wasmtime`) | `MIT` core + outer OS sandbox |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Harness Engineer** | Batch loops and tool chains in one turn | 10–20 JSON turns burn latency and tokens | Low behind trait + `Host.fn` schema | Resumable `PTC` bytecode VM |
| **Daemon Reliability Dev** | Survive restarts during human approvals | In-memory loops lose local variables | Low via `toBytes` checkpoints | Transactional `srx-kernel.db` state |
| **Security Architect** | Run LLM-generated scripts least-privilege | Node/Python sandboxes expose ambient OS | Zero ambient `fs`/`fetch` globals | `srx-sandbox` + `AgentPolicyGate` |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Script mimics privileged host namespace | Only explicitly bound `Host.fn` exposed | Over-broad host function binding |
| **Tampering** | Altered `toBytes` snapshot replays forged state | Transactional SQLite + integrity hash | Local DB tampering by host user |
| **Repudiation** | Resumed script double-executes side effect | Plain/idempotent/durable call tracking | Misclassified custom host tool |
| **Information Disclosure** | Script reads env vars or files directly | Zero ambient OS globals (`fs`, `fetch`) | Authorized `Host.fn` returns secrets |
| **Denial of Service** | Infinite LLM loop or giant output buffer | `timeoutMs`, step budget, `maxOutputBytes` | Parser/GC edge-case spike |
| **Elevation of Privilege** | VM bug escapes bytecode sandbox | Disposable outer `srx-sandbox` worker | OS sandbox escape zero-day |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Double execution on crash replay** | High | Medium | Mutated repo/API state | Call safety class check | Require `idempotent`/`durable` tags |
| **Infinite loop in generated JS** | Medium | High | Active `PTC` turn | `timeoutMs` + step cap | Kill script; return structured error |
| **Pre-1.0 API break (`v0.21+`)** | Medium | High | `srx-agent` compile | Pinned revision + wrapper trait | Update adapter crate once |
| **LLM writes unsupported npm import** | Low | High | One `PTC` script | Bytecode compile error | Return clear allowed-API hint |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent harness engineers, daemon reliability developers, and security architects who run batched LLM-generated Programmatic Tool Calling (`PTC` / Code Mode) scripts. |
| **Positioning & Messaging** | Confined, resumable `MIT` JS bytecode VM (`v0.20.0`) with zero ambient `fs`/`fetch`/timer globals and stack-as-data `toBytes` snapshots across restarts. |
| **Distribution & Acquisition Channels** | `anomalyco/psychoscript` GitHub repo (`837` stars), `psychoscript.com`, `OpenCode` and `Baku` ecosystem adoption, and `rune-psychoscript` Rust bindings. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source embeddable VM and Rust/JS/Bun/Node bindings; commercial monetization plans by `anomalyco` remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Embeds via `Runtime.make()` and `Host.fn` to collapse 10–20 JSON tool turns into one script; durable `toBytes` approval pauses drive deeper host integration. |
| **Ecosystem, Partnerships & Moats** | Tight integration inside `anomalyco` tools (`OpenCode`, `Baku`) and support for `async/await`, classes, and generators without V8 or Node.js weight. |
| **Retention, Expansion & Risks** | Pre-1.0 `v0.20.x` API churn, idempotency classification burden on host tools, and lack of OS-level isolation push embedders to wrap it behind outer sandboxes. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Integrate `psychoscript` (`rune-psychoscript`) as a candidate `Foundation` `PTC` runtime inside `srx-agent` (`ADR-0002`) under `MIT` with clear `anomalyco` attribution.
* **Fork/fallback hedge:** Pin exact `v0.20.x` revisions behind a first-party Sharbh trait, persist `toBytes` checkpoints in `srx-kernel.db`, and route heavy compiled plugins to `wasmtime` `WASI 0.3`.
* **Boundary messaging:** Wrap `psychoscript` inside disposable `srx-sandbox` workers with `AgentPolicyGate` (`Cedar` + `TrustRank`) and `timeoutMs`/`maxOutputBytes` quotas rather than forking pre-1.0 VM internals early.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates multi-turn JSON tool-calling overhead via compact, confined JavaScript scripts.
* Supports pause/serialize/resume cleanly across approvals and process restarts.
* Permissive `MIT` license and zero ambient OS globals align with least-privilege execution.

### How Sharbh Outperforms or Uses It
* **Candidate `PTC` runtime inside `srx-agent` (`Foundation`, `ADR-0002`):** Runs inside a disposable worker process with explicit instruction-step budgets, heap quotas, and wall-clock timeouts—never as the sole defense-in-depth boundary.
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
