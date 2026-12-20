# Axolotl (`axolotl-ai-cloud/axolotl`)

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [axolotl-ai-cloud/axolotl](https://github.com/axolotl-ai-cloud/axolotl) | [Axolotl Docs](https://docs.axolotl.ai)
* **Access & License:** Open-source, **`Apache-2.0`** (`axolotl-ai-cloud/axolotl`)
* **Language / Stack:** **Python / PyTorch**, declarative YAML configs; integrates Hugging Face Transformers, `FlashAttention`, `Triton`, `Liger Kernel`, `DeepSpeed`, `FSDP`, LoRA/QLoRA, and `GRPO`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Axolotl**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `axolotl-ai-cloud/axolotl` | SPDX `Apache-2.0` | release `v0.22.0` | stars `12,804` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `axolotl train config.yml`, `preprocess`, and `merge-lora` drive reproducible training runs. |
| **TUI** | None | Rich terminal progress logs only. |
| **Desktop GUI** | None | Headless GPU/cluster training toolchain. |
| **IDE** | Indirect | YAML configs and custom reward functions edited in standard IDEs. |
| **Web** | None | Optional experiment tracking exports to W&B / MLflow / Opik. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Declarative YAML pipeline (`v0.22.0`):** Single YAML manifest pins base model, dataset mixture, chat template, sequence packing, LoRA/QLoRA ranks, and distributed backend (`FSDP` / `DeepSpeed`).
* **GRPO + LoRA RL support:** Supports Group Relative Policy Optimization (`GRPO`) with verifiable code/math reward functions alongside SFT, DPO, and ORPO post-training.
* **Kernel acceleration stack:** Auto-wires `FlashAttention-2/3`, `Triton`, `Liger Kernel`, and sample packing to cut VRAM and idle GPU padding.
* **Optional GGUF/safetensors handoff:** Exported merged weights feed directly into Sharbh's `srx-llm` (`mistral.rs` `ISQ`) inference router.

---

## Core Concepts and Technical Mechanisms

* **Multi-GPU scalable fine-tuning:** Bridges single-GPU QLoRA experiments cleanly up to multi-node `FSDP`/`DeepSpeed` training clusters without rewriting PyTorch loops.
* **Verifiable-reward RL (`GRPO`):** Eliminates separate heavy critic models by scoring groups of completions directly against deterministic unit tests or compilers.
* **Broad architecture coverage:** Tracks newly released open-weight model families rapidly under one unified `Apache-2.0` YAML interface.

```mermaid
flowchart LR
    Data["Redacted Local Training Data + YAML"] --> Ax["Axolotl CLI (Python / PyTorch, v0.22.0)"]
    Ax --> Mode["SFT / LoRA / QLoRA / DPO / GRPO"]
    Mode --> Accel["FSDP / DeepSpeed + FlashAttn + Liger"]
    Accel --> Out["Merged Safetensors / GGUF Weights"]
    Out --> Srx["srx-llm (mistral.rs Offline Inference)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `12,804` GitHub stars (`axolotl-ai-cloud/axolotl`, release `v0.22.0`, pushed `2026-12-18`).
* **Training VRAM / speed vs. Unsloth:** Axolotl excels on multi-GPU `FSDP`/`DeepSpeed` scaling; Unsloth's custom Triton kernels often run faster on single consumer GPUs (`Unmeasured` head-to-head inside Sharbh CI).
* **CPU/RAM/disk requirement:** Requires multi-GB Python/CUDA environments and GPU VRAM completely outside `srxd` (`<50 MB` idle RSS).

---

## Security Posture, CVEs, and User Pain Points

* **Training-data secret/PII memorization:** Fine-tuning on unredacted agent transcripts bakes API keys, emails, or proprietary tokens permanently into model weights!
* **Python/PyTorch supply-chain & `pickle` risks:** Loading untrusted checkpoints (`*.bin` pickle vs. `safetensors`) executes arbitrary host code during deserialization.
* **Heavy CUDA dependency drift:** Coordinating PyTorch, Triton, FlashAttention, and CUDA wheel versions remains fragile on developer laptops.
* **Untrusted custom reward code (`GRPO`):** Running LLM-generated completions inside unsandboxed reward functions creates immediate RCE exposure.

---

## Architectural Trade-offs and Limitations

* **External Python/CUDA stack:** Never embedded inside Sharbh's pure-Rust `MIT` desktop or CLI binaries.
* **NVIDIA Linux bias:** Multi-GPU FSDP/FlashAttention pipelines assume Linux CUDA nodes rather than Apple Silicon laptops.
* **Weight provenance burden:** Fine-tuned checkpoints require explicit SPDX license tracking under Section 17.2 non-Cargo SBOM checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reproducible `Apache-2.0` YAML manifests unifying SFT, LoRA/QLoRA, DPO, and `GRPO` from single GPUs up to multi-node `FSDP`/`DeepSpeed` clusters.
* Clean `safetensors` output compatible with local `mistral.rs` serving.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only (`srx-cluster`):** Runs user-triggered Axolotl training jobs exclusively on isolated GPU hosts or containers — zero Python/PyTorch enters `srxd` (`ADR-0001`, `ADR-0006`, `FF-TRN-001`).
* **Strict redaction & `safetensors` gates:** Scrubs secrets/PII before dataset export, forbids legacy pickle checkpoints, and sandboxes `GRPO` reward evaluators inside `srx-sandbox` (`ADR-0004`, `ADR-0007`).
* **Seamless `srx-llm` handoff:** Registers resulting verified `safetensors`/`GGUF` weights directly in `mistral.rs` (`ISQ`) with non-Cargo SBOM license tags (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed Python, PyTorch, or CUDA training stacks inside Sharbh's core `MIT` runtime.
* Never train on unredacted agent transcripts or untrusted `pickle` weights.
* Never execute `GRPO` completion-scoring code outside OS sandboxing.

---

## Primary Sources

* [axolotl-ai-cloud/axolotl Repository (`Apache-2.0`)](https://github.com/axolotl-ai-cloud/axolotl)
* [Axolotl Documentation](https://docs.axolotl.ai)
* [Unsloth Dossier](../unsloth/README.md)

---

## Cross-References

* [Unsloth Dossier](../unsloth/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
