# Axolotl (`axolotl-ai-cloud/axolotl`)

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [axolotl-ai-cloud/axolotl](https://github.com/axolotl-ai-cloud/axolotl) | [Axolotl Docs](https://docs.axolotl.ai)
* **Access & License:** Open-source, **`Apache-2.0`** (`axolotl-ai-cloud/axolotl`)
* **Language / Stack:** **Python / PyTorch**, declarative YAML configs; integrates Hugging Face Transformers, `FlashAttention`, `Triton`, `Liger Kernel`, `DeepSpeed`, `FSDP`, LoRA/QLoRA, and `GRPO`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Axolotl**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `axolotl-ai-cloud/axolotl` | SPDX `Apache-2.0` | release `v0.22.0` | stars `12,809` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `axolotl train config.yml`, `preprocess`, and `merge-lora` drive reproducible training runs. |
| **TUI** | None | Rich terminal progress logs only. |
| **Desktop GUI** | None | Headless GPU/cluster training toolchain. |
| **IDE** | Partial | YAML configs and custom reward functions edited in standard IDEs. |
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

## Core Concepts & Technical Mechanisms

Axolotl (`axolotl-ai-cloud/axolotl`, `v0.22.0`) is an `Apache-2.0` `Python`/`PyTorch` fine-tuning toolchain driving `SFT`, `LoRA`/`QLoRA`, `DPO`, `ORPO`, and `GRPO` training from declarative `YAML` manifests up to multi-node `FSDP`/`DeepSpeed` clusters.

* **Declarative `YAML` manifests:** Pins base model, dataset mixture, chat template, sequence packing, `LoRA`/`QLoRA` ranks, and distributed backend in one file.
* **Multi-GPU scalable fine-tuning:** Bridges single-GPU `QLoRA` experiments cleanly up to multi-node `FSDP` and `DeepSpeed` clusters without rewriting `PyTorch` loops.
* **Verifiable-reward `RL` (`GRPO`):** Eliminates separate critic models by scoring groups of completions directly against unit tests or compilers.
* **`SFT` / `DPO` / `ORPO` coverage:** Unifies supervised fine-tuning and preference optimization pipelines under one `axolotl train` `CLI`.
* **Kernel acceleration stack:** Auto-wires `FlashAttention-2/3`, `Triton`, `Liger Kernel`, and sample packing to cut `VRAM` and idle `GPU` padding.
* **Broad architecture coverage:** Tracks newly released open-weight model families rapidly under one `Apache-2.0` interface.
* **`safetensors` / `GGUF` export:** Outputs merged weights via `merge-lora` feeding straight into `srx-llm` (`mistral.rs` `ISQ`) offline serving.
* **Experiment tracker hooks:** Exports metrics optionally to `W&B`, `MLflow`, or `Opik` without locking local training runs.
* **Linux `CUDA` cluster orientation:** Optimized for `NVIDIA` `Linux` nodes rather than `Apple Silicon` laptops.
* **Out-of-process `srx-cluster` boundary:** Runs strictly on isolated `GPU` hosts or containers — zero `Python`/`PyTorch` enters `srxd`.

```mermaid
flowchart LR
    Data["Redacted Local Training Data + YAML"] --> Ax["Axolotl CLI (Python / PyTorch, v0.22.0)"]
    Ax --> Mode["SFT / LoRA / QLoRA / DPO / GRPO"]
    Mode --> Accel["FSDP / DeepSpeed + FlashAttn + Liger"]
    Accel --> Out["Merged Safetensors / GGUF Weights"]
    Out --> Srx["srx-llm (mistral.rs Offline Inference)"]
```

---

## Release Notes and Feature Evolution

* **`v0.22.0` (`12,804` stars, pushed `2026-12-18`):** Active `Apache-2.0` release unifying `SFT`, `LoRA`/`QLoRA`, `DPO`, `ORPO`, and `GRPO` with `FlashAttention-2/3`, `Triton`, `Liger Kernel`, `FSDP`, and `DeepSpeed`.
* **Inference handoff alignment:** Clean `safetensors`/`GGUF` exports integrate smoothly with `mistral.rs` `ISQ` in `srx-llm`.
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional out-of-process **`Interop`** via `srx-cluster` on isolated `GPU` hosts.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `axolotl train config.yml` | CLI | Reproducible `YAML`-driven training run | Dispatched via `srx-cluster` `Interop` |
| `axolotl preprocess` | Data prep | Tokenizes & packs dataset mixtures | Require `srx-redact` pre-export |
| `axolotl merge-lora` | Export | Merges adapter into `safetensors` | Non-Cargo SBOM + `srx-llm` import |
| `FSDP` / `DeepSpeed` | Distributed | Multi-GPU / multi-node scaling | Isolated `Linux` `CUDA` nodes |
| `GRPO` reward funcs | RL | Scores completions against tests | Sandboxed inside `srx-sandbox` |

---

## Developer Workflow Analysis

1. **Redact dataset:** Sharbh scrubs secrets and `PII` via `srx-redact` before exporting local training JSONL.
2. **Launch isolated job:** `srx-cluster` dispatches `axolotl train config.yml` on an isolated `Linux` `CUDA` host/container — zero `Python`/`PyTorch` enters `srxd`.
3. **Sandbox RL rewards:** Any `GRPO` reward verifier runs inside `srx-sandbox` so untrusted completions cannot hit the host OS.
4. **Serve merged weights:** `axolotl merge-lora` emits verified `safetensors`/`GGUF` registered in `srx-llm` (`mistral.rs`) with non-Cargo SBOM license tags.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `12,804` GitHub stars (`axolotl-ai-cloud/axolotl`, release `v0.22.0`, pushed `2026-12-18`).
* **Training VRAM / speed vs. Unsloth:** Axolotl excels on multi-GPU `FSDP`/`DeepSpeed` scaling; Unsloth's custom Triton kernels often run faster on single consumer GPUs (`Unmeasured` head-to-head inside Sharbh CI).
* **CPU/RAM/disk requirement:** Requires multi-GB Python/CUDA environments and GPU VRAM completely outside `srxd` (`<50 MB` idle RSS).

---

## Security Posture, CVEs, and User Pain Points

* **Training-data secret/`PII` memorization (pain point):** Fine-tuning on unredacted agent transcripts bakes API keys, emails, or proprietary tokens permanently into model weights.
* **`Python`/`PyTorch` supply-chain & `pickle` risks:** Loading untrusted checkpoints (`*.bin` `pickle` vs. `safetensors`) executes arbitrary host code during deserialization.
* **Heavy `CUDA` dependency drift (pain point):** Coordinating `PyTorch`, `Triton`, `FlashAttention`, and `CUDA` wheel versions remains fragile on developer laptops.
* **Untrusted custom reward code (`GRPO`):** Running LLM-generated completions inside unsandboxed reward functions creates immediate RCE exposure.
* **CVEs and advisories:** Inherits `Python`/`PyTorch`/`pickle` ecosystem advisories; enforce `safetensors`-only checkpoints and pinned containers.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Reproducible `Apache-2.0` `YAML` manifests (`12,804` stars, `v0.22.0`); scales from single GPU to multi-node `FSDP`/`DeepSpeed`; `GRPO` + `FlashAttention`/`Liger`. |
| **Weaknesses** | Heavy multi-GB `Python`/`PyTorch`/`CUDA` stack; `NVIDIA` `Linux` bias; `CUDA`/wheel drift; `pickle` and `GRPO` RCE hazards if unguarded. |
| **Opportunities** | Orchestrating redacted `srx-cluster` training jobs feeding `safetensors`/`GGUF` straight into offline `srx-llm` (`mistral.rs` `ISQ`). |
| **Threats** | Permanent secret memorization from unredacted transcripts and host RCE from `pickle` weights or unsandboxed `GRPO` reward scripts. |

### Strategic Takeaways

* **SO:** Dispatch optional Axolotl runs solely on isolated `srx-cluster` `GPU` hosts exporting `safetensors`/`GGUF` to `srx-llm` (`FF-TRN-001`).
* **WO:** Scrub secrets/`PII` via `srx-redact` before export and forbid legacy `pickle` (`*.bin`) checkpoints.
* **ST:** Keep `Python`, `PyTorch`, and `CUDA` completely out of Sharbh's `MIT` desktop and CLI binaries (`ADR-0001`, `ADR-0006`).
* **WT:** Execute every `GRPO` completion-scoring reward function inside `srx-sandbox`.

---

## Competitive Positioning and TCO

| Dimension | `Axolotl` (`Apache-2.0` `Interop`) | `Unsloth` (`Core` `Interop`) | `Sharbh` (`srx-llm` + `srx-cluster`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `Apache-2.0` core / `AGPL` UI | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | Multi-GB `Python`/`CUDA` | Multi-GB `Python`/`Triton` | `<50 MB` local `srxd` | Zero laptop tax |
| **Offline / Air-Gap** | Local `GPU` cluster | Local single `GPU` | Full `AirgapLocal` inference | Local-first |
| **Scale Sweet Spot** | Multi-GPU `FSDP`/`DeepSpeed` | Single consumer `GPU` | Orchestrates either | Clean handoff |
| **Sharbh Status** | Optional `Interop` | Optional core `Interop` | Built-in `srx-llm` serving | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ML Engineer** | Fine-tune coding models on clusters. | `CUDA` dependency & `YAML` churn. | Low; standard `safetensors`/`GGUF`. | `srx-cluster` + `mistral.rs` handoff. |
| **Security Lead** | Prevent secret memorization & RCE. | Unredacted logs / `pickle` / `GRPO`. | Zero; fail-closed export gates. | `srx-redact` + `srx-sandbox`. |
| **Solo Laptop Dev** | Serve custom weights offline. | No `CUDA` cluster locally. | Zero; import merged `GGUF`. | Local `srx-llm` (`ISQ`). |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered base model mimics official repo. | Pinned `YAML` model IDs. | Verify digests in non-Cargo SBOM. |
| **Tampering** | Poisoned `pickle` checkpoint runs code. | Prefer `safetensors`. | Reject `*.bin` `pickle` strictly. |
| **Repudiation** | Disputed training dataset / license origin. | `YAML` config in Git. | Record dataset + weight SPDX in SBOM. |
| **Information Disclosure** | Unredacted transcripts bake keys in weights. | Manual dataset cleaning. | Mandatory `srx-redact` before export. |
| **Denial of Service** | Infinite `GRPO` test hangs `GPU` cluster. | Job timeouts. | `srx-sandbox` CPU/wall-clock caps. |
| **Elevation of Privilege** | LLM completion escapes `GRPO` reward script. | Container isolation. | Strict `srx-sandbox` isolation. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Secrets memorized in fine-tuned weights** | Critical | High | Permanent credential leak | `srx-redact` audit | Discard weights; rotate keys; re-train. |
| **Arbitrary RCE via `pickle` checkpoint** | Critical | Medium | Compromised `GPU` host | Format check | Allow `safetensors`/`GGUF` only. |
| **Untrusted `GRPO` reward code escape** | Critical | Medium | `GPU` node takeover | Sandbox audit | Run reward code inside `srx-sandbox`. |
| **`CUDA`/`Triton`/`PyTorch` wheel conflict** | Medium | High | Broken training build | Import error | Run in pinned container images. |
| **Missing SPDX tag on base/output weight** | High | Medium | Redistribution risk | SBOM check | Enforce Section 17.2 non-Cargo SBOM. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineers and post-training platform teams who run `SFT`, `LoRA`/`QLoRA`, `DPO`, `ORPO`, and `GRPO` fine-tuning across single GPUs and multi-node `CUDA` clusters. |
| **Positioning & Messaging** | Markets declarative `Apache-2.0` YAML pipelines that track new open-weight architectures quickly and scale from single GPUs to `FSDP` and `DeepSpeed` clusters. |
| **Distribution & Acquisition Channels** | Spreads via `axolotl-ai-cloud/axolotl` (`12,809` stars, `v0.22.0`), `docs.axolotl.ai`, container registries, and Hugging Face / `W&B` / `MLflow` / `Opik` ecosystem links. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source toolchain; managed cloud or enterprise training revenue via `axolotl-ai-cloud` remains `Undisclosed` (`Unmeasured` vs Unsloth inside Sharbh CI). |
| **Sales Motion & Adoption Loop** | Config-first ML adoption: teams pick a model YAML, wire `FlashAttention`/`Triton`/`Liger Kernel`, train on Linux `NVIDIA` nodes, and run `axolotl merge-lora` to export weights. |
| **Ecosystem, Partnerships & Moats** | Broad model-family support, `GRPO` verifiable-reward RL, native `FSDP`/`DeepSpeed` scale, and clean `safetensors`/`GGUF` exports into inference engines. |
| **Retention, Expansion & Risks** | Heavy multi-GB `Python`/`PyTorch`/`CUDA` wheel drift frustrates local installs; unredacted training transcripts risk secret memorization; `pickle` and `GRPO` rewards pose RCE hazards. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run `Axolotl` strictly as out-of-process `Interop` via `srx-cluster` on isolated Linux `CUDA` nodes (`FF-TRN-001`, `ADR-0001`, `ADR-0006`) so zero Python or PyTorch enters `<50 MB` `srxd`.
* **Zero-lock-in land-and-expand path:** Scrub datasets with `srx-redact` before export, run `GRPO` reward verifiers inside `srx-sandbox`, reject `*.bin` `pickle` files, and serve merged `safetensors`/`GGUF` offline via `srx-llm` (`mistral.rs` `ISQ`, `ADR-0004`, `ADR-0007`).
* **Boundary messaging:** Keep training optional and cluster-isolated while solo laptop developers import verified `GGUF` outputs directly into local `AirgapLocal` inference (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reproducible `Apache-2.0` YAML manifests unifying SFT, LoRA/QLoRA, DPO, and `GRPO` from single GPUs up to multi-node `FSDP`/`DeepSpeed` clusters.
* Clean `safetensors` output compatible with local `mistral.rs` serving.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only (`srx-cluster`):** Runs user-triggered Axolotl training jobs exclusively on isolated GPU hosts or containers — zero Python/PyTorch enters `srxd` (`ADR-0001`, `ADR-0006`, `FF-TRN-001`).
* **Strict redaction & `safetensors` gates:** Scrubs secrets/PII before dataset export, forbids legacy pickle checkpoints, and sandboxes `GRPO` reward evaluators inside `srx-sandbox` (`ADR-0004`, `ADR-0007`).
* **Direct `srx-llm` handoff:** Registers resulting verified `safetensors`/`GGUF` weights directly in `mistral.rs` (`ISQ`) with non-Cargo SBOM license tags (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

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
