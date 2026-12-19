# Cross-Language Agent SDKs

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Open-source, **MIT / Apache-2.0**
* **Language / Stack:** **Python / TypeScript / Go**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenAI Agents SDK / Google ADK / AWS Strands / PydanticAI / Smolagents**

---

## Core Concepts & Technical Mechanisms

| SDK | License | Distinct Mechanism |
| :--- | :--- | :--- |
| **OpenAI Agents SDK** | MIT | Minimalist multi-agent loop with typed handoffs, input/output guardrails, MCP, and tracing. |
| **Google ADK** | Apache-2.0 | Deterministic workflow nodes (sequential/parallel/loop), A2A delegation, HITL confirmations, eval harnesses. |
| **AWS Strands Agents** | Apache-2.0 | Thin model-driven loop with native MCP, OpenTelemetry tracing, and policy sandbox hooks. |
| **PydanticAI** | MIT | Strict typed dependency injection, validated structured outputs, `pydantic_graph`, `pydantic_evals`. |
| **Smolagents** | Apache-2.0 | Minimal `CodeAgent` paradigm emitting Python code instead of JSON tool calls to cut step counts. |

---

## Architectural Trade-offs & Limitations

* **Non-Rust runtimes & vendor gravity:** Require Python/TS/Go execution environments and nudge telemetry/deployment toward proprietary vendor surfaces (OpenAI hosted tracing, Vertex AI, Bedrock, Pydantic Logfire).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Converged on clean, minimal primitives: typed DI/schemas, explicit guardrails, deterministic vs LLM nodes, OTel spans, and CodeAgent/PTC execution.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust synthesis inside `ade-agent-worker` + `ade-telemetry` (`Supersede`):**
  * Typed DI and validated tool schemas via Rust traits + `serde`/`schemars` (PydanticAI pattern).
  * Single `Cedar` `AgentPolicyGate` guardrails + typed handoffs (OpenAI Agents / Strands pattern).
  * OTel `AdeSpanEvent` taxonomy mapped to `gen_ai.*` string keys (Strands pattern).
  * Deterministic DAG nodes + HITL gates in `ade-kernel` (Google ADK pattern).
  * Sandboxed PTC / Code Mode via `psychoscript` + `WASI 0.3` (Smolagents pattern—without arbitrary host Python).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python/Node/Go agent frameworks or pushes telemetry toward mandatory commercial SaaS backends.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
