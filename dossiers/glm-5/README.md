# Zhipu GLM-5 Harnesses (`zai-org/GLM-5`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Z.ai GLM](https://z.ai) | [zai-org/GLM-5](https://huggingface.co/zai-org/GLM-5) | [THUDM / zai-org GitHub](https://github.com/zai-org)
* **Access & License:** Model weights **MIT** (`zai-org/GLM-5`; verify SPDX per later release checkpoint such as GLM-5.2/5.3); hosted Z.ai API **Commercial**
* **Language / Stack:** Sparse-attention Mixture-of-Experts (`~744B-750B` total / `40B` active parameters), DeepSeek Sparse Attention (`DSA`), OpenAI/Anthropic-compatible API endpoints, and community ACP adapters
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zhipu GLM-5 Harnesses**
<!-- srx:research:start -->
* **Verified Snapshot:** model `zai-org/GLM-5` (~744B/40B active MoE, `MIT` weights, 200k-1M ctx variants) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Consumed through OpenAI/Anthropic-compatible CLI harnesses and community ACP adapters. |
| **TUI** | Indirect | Accessible via terminal coding agents (`OpenCode`, `srx-agent`) targeting Z.ai APIs or local servers. |
| **Desktop GUI** | None | Foundation model family and API rather than a standalone desktop ADE. |
| **IDE** | Indirect | Wired into IDE extensions via compatible chat/tool endpoints and ACP. |
| **Web** | Partial | Hosted chat and developer API console available on `z.ai`. |
| **Mobile** | None | API access only. |
| **Tablet** | None | API access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sparse MoE scaling (`GLM-5` -> `GLM-5.2/5.3`):** Base GLM-5 pairs `~744B` total / `40B` active parameters with `DeepSeek Sparse Attention (DSA)` and a `200k` context window; GLM-5.2+ variants extend to a `1,000,000`-token (`1M`) context window with `IndexShare` sparse indexer reuse.
* **Speculative decoding hooks:** Multi-Token Prediction (`MTP`) layers accelerate token generation during serving.
* **Training infrastructure note:** Trained on `~23T-30T+` tokens using asynchronous RL (`slime`), including domestic accelerator stacks (Huawei Ascend / MindSpore) alongside standard serving pipelines.
* **Checkpoint license check:** Verify each specific Hugging Face checkpoint (`GLM-5`, `5.2`, `5.3`) carries `MIT` before automated inclusion in non-Cargo SBOM inventories.

---

## Core Concepts and Technical Mechanisms

* **Long-horizon agentic MoE:** Targets multi-step systems engineering, tool calling, terminal navigation, and long-horizon reasoning tasks at open-weight `MIT` terms.
* **DeepSeek Sparse Attention + `IndexShare`:** Reuses sparse attention indexers across layers to slash per-token FLOPs at long `200k-1M` context lengths.
* **Standard wire compatibility:** Serves through drop-in OpenAI-compatible and Anthropic-compatible inference endpoints (local vLLM/SGLang or remote Z.ai APIs).
* **Asynchronous RL post-training (`slime`):** Improves reliability on long tool-call chains and iterative software verification loops.

```mermaid
flowchart LR
    Agent["srx-agent / ACP Adapter"] --> Router["srx-llm (OpenAI / Anthropic Compat)"]
    Router --> Local["Self-Hosted Cluster (vLLM / SGLang, MIT Weights)"]
    Router --> Api["Hosted Z.ai Commercial API"]
    Local --> Moe["GLM-5 MoE (~744B Total / 40B Active, DSA)"]
    Api --> Moe
```

---

## Empirical Metrics and Benchmarks

* **Parameter footprint:** `~744B` total / `40B` active parameters (base `GLM-5`); `~750B` total / `40B` active on `GLM-5.2/5.3` variants with `200k` to `1M` context windows.
* **Benchmark positioning:** Official Z.ai releases report competitive open-weight scores on `FrontierSWE`, `PostTrainBench`, `Terminal-Bench`, and `Vending Bench 2` (`Unmeasured` independently inside Sharbh CI).
* **Laptop hardware limit:** Even aggressively quantized `~744B`-class weights far exceed `16-32 GB` developer laptops, making remote self-hosting or API routing mandatory for typical solo hardware.

---

## Security Posture, CVEs, and User Pain Points

* **Per-checkpoint license verification:** Although `GLM-5` weights ship under `MIT`, bundled harness scripts, quantizations, and commercial API terms vary and require explicit SBOM checks per release.
* **Massive serving footprint:** Local self-hosting demands multi-GPU server nodes beyond normal workstation VRAM budgets.
* **Hosted API data egress:** Commercial Z.ai cloud APIs route prompts and repository code outside the local host; regional data-residency policies apply to enterprise buyers.
* **Prompt-injection surface:** Long `1M`-token agentic contexts amplify indirect prompt-injection risk unless paired with deterministic `TrustRank` tracking.

---

## Architectural Trade-offs and Limitations

* **Not laptop-local:** Cannot run natively inside Sharbh's offline single-laptop `mistral.rs` profile without smaller distilled models.
* **External serving stack:** Self-hosting requires cluster-scale Python/CUDA serving infrastructure outside Sharbh's pure-Rust binary.
* **Model-vendor independence required:** Agent harness logic must never assume one model family's tool-call formatting quirks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` open weights for a frontier-scale tool-calling and reasoning MoE model.
* Standard OpenAI/Anthropic-compatible wire APIs and `IndexShare` sparse attention for `200k-1M` contexts.

### How Sharbh Outperforms or Uses It

* **Optional model/adapter `Interop` only:** Consumes GLM-5 endpoints through `srx-llm` (with explicit Resource Lease Broker budgeting for any local quantized derivatives) or optional external ACP adapters behind `AgentPolicyGate` (`ADR-0001`, `ADR-0005`, `FF-LLM-001`).
* **Non-Cargo SBOM license gating:** Tracks downloaded model-weight SPDX tags explicitly under Sharbh Section 17.2 SBOM verification while keeping `srx-agent` completely model-agnostic (`ADR-0002`, `ADR-0006`).
* **Fail-closed egress + `TrustRank`:** Keeps API keys sealed inside the `srx-sandbox` host proxy and tags untrusted tool outputs across long `1M`-token contexts (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never couple agent orchestration, sandbox policies, or tool schemas to one model family or hosted API.
* Never ingest unverified model checkpoints into automated pipelines without recording SPDX metadata.
* Never assume `744B`-parameter weights fit on a standard developer laptop without smaller local fallback models.

---

## Primary Sources

* [Z.ai Official Site & Blog](https://z.ai)
* [zai-org/GLM-5 on Hugging Face (`MIT`)](https://huggingface.co/zai-org/GLM-5)
* [zai-org GitHub Organization](https://github.com/zai-org)

---

## Cross-References

* [OpenRouter Dossier](../openrouter/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
