# Unsloth (`unslothai/unsloth`)

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [unslothai/unsloth](https://github.com/unslothai/unsloth) | [Unsloth Docs](https://docs.unsloth.ai)
* **Access & License:** **Dual-licensed repository trap:** Core library paths (`unsloth/*`, `tests/*`, `scripts/*`) are **`Apache-2.0`**; **Unsloth Studio / Desktop UI / CLI (`studio/*`, `unsloth_cli/*`) are `AGPL-3.0`** (separate commercial Studio terms unverified; model weights carry individual upstream licenses)
* **Language / Stack:** **Python / PyTorch**, custom **Triton / CUDA** fused kernels on NVIDIA Linux; macOS workflows via Studio/MLX/GGUF (community `unsloth-mlx` wrapper renamed to `mlx-tune`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unsloth** (`unslothai/unsloth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `unslothai/unsloth` | SPDX `Apache-2.0` | release `v0.1.939-beta` | stars `84,850` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `unsloth_cli/*` carries **`AGPL-3.0`**; `Apache-2.0` core exposes Python library APIs only. |
| **TUI** | None | Training progress logs only. |
| **Desktop GUI** | Partial | Unsloth Desktop / Studio (`studio/*`) carries **`AGPL-3.0`** (excluded from Sharbh bundling). |
| **IDE** | Partial | Jupyter/Python scripts edited inside standard IDEs. |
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

## Core Concepts & Technical Mechanisms

Unsloth (`unslothai/unsloth`, `v0.1.939-beta`) delivers fused `Triton`/`CUDA` autograd kernels for fast single-GPU `LoRA`, `QLoRA`, and `GRPO` post-training. While repo-root SPDX reports `Apache-2.0`, `studio/*` and `unsloth_cli/*` carry **`AGPL-3.0`**.

* **Custom fused autograd kernels:** Rewrites transformer attention, `RoPE`, `MLP`, and cross-entropy backward kernels in `Triton`/`CUDA` to cut activation allocations.
* **Zero-accuracy-loss quantization claims:** Targets exact math parity with full-precision `QLoRA`/`LoRA` backward updates.
* **Single-GPU `GRPO` + `QLoRA`:** Trains compact reasoning models (`Llama`, `Qwen`, `Phi`) on consumer `GPUs` (e.g., `RTX 4090`) without `A100` clusters.
* **Direct `GGUF` / `safetensors` export:** Quantizes merged adapters straight for local `mistral.rs` serving inside `srx-llm`.
* **Dual-license path split:** `unsloth/*`, `tests/*`, and `scripts/*` are `Apache-2.0`; `studio/*` and `unsloth_cli/*` are **`AGPL-3.0`** (excluded).
* **Community `macOS` rename:** `unsloth-mlx` community wrapper renamed to `mlx-tune` while official `MPS`-vs-`MLX` internals stay partially unverified.
* **Rapid beta cadence (`v0.1.939-beta`):** High release frequency (`84,738` stars) demands lockfile pinning for reproducible runs.
* **Single-GPU sweet spot:** Excels on consumer hardware; multi-node `FSDP`/`DeepSpeed` often favors `Axolotl` (`Apache-2.0`).
* **External `Python`/`CUDA` runtime:** Never embedded inside Sharbh's pure-Rust `MIT` desktop or `CLI` binaries.
* **Non-Cargo `SBOM` weight tracking:** Exported `GGUF`/`safetensors` checkpoints carry individual upstream model-weight licenses tracked under Section 17.2.

```mermaid
flowchart LR
    Data["Redacted Local Dataset"] --> Core["unsloth/* Core (Apache-2.0, Python/Triton)"]
    Core --> Grpo["LoRA / QLoRA / GRPO (Single GPU)"]
    Grpo --> Out["Merged GGUF / Safetensors"]
    Out --> Srx["srx-llm (mistral.rs Local Serving)"]
    Studio["studio/* & unsloth_cli/* (AGPL-3.0)"] -. "Excluded!" .-> Core
```

---

## Release Notes and Feature Evolution

* **`v0.1.939-beta` (`84,738` stars, pushed `2026-12-20`):** High-velocity beta adding single-GPU `GRPO`, fused `Triton`/`CUDA` kernels, and direct `GGUF`/`safetensors` export.
* **Subdirectory `AGPL-3.0` split:** `studio/*` and `unsloth_cli/*` carry strong network copyleft distinct from `Apache-2.0` `unsloth/*`.
* **Sharbh intake status (verified `2026-12-20`):** Core-only (`unsloth/*`) optional out-of-process **`Interop`** on isolated `GPU` hosts; `studio/*` and `unsloth_cli/*` strictly excluded.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Path | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `unsloth/*` (`Apache-2.0`) | Core lib | Fused `LoRA`/`QLoRA`/`GRPO` `Python` API | Optional `srx-cluster` `Interop` |
| `studio/*` / `unsloth_cli/*` | UI / CLI | **`AGPL-3.0`** network copyleft | Strictly excluded |
| `GGUF` / `safetensors` export | Output | Quantized weights for local serving | Imported to `srx-llm` (`mistral.rs`) |
| `mlx-tune` | Community | Renamed `unsloth-mlx` `macOS` wrapper | Optional separate evaluation |
| `srx-redact` pre-export | Privacy | Scrubs keys/`PII` from transcripts | Mandatory before training |

---

## Developer Workflow Analysis

1. **Redact dataset:** Sharbh scrubs secrets and `PII` via `srx-redact` before exporting training JSONL.
2. **Run core-only job:** Isolated `GPU` host executes `unsloth/*` (`Apache-2.0`) `Python` scripts — never `studio/*` or `unsloth_cli/*`.
3. **Sandbox `GRPO` rewards:** Completion-scoring reward functions run strictly inside `srx-sandbox`.
4. **Serve locally:** Exported `GGUF`/`safetensors` weights register inside `srx-llm` (`mistral.rs`) with explicit non-Cargo `SBOM` license tags.

---

## Empirical Metrics and Benchmarks

* **Adoption and velocity:** `84,738` GitHub stars (`unslothai/unsloth`, release `v0.1.939-beta`, pushed `2026-12-20`).
* **Speed/VRAM efficiency claims:** Vendor benchmarks cite `2-5x` training speedup and `60-80%` VRAM reduction versus stock Hugging Face Transformers (`Unmeasured` independently inside Sharbh CI).
* **Multi-GPU scaling:** Stronger focus on single-GPU/modest hardware; multi-node `FSDP`/`DeepSpeed` pipelines often favor Axolotl (`Apache-2.0`).

---

## Security Posture, CVEs, and User Pain Points

* **Hidden `AGPL-3.0` subdirectory trap (pain point):** Automated SPDX scanners checking only repo-root `Apache-2.0` miss `AGPL-3.0` obligations inside `studio/*` and `unsloth_cli/*`.
* **Training-data secret leakage (pain point):** Fine-tuning on unredacted local transcripts embeds private keys and code snippets permanently into output weights.
* **Untrusted checkpoint deserialization:** Stick strictly to `safetensors`/`GGUF`, avoiding legacy `Python` `pickle` model files.
* **NVIDIA/Python stack weight:** Multi-GB `PyTorch`/`Triton`/`CUDA` dependencies sit completely outside Sharbh's `MIT` pure-Rust daemon.
* **CVEs and advisories:** Inherits `Python`/`PyTorch`/`pickle` ecosystem advisories; enforce `safetensors`/`GGUF`-only checkpoints and pinned beta versions.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge adoption (`84,738` stars, `v0.1.939-beta`); single-GPU `2–5x` speed / `60–80%` `VRAM` claims; `GRPO` + direct `GGUF`/`safetensors` export; `Apache-2.0` core. |
| **Weaknesses** | Hidden `AGPL-3.0` trap in `studio/*` & `unsloth_cli/*`; rapid beta churn; multi-GB `Python`/`CUDA` stack; unverified `macOS` core internals. |
| **Opportunities** | Running redacted core-only `unsloth/*` jobs on isolated `srx-cluster` `GPU` nodes exporting `GGUF` directly to offline `srx-llm`. |
| **Threats** | Accidental `AGPL-3.0` contamination from `studio/*`/`unsloth_cli/*`, secret memorization in weights, and `GRPO` reward-script RCE. |

### Strategic Takeaways

* **SO:** Permit optional user-invoked `unsloth/*` (`Apache-2.0`) scripts on isolated `srx-cluster` `GPU` hosts exporting `GGUF`/`safetensors` to `srx-llm` (`FF-TRN-001`).
* **WO:** Scrub transcripts via `srx-redact` before training and enforce `safetensors`/`GGUF`-only checkpoints.
* **ST:** Explicitly exclude `AGPL-3.0` `studio/*` and `unsloth_cli/*` — never trust repo-root SPDX badges alone (`ADR-0001`, `ADR-0006`).
* **WT:** Pin `v0.1.939-beta` lockfiles and run `GRPO` reward evaluators strictly inside `srx-sandbox`.

---

## Competitive Positioning and TCO

| Dimension | `Unsloth` (`unsloth/*` Core) | `studio/*` & `unsloth_cli/*` | `Axolotl` (`Apache-2.0`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (core paths) | **`AGPL-3.0`** (excluded) | `Apache-2.0` | Zero `AGPL-3.0` |
| **Idle Footprint** | Multi-GB `Python`/`Triton` | `AGPL` web/desktop UI | Multi-GB `Python`/`CUDA` | `<50 MB` `srxd` |
| **Offline / Air-Gap** | Local single `GPU` | Excluded | Local `GPU` cluster | Local serving |
| **Scale Sweet Spot** | Single consumer `GPU` | N/A | Multi-node `FSDP` | Clean handoff |
| **Sharbh Status** | Optional core `Interop` | Strictly excluded | Optional `Interop` | `srx-llm` host |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Indie GPU Developer** | Fine-tune coding models on `4090`. | High `VRAM` in stock `Transformers`. | Low; standard `GGUF`/`safetensors`. | `srx-cluster` -> `mistral.rs`. |
| **Compliance Officer** | Catch hidden `AGPL-3.0` subdirs. | Root SPDX hides `studio/*`. | Zero; path-level audit rule. | Exclude `studio/*`/`unsloth_cli/*`. |
| **Security Engineer** | Prevent secret-baked model weights. | Unredacted logs leak keys. | Zero; fail-closed export gate. | `srx-redact` + `srx-sandbox`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered base checkpoint spoofs official model. | Pinned model refs. | Verify digests in non-Cargo SBOM. |
| **Tampering** | Root SPDX scan misses `AGPL-3.0` subdir. | Explicit path policy. | Enforce path-level license checks. |
| **Repudiation** | Disputed training provenance / weight license. | Script config in Git. | Record dataset + SPDX in SBOM. |
| **Information Disclosure** | Unredacted logs bake keys into `GGUF`. | Manual scrubbing. | Mandatory `srx-redact` pre-export. |
| **Denial of Service** | Beta regression breaks training pipeline. | Pin release version. | Reproducible container lockfiles. |
| **Elevation of Privilege** | `pickle` / `GRPO` script executes host shell. | `safetensors` + isolation. | Mandatory `srx-sandbox` reward jail. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` `studio/*` bundled accidentally** | Critical | Low | Source-disclosure mandate | Path-level audit | Block `studio/*` & `unsloth_cli/*`. |
| **Secrets memorized in exported `GGUF`** | Critical | High | Permanent credential leak | `srx-redact` check | Discard weights; rotate keys; re-train. |
| **`GRPO` reward code escapes onto `GPU` host** | Critical | Medium | Host compromise | Sandbox audit | Execute rewards inside `srx-sandbox`. |
| **Rapid beta break (`v0.1.939-beta`)** | Medium | High | Failed reproducible run | CI/container test | Pin exact wheel & container tags. |
| **Untrusted `pickle` weight RCE** | Critical | Medium | Host takeover | Format check | Allow `safetensors`/`GGUF` only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Indie ML developers and small AI teams who fine-tune `Llama`, `Qwen`, or `Phi` with `LoRA`, `QLoRA`, and `GRPO` on single GPUs like RTX 4090. |
| **Positioning & Messaging** | Fused `Triton`/`CUDA` autograd kernel library that claims `2–5x` faster training and `60–80%` less VRAM versus stock Hugging Face Transformers. |
| **Distribution & Acquisition Channels** | Massive GitHub pull (`unslothai/unsloth`, `84,850` stars, `v0.1.939-beta`), `docs.unsloth.ai`, Colab/Jupyter notebooks, and `mlx-tune` macOS wrappers. |
| **Pricing, Packaging & Monetization** | Dual-licensed trap: `$0` `Apache-2.0` core (`unsloth/*`, `tests/*`, `scripts/*`) alongside `AGPL-3.0` `studio/*` and `unsloth_cli/*` (`Undisclosed` Studio terms). |
| **Sales Motion & Adoption Loop** | Developer-led Python notebooks and single-GPU `GGUF` export workflows drive awareness into Unsloth Desktop / Studio UI offerings. |
| **Ecosystem, Partnerships & Moats** | Hand-derived `Triton`/`CUDA` backward kernels, direct `GGUF`/`safetensors` export to local runtimes, and rapid `v0.1.939-beta` cadence. |
| **Retention, Expansion & Risks** | Strong single-GPU adoption meets hidden `AGPL-3.0` subdirectories under an `Apache-2.0` badge, beta churn, and unredacted secret memorization risks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Allow optional user-invoked `unsloth/*` (`Apache-2.0`) Python jobs on isolated `srx-cluster` GPU nodes (`FF-TRN-001`). Exclude `AGPL-3.0` `studio/*` and `unsloth_cli/*` completely.
* **Zero-lock-in land-and-expand path:** Scrub secrets and PII via `srx-redact` before export, and run `GRPO` rewards inside `srx-sandbox` (`ADR-0004`, `ADR-0007`). Import `safetensors`/`GGUF` weights into `srx-llm` (`mistral.rs`) with SBOM tags (`ADR-0002`, `ADR-0005`).
* **Boundary messaging:** Keep `Python`, `PyTorch`, `Triton`, and `AGPL-3.0` UI paths outside Sharbh's `<50 MB` `MIT` binary (`ADR-0001`, `ADR-0006`). Teams keep local fine-tuning optional and license-clean.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* High single-GPU VRAM savings and fast `GRPO` + `QLoRA` customization exporting directly to `GGUF`/`safetensors`.
* `Apache-2.0` core library paths allow clean optional out-of-process `Interop`.

### How Sharbh Outperforms or Uses It

* **Core-only `Interop` boundary (`srx-cluster`):** Permits optional user-invoked `unsloth/*` (`Apache-2.0`) scripts on isolated GPU hosts while **explicitly excluding `AGPL-3.0` `studio/*` and `unsloth_cli/*`** (`ADR-0001`, `ADR-0006`, `FF-TRN-001`).
* **Redaction + `safetensors` + sandbox gates:** Scrubs secrets/PII before dataset creation and runs `GRPO` reward checks strictly inside `srx-sandbox` (`ADR-0004`, `ADR-0007`).
* **Direct `mistral.rs` serving:** Imports exported `GGUF`/`safetensors` weights into `srx-llm` with explicit non-Cargo SBOM license tags (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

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
