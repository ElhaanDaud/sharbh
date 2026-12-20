# Cosine (Genie / Lumen / `CosineAI/cli`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [CosineAI/cli](https://github.com/CosineAI/cli)
* **Access & License:** **Proprietary** commercial software (closed-source CLI `cos`, desktop app, cloud platform, and custom Lumen/Genie models)
* **Language / Stack:** Closed proprietary CLI / Desktop / Cloud stack
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Cosine** (`CosineAI/cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CosineAI/cli` | release `latest` | stars `0` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Cosine pairs custom fine-tuned software-engineering models (Genie / Lumen) with a closed-source autonomous coding CLI, desktop client, and enterprise/air-gapped deployment offering.

---

## Architectural Trade-offs & Limitations

* **Fully closed runtime & model weights:** Proprietary CLI, cloud platform, and model licensing prevent inspection, local modification, permissive redistribution, or open-ecosystem interoperability.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates vertical alignment between fine-tuned SWE models and repository-scale task harnesses—including demand for air-gapped enterprise deployments.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Fully proprietary stack incompatible with Sharbh's `MIT` local-first ADE.
* Sharbh supports air-gapped operation openly via `Airgap-Local` OS egress policies, local open-weight inference (`srx-llm` / `llama-server` / `mlx-lm`), and sanitized JSONL distillation traces for teams training their own custom LoRA adapters.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero closed-source coding runtimes, proprietary model lock-in, or commercial air-gap paywalls.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
