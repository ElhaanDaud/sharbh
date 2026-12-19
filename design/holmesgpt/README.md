# HolmesGPT (`HolmesGPT/holmesgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project; fka `robusta-dev/holmesgpt`)
* **Language / Stack:** **Python** (FastAPI, Uvicorn, LiteLLM)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HolmesGPT** (`HolmesGPT/holmesgpt`)

---

## Core Concepts & Technical Mechanisms

HolmesGPT is a read-only investigative SRE agent correlating Kubernetes cluster state, Prometheus metrics, logs, traces, and operational runbooks to produce root-cause analysis reports.

---

## Architectural Trade-offs & Limitations

* **Python + LiteLLM supply-chain/runtime surface:** External Python runtime (note Section 18.2 specifically cites LiteLLM 2026 package compromise as a reason Sharbh forbids unpinned external supply-chain bundles) scoped narrowly to Kubernetes/observability triage.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Read-only-by-default SRE root-cause correlation across metrics, logs, traces, and Kubernetes APIs.

### How Sharbh Outperforms or Uses It
* **External CLI/MCP SRE tool (`Interop`):** Discovered externally via `ade doctor` and invoked out-of-process behind `ade-mcp-port` + `Cedar` read-only policy—never linking Python or LiteLLM inside Sharbh. Feeds structured incident root-cause context back into Sharbh worktree debugging tasks.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Python/LiteLLM dependencies inside Sharbh's `MIT OR Apache-2.0` Rust core.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
