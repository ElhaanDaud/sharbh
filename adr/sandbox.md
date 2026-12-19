# ADR-0007: PTC and Extension Boundary

* **Status:** Accepted
* **Date:** 2026-12-19
* **Scope:** `srx-wasm` hosts both `ExtensionRuntime` (`WASI 0.3`) and optional `PtcRuntime` (`psychoscript`) in disposable OS-confined workers. `srx-agent` invokes `PtcRuntime` over IPC and stores `toBytes` checkpoints in `srx-kernel.db`.

## Context

Sharbh supports two distinct code-execution workloads: durable user-installed extensions and ephemeral LLM-generated scripts chaining multiple tool calls (PTC / Code Mode). Running both inside one untyped JS VM weakens isolation. Compiling every one-shot script to WebAssembly adds latency and friction.

Two runtimes qualify: `WASI 0.3` (`wasmtime 48.0.x` LTS) and `psychoscript` (`MIT`, confined JS bytecode VM).

## Decision

Sharbh enforces a **strict dual boundary** behind internal `ExtensionRuntime` and `PtcRuntime` traits:

1. **Durable extensions (`srx-wasm`):** Run strictly on **`WASI 0.3` (`wasmtime 48.0.x` LTS, `Apache-2.0 WITH LLVM-exception`)** using shared `srx-wit` interfaces, `fuel` caps, linear-memory caps, and immutable CAS FD loading.
2. **Ephemeral PTC scripts (`srx-wasm` worker):** `srx-agent` calls `psychoscript` (`MIT`) over IPC. Workers enforce step budgets, heap caps, timeouts, and `toBytes` checkpoints in `srx-kernel.db`.

Neither runtime acts as a sole security boundary. Every host tool call crosses Sharbh's single **`AgentPolicyGate`** (`Cedar` deny-wins plus `TrustRank × ActionRisk`).

## Consequences

### Positive

* Polyglot durable plugins (Rust, MoonBit, Blood, Fire) run under LTS Cranelift CVE maintenance and capability-typed `srx-wit` contracts.
* Shared `srx-wit` types deploy `async-distributable` components to optional cluster `wasmCloud` without rewriting interfaces.
* Confined `psychoscript` runs batched multi-tool scripts with low startup cost and zero ambient OS access.
* `toBytes` checkpoints allow paused PTC scripts to survive daemon restarts and human approval prompts.

### Trade-offs and Mitigations

* Maintaining two runtimes widens CI security testing. CI runs adversarial escape, `fuel`, timeout, and `AgentPolicyGate` bypass tests against both engines.
* `wasmtime` ships frequent major versions with periodic Cranelift CVEs. Sharbh pins the `48.0.x` LTS branch and tracks patch releases.
* `psychoscript` lacks hardware virtualization or `srx-wit` typing. Host mediation and worker OS confinement remain mandatory for every script.

## First-Party Library and Fork Path

If `psychoscript` incurs sandbox CVEs or lacks checkpoint hooks, Sharbh may fork `MIT` `psychoscript` with attribution. Sharbh may also author a first-party pure-Rust typed `srx-ptc` bytecode interpreter bound directly to `srx-wit` schemas and `AgentPolicyGate`.

## Future Enhancements

* Enable full WASI 0.3 async `stream<T>` and `future<T>` plugin hooks.
* Pass bulk plugin payloads over zero-copy `SCM_RIGHTS` shared-memory rings.
* Resume paused PTC scripts deterministically from `toBytes` snapshots after human `Cedar` approvals and daemon restarts.
* Verify third-party extensions through a cached `sigstore` attestation manifest.
* Burst `async-distributable` `srx-wit` components transparently onto cluster `wasmCloud` lattices.

## Alternatives Rejected

* **`WASI 0.3` only:** Adds compilation and startup friction for short-lived LLM-generated multi-tool scripts.
* **`psychoscript` primary for durable plugins:** Weaker ABI typing and lacks shared `srx-wit` portability to `wasmCloud`.

## Exit Trigger

Remove `psychoscript` (or replace it with `srx-ptc`) if it incurs an unpatched sandbox-escape CVE or if `WASI 0.3` guest-JS startup matches within `5 ms` in CI.

## Cross-References

* [ADR Index](./README.md)
* [`psychoscript` Dossier](../design/psychoscript/README.md)
* [Security Research Brief](../research/security.md)
* [Sharbh Concept Brief](../design/sharbh.md)
