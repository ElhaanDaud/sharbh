# Inspect AI (UK AISI)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [UKGovernmentBEIS/inspect_ai](https://github.com/UKGovernmentBEIS/inspect_ai)
* **Access & License:** **MIT** (`UKGovernmentBEIS/inspect_ai`)
* **Language / Stack:** Python 3.11+ (commonly managed with `uv`), CLI (`inspect eval`, `inspect view`), VS Code extension, companion benchmark suite (`Inspect Evals`, 200+ tasks including SWE-bench/GPQA)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Inspect AI** (UK AISI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `UKGovernmentBEIS/inspect_ai` | SPDX `MIT` | release `0.3.298` | stars `3,586` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Inspect AI is an `MIT`-licensed declarative evaluation harness developed by the UK AI Security Institute for testing models and multi-turn agents against reproducible benchmark suites.

* **Multi-turn agent evaluation:** Supports multi-turn tool-calling dialogues, sandboxed code execution environments, MCP tool invocation, and model-graded or deterministic scorers.
* **Standardized benchmark catalog:** Pairs with `Inspect Evals` (200+ tasks including SWE-bench and GPQA), allowing teams to run external reference benchmarks without rewriting task harnesses.
* **Local transcript inspection:** Ships `inspect view` for inspecting recorded agent trajectories locally and supports zero-egress execution when aimed at local OpenAI-compatible inference endpoints.

---

## Architectural Trade-offs & Limitations

* **Python-only out-of-process runtime:** Requires Python 3.11+, package resolution (commonly `uv`), and optional container/sandbox backends on macOS/Linux.
* **Not an ADE control plane:** Designed for batch benchmark runs and CI scoring rather than interactive terminal multiplexing, `<50 MB` resident daemon management, or live worktree orchestration.
* **Supply-chain discipline required:** Running unpinned `uvx` or floating PyPI dependencies conflicts with Sharbh's pinned artifact and SBOM policy.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broad library of community-maintained agent and coding benchmarks (`Inspect Evals`, 200+ tasks) with reproducible scoring semantics and MCP support.
* Permissive `MIT` license and offline capability against local model servers make it viable for sovereign CI evaluation runs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh invokes pinned `inspect eval` jobs strictly as an optional external CI/benchmark runner pointed at local zero-egress endpoints or Sharbh-managed target sandboxes — never embedded inside `srxd`.
* **Native verification inside the ADE loop:** Everyday task verification, blind holdout grading, and retry convergence run natively inside Rust `srx-oracle` using `#[serde(deny_unknown_fields)]` `AuthorView` vs `AuditorView` structs, `EvidenceTier` subordination, and `VerificationEnvelope` requirement-ID summaries — without spawning a Python interpreter per edit.
* **Isolated execution:** When invoked, Inspect AI runs behind explicit CLI boundaries, `Cedar` authorization, and sandboxed mounts so benchmark tasks cannot access host credentials or mutable workspace state.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds a Python 3.11+ runtime or `uv` dependency inside Sharbh's core binary or default local install.
* Never allows unpinned `uvx` package execution; any optional Inspect AI invocation uses pinned versions outside the core Cargo graph.
* Never exposes raw holdout traces directly to the authoring agent loop where reward hacking can occur.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
