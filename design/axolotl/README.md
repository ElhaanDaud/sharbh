# Axolotl

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [axolotl-ai-cloud/axolotl](https://github.com/axolotl-ai-cloud/axolotl)
* **Access & License:** **Apache-2.0** (`axolotl-ai-cloud/axolotl`)
* **Language / Stack:** Python, PyTorch, declarative YAML config; integrates Hugging Face Transformers, FlashAttention, Triton, Liger Kernel, DeepSpeed, and FSDP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Axolotl**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `axolotl-ai-cloud/axolotl` | SPDX `Apache-2.0` | release `v0.22.0` | stars `12,804` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Axolotl (`axolotl-ai-cloud/axolotl`) is an **Apache-2.0** declarative post-training runner driven by versionable **YAML configuration files** rather than custom training scripts. Across dense, Mixture-of-Experts (MoE), and multimodal architectures, it unifies:

* **Fine-tuning & adaptation:** SFT, continual pre-training, LoRA, and QLoRA.
* **Preference & RL post-training:** DPO, KTO, ORPO, SimPO, sync/async **GRPO**, and outcome/process reward modeling.
* **Multi-GPU scaling:** Built-in DeepSpeed and FSDP integration alongside FlashAttention, Triton, and Liger Kernel optimizations.

---

## Architectural Trade-offs & Limitations

* **Linux GPU cluster focus:** Primarily targets **Linux NVIDIA/AMD GPU hosts**. On macOS Apple Silicon (MPS), `bitsandbytes` 4/8-bit QLoRA loading and native FlashAttention hit hardware incompatibilities requiring fallback attention (`sdpa`; note: spelling `spd_attention` appeared in one search source and is unverified).
* **Heavy Python/PyTorch stack:** DeepSpeed, FSDP, Triton, and FlashAttention wheels are large, version-sensitive, and incompatible with embedding directly in a native Rust ADE binary.
* **Trace privacy & hygiene:** Requires deterministic sanitization of exported coding-agent transcripts before committing YAML training jobs or dataset manifests.
* **Licensing & supply-chain posture:** Single clean **Apache-2.0** license (avoiding Unsloth's `AGPL-3.0` Studio/CLI split).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, single **Apache-2.0** license across the full CLI/library surface with no `AGPL-3.0` UI/CLI trap.
* Declarative YAML configs make SFT/DPO/KTO/ORPO/GRPO experiments reproducible, diffable, and easy to generate programmatically from curated JSONL traces.
* Mature multi-GPU scaling (DeepSpeed, FSDP, Liger Kernel) for teams training larger coding adapters on Linux GPU workstations or clusters.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked strictly as an offline external Linux GPU worker consuming Sharbh-generated YAML configs and secret-scrubbed JSONL trace datasets—zero Python training dependencies inside Sharbh's Rust core.
* **Reproducible trace-to-config pipeline:** Sharbh exports accepted diffs, compiler/test outcomes (`VerificationEnvelope` pass/fail signals for DPO/GRPO rewards), and pinned base-model hashes into declarative YAML manifests tracked alongside evaluation baselines.
* **Local GPU lease & remote offload:** Coordinates either with `srx-kernel`'s Resource Lease Broker on local Linux GPU machines or hands jobs off through `srx-cluster` to user-owned GPU hosts—never touching third-party cloud training APIs unless explicitly opted in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding PyTorch/DeepSpeed/FlashAttention wheels inside Sharbh's desktop/daemon installer.
* Pretending Linux CUDA/FlashAttention YAML configs work unmodified on Apple Silicon macOS MPS.
* Running un-audited training jobs over raw workspace transcripts containing credentials.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
