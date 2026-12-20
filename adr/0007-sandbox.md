# ADR-0007: PTC and Extension Boundary

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-19
* **Scope:** Deferred `v0.4.0` `srx-wasm` (`WASI 0.3` AOT) and `srx-policy` (`Cedar`, zero `OPA`/`Z3`). `psychoscript` is cut.

## Context

Sharbh supports two distinct code-execution workloads: durable user-installed extensions and ephemeral LLM-generated scripts chaining multiple tool calls (PTC / Code Mode). Running both inside one untyped JS VM weakens isolation. Compiling every one-shot script to WebAssembly adds latency and friction.

Two runtimes qualify: `WASI 0.3` (`wasmtime 48.0.x` LTS) and `psychoscript` (`MIT`, confined JS bytecode VM).

## Decision

Sharbh defers `srx-wasm` and `srx-wit` to `v0.4.0`, cuts `psychoscript`, and removes `OPA`/`Z3` from `srx-policy`:

1. **Durable extensions (`srx-wasm`, `v0.4.0`):** Run on **`WASI 0.3` (`wasmtime >= 48.0.12` LTS)** with AOT `.cwasm` and `sharbh:core@1.0.0`. Enforce `fuel` caps, `16 MiB` `put-blob` caps, and immutable CAS FD loads.
2. **Formal policy checks (`srx-verify`):** Run `cedar-policy-symcc 0.8+` against external `cvc5` (`BSD-3-Clause`, `Interop`) inside `VerifyLane::Lane1`, not inside `srx-policy`.

Neither runtime acts as a sole security boundary. Every host tool call crosses Sharbh's single **`AgentPolicyGate`** (`Cedar` with uniform `SecurityContext` and Step 0 receipt verification).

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
* [`psychoscript` Dossier](../dossiers/psychoscript/README.md)
* [Security Research Brief](../research/security.md)
* [Sharbh Concept Brief](../design/sharbh.md)
