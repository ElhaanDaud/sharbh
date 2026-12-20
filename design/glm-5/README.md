# Zhipu GLM-5 Harnesses

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Z.ai GLM](https://z.ai)
* **Access & License:** Model weights mostly **MIT** *(verify license per release checkpoint)*; hosted API **Commercial**
* **Language / Stack:** OpenAI/Anthropic-compatible local/remote inference endpoints plus community ACP adapters
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zhipu GLM-5 Harnesses**

---

## Core Concepts & Technical Mechanisms

* Long-horizon tool-calling and skill-tuned open-weight models capable of running locally on capable hardware or remotely through OpenAI- and Anthropic-compatible APIs.
* Ecosystem CLI harnesses wrap these endpoints with community ACP adapters for editor attachment.

---

## Architectural Trade-offs & Limitations

* **Per-release license verification needed:** While most checkpoints carry MIT weight licenses, commercial API endpoints and bundled harness scripts vary and must be checked per release before inclusion in automated pipelines.
* **Hardware memory bandwidth requirements:** Full-precision or lightly quantized weights exceed typical 16 GB laptop budgets, requiring aggressive quantization or remote API routing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides open-weight, tool-calling and skill-tuned models accessible via standard OpenAI/Anthropic-compatible protocols without exclusive vendor API lock-in.

### How Sharbh Outperforms or Uses It
* **Optional model/adapter `Interop` only:** Consumed through Sharbh's `srx-llm` OpenAI-compatible local/remote router (with explicit VRAM leases managed by the Resource Lease Broker) or optional external ACP adapters behind `AgentPolicyGate`.
* **License-gated SBOM checks:** Tracks downloaded model-weight licenses explicitly under Section 17.2 non-Cargo SBOM verification while keeping core agent orchestration in pure Rust (`srx-agent`) independent of any single model family.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling agent harnesses, sandbox policies, or tool schemas to one model vendor's hosted API or unverified weight checkpoint.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
