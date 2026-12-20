# DeepSeek Harness (`deepseek-ai/deepseek-harness`, `dsh`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript (Node.js) built atop the **Cordis** plugin kernel
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DeepSeek Harness (`dsh`)** (`deepseek-ai/deepseek-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `deepseek-ai/deepseek-harness` | SPDX `MIT` | release `dsh-v0.3.0-rc.4` | stars `297,734` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Cordis Plugin Kernel & "Everything Is a Plugin"
* Built on **Cordis**, a spatiotemporal composability kernel where model providers, session stores, sandboxes, UIs, agent loops, and tools are all dynamically mountable/unmountable service plugins.
* Enables hot-swapping components and **Creator Mode** workflows that synthesize, mount, and iterate on new plugins at runtime without restarting or rewriting core harness logic.

### Programmatic Tool Calling (PTC / Code Mode)
* Replaces turn-by-turn sequential JSON tool round-trips with **Programmatic Tool Calling (PTC)** — the model writes a short typed TypeScript program that batches, loops, filters, and joins multiple tool calls inside an execution runtime.
* Returns only the condensed final result to the LLM context window, cutting turn latency and intermediate token bloat during bulk exploration or multi-step refactoring.

---

## Architectural Trade-offs & Limitations

* **Unprivileged-core security hazard:** Making *security, sandboxing, policy checks, and evaluation harnesses* swappable runtime plugins lets Creator Mode or prompt-injected tool calls weaken, shadow, or unmount the very isolation boundaries meant to contain them.
* **Node.js/TypeScript runtime footprint:** Requires Node.js and executes model-generated TypeScript scripts dynamically, creating heavy idle RSS and broad attack surface if executed outside strict OS/WASM confinement.
* **No native Rust IDE / worktree / verification kernel:** Lacks a sub-16 ms in-process editor, persistent PTY mux, CoW Git worktree DAG, sequential Refinery merge queue, or blind holdout oracle.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **PTC (Code Mode)** cuts round-trip latency and intermediate context consumption by letting models compose loops, filters, and parallel tool queries inside a single typed script.
* Clean service-plugin extensibility allows rapid prototyping of new tools, providers, and UI views.

### How Sharbh Outperforms or Uses It
* **Immutable Trusted Kernel + Open Swappable Extension Planes:** Resolves Cordis's security contradiction (Landscape Matrix Tension #8) by locking **sandbox enforcement, `Cedar` policy, `srx-oracle` holdout airlock, VCS invariants, egress proxy, and 5 SQLite circuit breakers** inside an immutable pure-Rust kernel (`srxd`) that **no plugin or Creator Mode can override or unmount**. Swappable extensions live strictly in outer planes (`SKILL.md`, `MCP`, `ACP`, `WASI 0.3`, optional `psychoscript`).
* **Confined pure-Rust PTC (`psychoscript` / `WASI 0.3`):** Ships PTC natively inside `srx-agent` using a confined JS bytecode VM (`psychoscript`, zero ambient OS access) or **`srx-wasm`** (`wasmtime 48.0` LTS, `fuel`/memory caps, default-deny WIT capabilities) — retaining batch tool-chaining speed while enforcing OS-level `srx-sandbox` + single `AgentPolicyGate` (`Cedar`) authorization on every tool call made *by* the script.
* **Zero Node.js host dependency & immutable CAS execution:** Verified `.wasm` and `SKILL.md` extensions execute from `sigstore`-verified immutable content-addressed file descriptors (preventing mutable-path TOCTOU races), eliminating Node.js runtime bloat.

### Structural Weaknesses Sharbh Refuses to Inherit
* Treating sandbox, policy, circuit-breaker, and holdout-verification boundaries as hot-swappable plugins mutable from Creator Mode.
* Running model-generated TypeScript PTC scripts on a host Node.js runtime with ambient OS or filesystem access.
* Unpinned runtime plugin loading lacking `sigstore` attestations, `fuel` caps, or CAS-FD TOCTOU protection.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1 Tension #8, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
