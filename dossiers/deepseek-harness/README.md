# DeepSeek Harness (`deepseek-ai/deepseek-harness`, `dsh`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / `Node.js` built on the `Cordis` plugin kernel (`tool-cordis`), `PTC` / Code Mode SDK, `MCP`, dynamic plugin manager
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DeepSeek Harness (`dsh`)** (`deepseek-ai/deepseek-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `deepseek-ai/deepseek-harness` | SPDX `MIT` | release `dsh-v0.3.0-rc.4` | stars `298,162` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

DeepSeek Harness (`dsh-v0.3.0-rc.4`) is a massive-adoption `MIT` agent runtime built on the formula `Agent = Model + Harness` and the principle that "everything is a plugin." Its TypeScript/`Node.js` architecture runs on the `Cordis` kernel with zero hardcoded core capabilities.

* **`Cordis` plugin kernel:** Manages dynamic plugin mounting, unmounting, lifecycle effects, dependency injection, and event dispatch so unloading a plugin unwinds registrations cleanly with zero leftover state.
* **Unprivileged zero-capability core:** Stores, context compaction, model adapters, UIs, sandboxes, subagent schedulers, and agent loops themselves all inject purely as plugins.
* **Four built-in presets:** Ships `Minimal`, `Standard`, `Code` (`PTC`), and `Creator` (`Cordis`) runtime profiles out of the box.
* **Programmatic Tool Calling (`PTC` / Code Mode):** Lets models emit one compact typed TypeScript program composing loops, filters, and parallel tool calls via a Code Mode SDK instead of dozens of sequential JSON round trips.
* **Structured output capture:** Returns stdout, stderr, return values, runtime errors, and source-attributed image outputs concisely to context without dumping intermediate noise.
* **Creator Mode self-extension:** Lets the agent author, hot-load, inspect, and iterate on new plugins live during a session without restarting the harness.
* **Runtime introspection (`tool-cordis`):** Exposes read-only introspection so models query active platform providers, mounted plugin slots, and runtime state dynamically.
* **Plugin Manager + `MCP` / `npm`:** Loads official bundles, `npm` packages, and `MCP` tool servers dynamically at runtime.
* **Open `MIT` license:** Clean permissive reference architecture for studying `PTC` ergonomics and clean lifecycle unwinding.
* **Huge community scale:** Reached `297,734` GitHub stars by December 2026 at pre-1.0 `dsh-v0.3.0-rc.4`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `dsh` TypeScript/`Node.js` CLI switching `Minimal`, `Standard`, `Code` (`PTC`), and `Creator` presets. |
| TUI | Partial | Interactive terminal streaming UX and plugin management prompts. |
| Desktop GUI | None | No standalone native desktop ADE. |
| IDE | Partial | Extensible via plugin/protocol adapters; lacks native Rust `ropey`/GPU editor. |
| Web | Partial | Pluggable UI layer supports web-oriented frontend plugins outside core. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime presets:** Select between `Minimal` (bare loop), `Standard` (everyday tools), `Code` (`PTC` programmatic tool execution), and `Creator` (`Cordis` live plugin authoring).
* **Cordis inspector:** Mounting `tool-cordis` exposes active runtime slots and provider wiring as read-only agent context.
* **Hot-reload lifecycle:** `Cordis` effect tracking unwinds event listeners, routes, and tool entries cleanly when unmounting plugins mid-session.
* **Pre-1.0 RC status:** Release `dsh-v0.3.0-rc.4` indicates rapid API movement across plugin slot schemas.

---

## Architecture

```mermaid
flowchart LR
  User["Developer / Prompt"] --> Cordis["Cordis Kernel (Mount / Unmount / DI)"]
  Cordis --> Loop["Agent Loop Plugin (Minimal / Standard / Code / Creator)"]
  Cordis --> Insp["tool-cordis Introspection"]
  Cordis --> Mod["Model + Compaction + Store Plugins"]
  Cordis --> Sand["Sandbox Plugin (Swappable — Risk Surface)"]
  Loop --> PTC["PTC Code Mode SDK (TS Script Execution)"]
  PTC --> MCP["npm / MCP Tool Plugins"]
```

* Making sandboxing, policy checks, and evaluation swappable `Cordis` plugins creates a severe privilege-escalation tension under `Creator Mode` or prompt injection.

---

## Release Notes and Feature Evolution

* **`dsh-v0.3.0-rc.4` (`pushed 2026-12-17`, `297,734` stars, `MIT`):** Pairs the `Cordis` dynamic mount/unmount kernel with four built-in presets (`Minimal`, `Standard`, `Code`, `Creator`), the `PTC` / Code Mode SDK, `tool-cordis` introspection, and a runtime `npm`/`MCP` plugin manager.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Preset / Slot / Tool | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Runtime presets** | `Minimal`, `Standard`, `Code`, `Creator` | Selects bare loop, tools, `PTC`, or live authoring | Locked `srxd` kernel + outer planes |
| **Plugin lifecycle** | `Cordis` mount/unmount kernel | Unwinds DI registrations and event listeners cleanly | Immutable `CAS-FD` plugin slots |
| **Runtime introspection** | `tool-cordis` | Queries active providers and mounted plugin slots | Read-only `srx config inspect` |
| **Batched tool execution** | `PTC` / Code Mode SDK | Runs typed TypeScript scripts over tool calls | Confined `psychoscript` / `srx-wasm` |
| **Extension manager** | `npm` and `MCP` plugin loader | Hot-loads packages dynamically at runtime | `sigstore`-verified `WASI 0.3` + `fuel` |

---

## Developer Workflow Analysis

1. **Preset selection:** Developer starts `dsh` in `Minimal`, `Standard`, `Code` (`PTC`), or `Creator` mode to match task scope.
2. **Slot inspection:** Agent queries `tool-cordis` to read active model adapters, stores, and mounted tool providers.
3. **Batched `PTC` loop:** Under `Code` mode, the model emits one TypeScript script to batch loops, filters, and parallel tool calls.
4. **Live self-extension:** Under `Creator` mode, the agent hot-loads new plugins mid-session, exposing the swappable sandbox-boundary hazard.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `297,734` GitHub stars, release `dsh-v0.3.0-rc.4`, pushed `2026-12-17`, license `MIT`.
* **Turn-reduction benefit:** `PTC` / Code Mode cuts intermediate round trips and context bloat when batching multi-tool loops, though exact savings depend on task branching depth.
* **Benchmark note:** Sharbh contains no measured idle-RSS or latency benchmark comparing `dsh-v0.3.0-rc.4` against pure-Rust `srx-agent`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Unprivileged-core security hazard:** Making sandboxes, policy gates, circuit breakers, and evals swappable plugins allows `Creator Mode` or prompt-injected tool calls to weaken, shadow, or unmount isolation boundaries (Landscape Matrix Tension #8).
* **`Node.js`/TypeScript runtime weight:** Running `Node.js` and dynamic TypeScript `PTC` scripts carries higher idle RSS and broader host attack surface than confined bytecode VMs or `WASI 0.3`.
* **Mutable runtime plugin TOCTOU:** Hot-loading unpinned `npm` plugins lacks `sigstore` attestations and immutable content-addressed file-descriptor execution.
* **No native IDE / worktree / verification kernel:** Lacks a sub-16 ms `ropey`/GPU editor, persistent PTY mux, CoW `Git` worktree DAG, sequential Refinery merge queue, and blind `srx-oracle` holdouts.
* **Pre-1.0 churn (`rc.4`):** Rapid plugin-slot changes complicate pinning long-lived enterprise extensions.

---

## SWOT Analysis

* **Strengths:** Clean `Cordis` effect-unwinding kernel, ergonomic `PTC` / Code Mode SDK, `4` built-in presets, `MIT` license, and `297,734` stars (`dsh-v0.3.0-rc.4`).
* **Weaknesses:** Unprivileged core makes sandboxes and policy gates swappable plugins; `Node.js` runtime weight; mutable unpinned `npm` plugins; pre-1.0 `rc.4` churn.
* **Opportunities:** Combines `PTC` turn-reduction ergonomics with an immutable trusted pure-Rust kernel (`srxd`) and confined `WASI 0.3` execution ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** `Creator Mode` or prompt-injected tool calls can unmount or shadow swappable sandbox plugins inside `dsh`.

---

## Competitive Positioning and TCO

| Dimension | DeepSeek Harness (`dsh-v0.3.0-rc.4`) | Sharbh `srx-agent` + `srx-wasm` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | `Node.js` + dynamic TS runtime | Pure Rust `srxd` (`<50 MB` target) |
| Trusted boundary | Swappable `Cordis` sandbox plugin | Immutable kernel in `srxd` (`ADR-0007`) |
| `PTC` execution | Host `Node.js` / TypeScript | Confined `WASI 0.3` + `fuel` caps |
| Plugin loading | Unpinned `npm` hot-load | `sigstore`-verified `CAS-FD` slots |
| ADE integration | CLI + partial TUI/Web | All 6 surfaces + CoW worktrees |

* **Operational TCO:** Locking security invariants inside compiled Rust cuts runtime plugin audit cost and prevents `rc.4`-style extension drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agent-runtime engineer:** Wants clean plugin lifecycle unwinding and batched `PTC` scripts that cut multi-tool round trips.
* **Security engineer:** Wants immutable sandboxes, `Cedar` policies, and circuit breakers that live `Creator Mode` cannot unmount.
* **Enterprise team:** Wants `sigstore`-verified, pinned extensions instead of dynamic `npm` installs at runtime.
* **Switching costs:** Low for outer `MCP` and `SKILL.md` tools; migration moves `PTC` scripts onto confined `WASI 0.3` / `psychoscript` with zero `Node.js` lock-in.

---

## STRIDE Threat Model

| Category | Risk in DeepSeek Harness (`dsh`) | Mitigation in Sharbh (`srxd` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Malicious `npm` plugin shadows trusted provider | `sigstore`-verified `CAS-FD` extension loading |
| **Tampering** | `Creator Mode` unmounts sandbox or policy plugin | Keep sandbox, `Cedar`, and breakers immutable in `srxd` |
| **Repudiation** | Unlogged hot-loaded plugin mutates runtime slots | Record plugin loads and `PTC` calls in `srx-audit.db` |
| **Information Disclosure** | Host `Node.js` `PTC` script reads secrets | Default-deny WIT caps + zero ambient OS globals |
| **Denial of Service** | Rogue `PTC` loop exhausts CPU/heap | Enforce `fuel` caps, heap quotas, and wall timeouts |
| **Elevation of Privilege** | Swapped sandbox plugin grants host access | Immutable kernel boundary + `AgentPolicyGate` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Prompt injection unmounts sandbox | Full host escape | High | Boundary integrity check | Hardcode sandbox outside plugin slots |
| Unpinned `npm` plugin TOCTOU | Compromised runtime code | High | Missing `sigstore` attestation | Execute from immutable `CAS-FD` descriptors |
| Pre-1.0 slot schema shift (`rc.4`) | Extensions break on upgrade | Medium | Plugin load failure | Versioned WIT contracts + LTS `wasmtime` |
| Runaway `PTC` loop | Session hang or OOM | Medium | `fuel` / timeout exhaustion | Enforce hard `fuel` and memory limits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent-runtime builders, prompt engineers, and TypeScript/`Node.js` teams who want a hyper-modular `Agent = Model + Harness` runtime with batched tool scripting. |
| **Positioning & Messaging** | Viral `MIT` manifesto ("everything is a plugin") that pairs the `Cordis` mount/unmount kernel, four presets (`Minimal`, `Standard`, `Code`, `Creator`), `tool-cordis`, and `PTC` Code Mode. |
| **Distribution & Acquisition Channels** | Massive GitHub virality (`298,162` stars snapshot at `dsh-v0.3.0-rc.4`), `deepseek.com` halo, `npm` plugin installs, and `MCP` ecosystem bridges. |
| **Pricing, Packaging & Monetization** | Free `MIT` TypeScript/`Node.js` CLI (`dsh`) with zero hosted harness fee; users pay separate model API costs (DeepSeek or external endpoints). |
| **Sales Motion & Adoption Loop** | Instant viral CLI adoption: boot `Minimal` or `Standard` preset, switch to `Code` (`PTC`) to cut JSON round trips, then hot-load plugins in `Creator` mode. |
| **Ecosystem, Partnerships & Moats** | Unmatched `298k`-star mindshare, clean `Cordis` effect-unwinding DI, and ergonomic TypeScript `PTC` batching that cuts intermediate context noise. |
| **Retention, Expansion & Risks** | Pre-1.0 `rc.4` slot churn, an unprivileged core that lets `Creator Mode` unmount or shadow sandboxes, unpinned `npm` TOCTOU risks, and `Node.js` weight. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target security engineers and ADE teams burned by `dsh`'s swappable sandbox plugin hazard (`Creator Mode` or prompt injection unmounts isolation), pre-1.0 `rc.4` churn, and `Node.js` RSS overhead.
* **Concrete migration and PoV:** Lock sandbox, `Cedar` policy, `srx-oracle` holdouts, VCS invariants, and 5 SQLite circuit breakers inside immutable `srxd`. Run `PTC` scripts inside confined `psychoscript` or `srx-wasm` (`wasmtime 48.0`, `WASI 0.3`, `fuel` caps, `sigstore` `CAS-FD`, `ADR-0006`, `ADR-0007`).
* **Crisp counter-messaging:** Keep Sharbh's outer extension planes (`SKILL.md`, `MCP`, `ACP`, `WASI 0.3`) swappable. Make the `<50 MB` Rust trusted kernel, `Cedar`, and `AgentPolicyGate` impossible to unmount.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved `PTC` / Code Mode slashes round-trip latency and intermediate token bloat on bulk multi-tool workflows.
* Clean `Cordis` effect-unwinding makes prototyping providers, tools, and UI views fast and ergonomic.
* Massive `MIT` community momentum (`297k` stars) validates modular agent-harness design.

### How Sharbh Outperforms or Uses It
* **Immutable trusted kernel + swappable outer planes:** Locks sandbox enforcement, `Cedar` policy, `srx-oracle` holdout airlock, VCS invariants, egress proxy, and 5 SQLite circuit breakers inside immutable pure-Rust `srxd` that no plugin or `Creator Mode` can unmount. Extensions live strictly in outer planes (`SKILL.md`, `MCP`, `ACP`, `WASI 0.3`, optional `psychoscript`, [ADR-0006](../../adr/0006-transport.md)).
* **Confined pure-Rust `PTC`:** Runs batched scripts natively inside `srx-agent` using confined `psychoscript` bytecode (zero ambient OS globals) or `srx-wasm` (`wasmtime 48.0` LTS with `fuel`/memory caps and default-deny WIT capabilities), mediating every inner tool call through `AgentPolicyGate` ([ADR-0007](../../adr/0007-sandbox.md)).
* **Immutable `CAS-FD` extension loading:** Executes `sigstore`-verified `.wasm` and `SKILL.md` artifacts from immutable content-addressed file descriptors to prevent mutable-path TOCTOU races—zero `Node.js` host dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* No swappable sandbox, policy, circuit-breaker, or holdout-oracle plugins mutable from `Creator Mode`.
* No model-generated TypeScript `PTC` scripts executed on a host `Node.js` runtime with ambient filesystem/network access.
* No unpinned runtime plugin loading lacking `sigstore` attestations, `fuel` caps, or `CAS-FD` integrity.

---

## Primary Sources

* [deepseek-ai/deepseek-harness GitHub repository](https://github.com/deepseek-ai/deepseek-harness)
* [DeepSeek AI official site](https://www.deepseek.com/)
* [deepseek-ai/deepseek-harness releases (dsh-v0.3.0-rc.4)](https://github.com/deepseek-ai/deepseek-harness/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1 Tension #8, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
