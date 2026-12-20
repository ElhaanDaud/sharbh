# Unsloth

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [unslothai/unsloth](https://github.com/unslothai/unsloth)
* **Access & License:** **Dual-licensed repository trap:** Core library paths (`unsloth/*`, `tests/*`, `scripts/*`) are **Apache-2.0**; **Unsloth Studio / Desktop UI / CLI (`studio/*`, `unsloth_cli/*`) are `AGPL-3.0`** *(separate commercial licensing terms for Studio unverified)*; individual model weights carry separate licenses
* **Language / Stack:** Python, PyTorch, Triton / CUDA kernels on NVIDIA Linux; macOS workflows via Unsloth Desktop/Studio and MLX/GGUF *(community `unsloth-mlx` wrapper renamed to `mlx-tune` on PyPI; internal split of official Unsloth Core on macOS MPS vs MLX unverified)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unsloth** (`unslothai/unsloth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `unslothai/unsloth` | SPDX `Apache-2.0` | release `v0.1.939-beta` | stars `84,738` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Unsloth (`unslothai/unsloth`) accelerates local model fine-tuning and trace-to-adapter distillation by patching PyTorch/Hugging Face model loaders and injecting custom Triton/CUDA kernels. It reduces VRAM consumption and wall-clock step time for:

* **LoRA and QLoRA (4-bit / 8-bit) fine-tuning.**
* **Supervised Fine-Tuning (SFT)** on curated coding transcripts and accepted edits.
* **GRPO / GSPO reinforcement learning** optimizing verifiable outcomes (e.g., passing test suites) without a separate critic model.
* **GGUF export** converting trained LoRA adapters straight back into quantized weights loadable by local `llama.cpp` engines.

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` Studio / UI / `unsloth_cli` trap:** While the core Python package (`unsloth/*`, `tests/*`, `scripts/*`) is **Apache-2.0**, the repository's **Studio, Desktop UI, and `unsloth_cli/*` paths are `AGPL-3.0`**. Invoking, bundling, or shipping `studio/*` or `unsloth_cli/*` introduces **AGPL-3.0 network-copyleft obligations** incompatible with Sharbh's `MIT` policy.
* **Python/PyTorch runtime weight:** Requires Python, PyTorch, and CUDA/Triton GPU stacks—completely outside Sharbh's native Rust ADE binary.
* **Primary platform skew:** Fastest kernel paths target **NVIDIA Linux GPUs**; macOS official MPS vs. MLX backend parity in the Apache-2.0 core remains unverified (community `unsloth-mlx` moved to `mlx-tune`).
* **Data-sanitization requirement:** Distilling accepted agent traces into adapter weights risks memorizing secrets, tokens, or proprietary snippets unless traces pass secret scrubbing before export.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0 core** (`unsloth/*`) cuts VRAM and step time for single-GPU LoRA, QLoRA, SFT, and GRPO/GSPO fine-tuning.
* Straightforward **GGUF export** closes the loop from curated agent traces back to local `llama.cpp` inference inside Sharbh.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked strictly as an offline, user-installed external Python subprocess targeting an **Apache-2.0 core entrypoint allowlist (`unsloth/*` modules only)**—never embedded in Sharbh's Rust runtime.
* **Startup `AGPL-3.0` blocklist:** Sharbh's distillation adapter explicitly **blocks and rejects `studio/*`, Desktop UI, and `unsloth_cli/*` entrypoints at startup** (verifying command target and installed module path before spawn) and never ships or wraps them.
* **Sanitized JSONL trace export & VRAM handoff:** Before launching a training run, Sharbh scrubs secrets/credentials from exported `EventBus` / `VerificationEnvelope` traces and acquires an exclusive GPU lease from `srx-kernel`'s Resource Lease Broker so training does not collide with active local coding LLMs or voice workers.
* **Fallback backends:** Teams preferring pure single-license stacks can select **`Axolotl` (`Apache-2.0`)** or **`TRL` (`Apache-2.0`)** through the same trace-export contract.

### Structural Weaknesses Sharbh Refuses to Inherit
* Touching, spawning, or bundling **`AGPL-3.0`** `studio/*`, Desktop UI, or `unsloth_cli/*` components.
* Embedding Python, PyTorch, or CUDA dependencies inside `srxd`.
* Feeding raw, unscrubbed editor transcripts containing API keys into fine-tuning datasets.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
