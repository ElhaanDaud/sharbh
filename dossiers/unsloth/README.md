# Unsloth (`unslothai/unsloth`)

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [unslothai/unsloth](https://github.com/unslothai/unsloth) | [Unsloth Docs](https://docs.unsloth.ai)
* **Access & License:** **Dual-licensed repository trap:** Core library paths (`unsloth/*`, `tests/*`, `scripts/*`) are **`Apache-2.0`**; **Unsloth Studio / Desktop UI / CLI (`studio/*`, `unsloth_cli/*`) are `AGPL-3.0`** (separate commercial Studio terms unverified; model weights carry individual upstream licenses)
* **Language / Stack:** **Python / PyTorch**, custom **Triton / CUDA** fused kernels on NVIDIA Linux; macOS workflows via Studio/MLX/GGUF (community `unsloth-mlx` wrapper renamed to `mlx-tune`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unsloth** (`unslothai/unsloth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `unslothai/unsloth` | SPDX `Apache-2.0` | release `v0.1.939-beta` | stars `84,738` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `unsloth_cli/*` carries **`AGPL-3.0`**; `Apache-2.0` core exposes Python library APIs only. |
| **TUI** | None | Training progress logs only. |
| **Desktop GUI** | Partial | Unsloth Desktop / Studio (`studio/*`) carries **`AGPL-3.0`** (excluded from Sharbh bundling). |
| **IDE** | Indirect | Jupyter/Python scripts edited inside standard IDEs. |
| **Web** | Partial | Local web Studio UI (`AGPL-3.0`). |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Critical dual-license split:** GitHub API reports repository SPDX as `Apache-2.0`, hiding the fact that `studio/*` and `unsloth_cli/*` are **`AGPL-3.0`** — Sharbh must never bundle or copy those paths!
* **Fused Triton/CUDA kernel speedups:** Manually derived backward passes cut memory spikes and speed up single-GPU LoRA/QLoRA and `GRPO` fine-tuning (`2-5x` faster / `60-80%` less VRAM claims).
* **Single-GPU `GRPO` + QLoRA:** Lets developers turn compact open-weight base models into reasoning/thinking models on consumer GPUs (for example RTX 4090) without A100 clusters.
* **Direct GGUF export:** Quantizes and exports trained adapters straight to `GGUF`/`safetensors` compatible with `mistral.rs` (`srx-llm`).

---

## Core Concepts and Technical Mechanisms

* **Custom fused autograd kernels:** Rewrites transformer attention, RoPE, MLP, and cross-entropy backward kernels in Triton/CUDA to minimize activation memory allocations.
* **Zero-accuracy-loss quantization claims:** Targets exact math parity with full-precision QLoRA/LoRA backward updates rather than rough approximations.
* **Accessible consumer-GPU post-training:** Lowers the hardware bar for domain-adapting local coding/routing models (`Llama`, `Qwen`, `Phi`) privately.

```mermaid
flowchart LR
    Data["Redacted Local Dataset"] --> Core["unsloth/* Core (Apache-2.0, Python/Triton)"]
    Core --> Grpo["LoRA / QLoRA / GRPO (Single GPU)"]
    Grpo --> Out["Merged GGUF / Safetensors"]
    Out --> Srx["srx-llm (mistral.rs Local Serving)"]
    Studio["studio/* & unsloth_cli/* (AGPL-3.0)"] -. "Excluded!" .-> Core
```

---

## Empirical Metrics and Benchmarks

* **Adoption and velocity:** `84,738` GitHub stars (`unslothai/unsloth`, release `v0.1.939-beta`, pushed `2026-12-20`).
* **Speed/VRAM efficiency claims:** Vendor benchmarks cite `2-5x` training speedup and `60-80%` VRAM reduction versus stock Hugging Face Transformers (`Unmeasured` independently inside Sharbh CI).
* **Multi-GPU scaling:** Stronger focus on single-GPU/modest hardware; multi-node `FSDP`/`DeepSpeed` pipelines often favor Axolotl (`Apache-2.0`).

---

## Security Posture, CVEs, and User Pain Points

* **Hidden `AGPL-3.0` subdirectory trap:** Automated SPDX scanners checking only repo-root `Apache-2.0` miss `AGPL-3.0` obligations inside `studio/*` and `unsloth_cli/*`.
* **Training-data secret leakage:** Fine-tuning on unredacted local transcripts embeds private keys and code snippets permanently into output weights.
* **Untrusted checkpoint deserialization:** Stick strictly to `safetensors`/`GGUF`, avoiding legacy Python `pickle` model files.
* **NVIDIA/Python stack weight:** Multi-GB PyTorch/Triton/CUDA dependencies sit completely outside Sharbh's `MIT` pure-Rust daemon.

---

## Architectural Trade-offs and Limitations

* **External Python/CUDA requirement:** Never embedded inside `srxd` or desktop installers.
* **Rapid beta versioning (`v0.1.939-beta`):** High release frequency demands strict lockfile pinning for reproducible runs.
* **macOS core split uncertainty:** Official Unsloth Core macOS MPS-vs-MLX internals remain partially unverified; community wrapper renamed to `mlx-tune`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Best-in-class single-GPU VRAM savings and fast `GRPO` + `QLoRA` customization exporting directly to `GGUF`/`safetensors`.
* `Apache-2.0` core library paths allow clean optional out-of-process `Interop`.

### How Sharbh Outperforms or Uses It

* **Core-only `Interop` boundary (`srx-cluster`):** Permits optional user-invoked `unsloth/*` (`Apache-2.0`) scripts on isolated GPU hosts while **explicitly excluding `AGPL-3.0` `studio/*` and `unsloth_cli/*`** (`ADR-0001`, `ADR-0006`, `FF-TRN-001`).
* **Redaction + `safetensors` + sandbox gates:** Scrubs secrets/PII before dataset creation and runs `GRPO` reward checks strictly inside `srx-sandbox` (`ADR-0004`, `ADR-0007`).
* **Seamless `mistral.rs` serving:** Imports exported `GGUF`/`safetensors` weights into `srx-llm` with explicit non-Cargo SBOM license tags (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on repo-root SPDX badges alone when subdirectories carry `AGPL-3.0`.
* Never bundle Python/PyTorch/Triton or `AGPL-3.0` Studio UIs inside Sharbh's `MIT` binary.
* Never fine-tune local models on unredacted agent logs or secrets.

---

## Primary Sources

* [unslothai/unsloth Repository (`Apache-2.0` core / `AGPL-3.0` Studio)](https://github.com/unslothai/unsloth)
* [Unsloth Official Documentation](https://docs.unsloth.ai)
* [Axolotl Dossier](../axolotl/README.md)

---

## Cross-References

* [Axolotl Dossier](../axolotl/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
