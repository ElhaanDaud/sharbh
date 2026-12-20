# Strobe

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/strobe](https://github.com/anomalyco/strobe)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** CLI + MCP server (measuring web pages, Electron apps, native binaries, Node/Bun runtimes)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strobe** (`anomalyco/strobe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/strobe` | SPDX `MIT` | release `v0.44.1` | stars `209` | pushed `2026-12-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Strobe is an agent-native performance benchmarking and profiling referee from Anomaly (`anomalyco`) built in Rust, enforcing statistical rigor on agent performance claims.

* **Comparative A/B Performance Referee:** Runs controlled side-by-side benchmarks comparing baseline ("old") versus candidate ("new") implementations across web pages, Electron apps, native processes, and JavaScript runtimes (Node/Bun).
* **Confidence-Interval Verdicts:** Computes statistical confidence intervals and explicitly refuses to endorse noisy, under-sampled, or indefensible data — countering the common LLM failure mode of declaring a "speedup" from one noisy timing run.
* **`anomalyco` MCP-First Design Pattern:** Exposes measurement runs, structured verdicts, variance breakdowns, and refusal reasons over both CLI and MCP so agents receive machine-readable evidence instead of hand-interpreting raw log text.

---

## Architectural Trade-offs & Limitations

* **Measurement Overhead & Hardware Contention:** Controlled benchmarking requires quiet CPU/memory/GPU headroom; running Strobe alongside parallel agent builds (`cargo build`, `nextest`, or local LLM inference) contaminates confidence intervals and triggers defensible refusals.
* **Out-of-Process Verifier Role:** Benchmarking orchestration varies wildly across targets (web, Electron, native, Node/Bun) and belongs in an ephemeral verification worker rather than `srxd`.
* **No Substitute for Correctness Gates:** Strobe validates latency/throughput deltas, not functional correctness, types, or security invariants.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, `MIT`-licensed comparative benchmarking referee spanning native, web, Electron, and Node/Bun processes.
* Refuses statistically indefensible claims using confidence intervals rather than letting agents cherry-pick a single lucky benchmark run.
* Follows the `anomalyco` dual CLI + MCP pattern, emitting structured pass/fail/refuse evidence directly consumable by agent verification loops.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` verifier inside `srx-verify`:** Sharbh runs Strobe out-of-process as a specialized CLI/MCP benchmark verifier inside `srx-verify` (and optionally Refinery pre-merge performance lanes), feeding its structured confidence-interval verdicts straight into `VerificationEnvelope`.
* **Contention-free scheduling via Resource Lease Broker:** Unlike standalone benchmarking, Sharbh's Resource Lease Broker can pause competing heavy compilation or local GPU inference lanes while Strobe executes, producing cleaner, lower-variance confidence intervals.
* **Paired with correctness & security gates:** Strobe performance verdicts stand alongside `cargo-nextest`, `cargo test --doc`, `Cedar` policy checks, and formal/static verifiers — preventing fast-but-broken regressions from merging.
* **Zero idle cost:** Workspaces without performance gates incur zero dependency or daemon overhead inside Sharbh's core.

### Structural Weaknesses Sharbh Refuses to Inherit
* Uncontrolled "single-run timing" claims accepted without confidence intervals or variance checks.
* Running benchmarks concurrently against unscheduled parallel build/LLM workloads that invalidate results.
* Embedding multi-target browser/Electron profiling harnesses directly inside the `<50 MB` idle `srxd`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
