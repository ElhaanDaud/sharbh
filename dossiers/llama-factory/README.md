# LlamaFactory

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [hiyouga/LlamaFactory](https://github.com/hiyouga/LlamaFactory) *(renamed from `hiyouga/LLaMA-Factory`; `llamafactory.readthedocs.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** fine-tuning platform (`LoRA`, `QLoRA`, `PEFT`, `RLHF`, `MoE`, `LLaMA-Board` web UI, Docker `hiyouga/llamafactory`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LlamaFactory** (`hiyouga/LlamaFactory`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hiyouga/LlamaFactory` | SPDX `Apache-2.0` | release `v0.9.5` | stars `76,657` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `llamafactory-cli` training, evaluation, and export workflows backed by `pyproject.toml` (`llamafactory`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Browser-served **LLaMA-Board** UI only. |
| **IDE** | None | Notebook/cloud templates (Colab, DSW, Spaces, ModelScope, Novita). |
| **Web** | Full | **LLaMA-Board** web UI hosted locally, via Docker, or on Hugging Face Spaces / ModelScope Studios. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Broad model and VLM support:** ACL 2024 unified fine-tuning suite covering 100+ LLMs and vision-language models; `v0.9.5` specifically adds `Qwen3.5/3.6`, `Gemma 4`, and `Transformers v5`.
* **Enterprise cloud integration:** Root README documents deployment guides on Amazon SageMaker HyperPod, NVIDIA, and Aliyun.
* **Companion project promotion:** Root README cross-promotes `PenguinHarness` (`Prism-Shadow/penguin-harness`) for local-first multi-agent development.
* **Dual test suites and containers:** Ships `tests/`, `tests_v1/`, `docker/` (`hiyouga/llamafactory`), `requirements/`, `.env.local`, `.agents`, `.claude`, and `CLAUDE.md`.

---

## Core Concepts and Technical Mechanisms

* **Unified post-training CLI:** Orchestrates supervised fine-tuning, evaluation, and weight export through `llamafactory-cli` defined inside `pyproject.toml` (`llamafactory`).
* **Parameter-efficient tuning stack:** Standardizes full-parameter tuning, `LoRA`, `QLoRA`, `PEFT`, `RLHF`, quantization, and `MoE` recipes across 100+ LLMs and vision-language models.
* **Browser-based `LLaMA-Board` UI:** Exposes zero-code training configuration, loss curves, and chat evaluation through a `Gradio` web interface served locally or in containers.
* **Latest foundation model support:** Integrates `Transformers v5` pipelines to tune recent open-weight model families such as `Qwen3.5/3.6` and `Gemma 4` in `v0.9.5`.
* **Structured dataset registry:** Reads instruction, preference, and multimodal `JSONL` corpora configured under `data/` and documented recipes under `examples/`.
* **Modular Python workspace layout:** Separates core trainer modules in `src/`, dependency profiles in `requirements/`, automation helpers in `scripts/`, and build targets in `Makefile`.
* **Dual-generation test coverage:** Maintains legacy and updated regression suites side-by-side inside `tests/` and `tests_v1/` for training and export pipelines.
* **Containerized GPU deployment:** Ships official `hiyouga/llamafactory` images under `docker/` with `.env.local` configuration for reproducible `PyTorch` and `CUDA` execution.
* **Cloud notebook and cluster templates:** Provides preconfigured launch guides for `Colab`, `ModelScope` Studios, Hugging Face Spaces, `Aliyun` DSW, `NVIDIA`, and Amazon SageMaker HyperPod.
* **Repository agent metadata:** Includes `.agents`, `.claude`, `CLAUDE.md`, and `CITATION.cff` alongside cross-references to companion `PenguinHarness`.
* **Open checkpoint export path:** Merges trained `LoRA` adapters into `safetensors` or quantized `GGUF` artifacts for downstream inference in `vLLM`, `llama.cpp`, or `srx-llm`.
* **Why Sharbh uses it as Interop:** Heavy `PyTorch` and `CUDA` stacks do not fit `srxd`, so Sharbh runs batch tuning externally and loads exported weights in `srx-llm` (`ADR-0006`).

```mermaid
flowchart LR
    Data["Curated Workspace Dataset"] -.->|"Optional Interop"| Lf["LlamaFactory v0.9.5 (Python / GPU)"]
    Lf --> Tune["LoRA / QLoRA / RLHF (Transformers v5)"]
    Tune --> Export["Merged Weights / Quantized GGUF"]
    Export --> Srx["Sharbh srx-llm Local Model Router"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.5` (`2026-05-30`, pushed `2026-12-18`, `76,657` stars, `9,470` forks, `Apache-2.0`):** Adds `Qwen3.5/3.6`, `Gemma 4`, and `Transformers v5` support, sustaining its role as a high-adoption unified fine-tuning suite (renamed from `hiyouga/LLaMA-Factory` to `hiyouga/LlamaFactory`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Houses `src/`, `data/`, `docker/`, `docs/`, `examples/`, `requirements/`, `scripts/`, `tests/`, `tests_v1/`, `Makefile`, `pyproject.toml`, `CITATION.cff`, and `.env.local`.
* **Cloud launch presets:** Provides one-click Colab, DSW, Hugging Face Spaces, ModelScope Studios, and Novita deploy templates.

---

## Developer Workflow Analysis

1. **Provision GPU host:** Engineer starts Docker image `hiyouga/llamafactory`, a cloud GPU node (SageMaker/Colab), or local Python env.
2. **Prepare dataset:** Team formats instruction-tuning examples inside `data/`.
3. **Train adapter:** User runs `LLaMA-Board` or CLI with `LoRA`/`QLoRA` targeting models such as `Qwen3.5/3.6` or `Gemma 4`.
4. **Export and serve:** Pipeline exports merged weights/adapters for inference inside `vLLM` or Sharbh's local `srx-llm` router.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (GPU-bound Python/PyTorch training suite).
* **GitHub traction:** `76,657` stars, `9,470` forks, and `1,358` open issues on `hiyouga/LlamaFactory` (`Apache-2.0`), release `v0.9.5`.

---

## Security Posture, CVEs, and User Pain Points

* **Model/dataset deserialization surface:** Loading third-party checkpoints or untrusted datasets in Python/PyTorch carries pickle/custom-code execution risk unless restricted to `safetensors` and verified hashes.
* **Web UI exposure:** Self-hosted `LLaMA-Board` instances should never be exposed unauthenticated to public networks because training configs reference host filesystem paths.
* **CVEs and advisories:** Always verify `Transformers`, `PyTorch`, and `Gradio` dependency versions against NVD advisories in training containers.
* **User pain points:** `1,358` open issues; heavy Python/CUDA version matrix across `requirements/`; fast upstream model churn requiring frequent updates.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`76,657` stars, 1,000+ academic citations claimed in README), permissive `Apache-2.0` license, broad 100+ LLM/VLM coverage (`Qwen3.5/3.6`, `Gemma 4`), and accessible `LLaMA-Board` UI.
* **Weaknesses:** Heavy PyTorch/CUDA/Gradio dependency stack, `1,358` open issues, and web UI exposure risks if deployed without auth.
* **Opportunities:** Cleanly serves as Sharbh's optional offline/cloud fine-tuning partner feeding domain-tuned local models into `srx-llm`.
* **Threats:** Fast single-GPU trainers (`Unsloth`, `Axolotl`) compete strongly on throughput and VRAM efficiency for specialized fine-tuning workflows.

---

## Competitive Positioning and TCO

| Dimension | LlamaFactory (`v0.9.5`) | Sharbh `srx-llm` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + `Transformers v5` + CUDA + Docker | Pure-Rust inference & routing (`srx-llm`) |
| Role | Fine-tuning & post-training (`LoRA`/`RLHF`) | Local inference, grammar masking, & routing |
| Model breadth | 100+ LLMs & VLMs (`Qwen3.5/3.6`, `Gemma 4`) | Consumes exported GGUF/safetensors weights |
| Footprint | Multi-GB GPU container | Lightweight static Rust binary |
| Security boundary | Isolated external training host | Local `srx-sandbox` + hash-verified weights |

* **Operational TCO:** Treating `LlamaFactory` purely as an optional batch `Interop` tool keeps Sharbh's everyday IDE/CLI footprint tiny while enabling custom domain-adapted models on demand.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants one unified CLI and web UI to fine-tune 100+ LLMs and VLMs with `LoRA`/`QLoRA`/`RLHF` recipes.
* **Enterprise AI team:** Wants repeatable tuning workflows across SageMaker, NVIDIA, and Aliyun clusters using `Apache-2.0` tooling.
* **Sharbh power user:** Wants exported fine-tuned weights dropped cleanly into `srx-llm`'s local router with zero PyTorch inside Sharbh.
* **Switching costs:** Low; datasets (`JSONL`/chat format) and exported `safetensors`/GGUF weights are open standards portable across `LlamaFactory`, `Unsloth`, and `Axolotl`.

---

## STRIDE Threat Model

| Category | Risk in LlamaFactory (`v0.9.5`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| --- | --- | --- |
| **Spoofing** | Poisoned Hugging Face repo mimics base model | Verify SHA-256 weight digests before `srx-llm` load |
| **Tampering** | Malicious pickle checkpoint runs code on load | Require `safetensors` / GGUF; ban pickle in `srx` |
| **Repudiation** | Ad-hoc UI runs lose dataset/hyperparam lineage | Log dataset hash and model digest in `srx-audit.db` |
| **Information Disclosure** | Training data leaks private code to public cloud | Scrub secrets before export; prefer private GPUs |
| **Denial of Service** | Unbounded fine-tune job saturates shared GPU | Run `Interop` jobs in isolated external containers |
| **Elevation of Privilege** | Unauthenticated `LLaMA-Board` accesses host paths | Never embed training web UI inside `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted checkpoint triggers pickle RCE | Training host compromise | Critical | Format gate | Require `safetensors` and checksum pinning |
| Fine-tuned model memorizes repo secrets | Secret leak in completions | High | Pre-train secret scan | Run secret scrubber before dataset export |
| CUDA/`Transformers v5` dependency mismatch | Training job crash | Medium | Container pinning | Keep training isolated in pinned Docker image |
| Exported model degrades coding accuracy | Bad routing behavior | Medium | `EvalPlus` / `SWE-bench` | Gate promotion on eval harness scores |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineers, academic labs, and enterprise AI teams who fine-tune 100+ LLMs and VLMs (`Qwen3.5/3.6`, `Gemma 4`) via `LoRA`, `QLoRA`, `PEFT`, and `RLHF` (`v0.9.5`). |
| **Positioning & Messaging** | Markets unified, low-code post-training via `llamafactory-cli` and the `LLaMA-Board` browser UI backed by `Transformers v5` and Docker GPU recipes. |
| **Distribution & Acquisition Channels** | Driven by `76,657` GitHub stars (`9,470` forks), `hiyouga/llamafactory` Docker images, ACL 2024 citations, and Colab, Spaces, SageMaker, Aliyun, and Novita templates. |
| **Pricing, Packaging & Monetization** | Free open-source `Apache-2.0` Python training suite; direct commercial vendor revenue is `Undisclosed`, while cloud GPU partners capture compute spend from deploy guides. |
| **Sales Motion & Adoption Loop** | Practitioners launch `LLaMA-Board` via Colab or Docker on `data/` JSONL sets, train adapters on `Qwen`/`Gemma`, and export checkpoints to `vLLM` or local `GGUF` routers. |
| **Ecosystem, Partnerships & Moats** | Broad 100+ model/VLM recipe coverage and co-marketing across Amazon SageMaker HyperPod, NVIDIA, Aliyun, and companion `PenguinHarness`. |
| **Retention, Expansion & Risks** | Heavy PyTorch/CUDA/Gradio matrix, `1,358` open issues, pickle checkpoint RCE hazards, unauthenticated `LLaMA-Board` exposure, and faster single-GPU rivals (`Unsloth`, `Axolotl`) challenge retention. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Treat `LlamaFactory` (`v0.9.5`) as an external batch `Interop` training pipeline. Run jobs inside pinned Docker GPU containers (`hiyouga/llamafactory`) outside Sharbh's core runtime.
* **Zero-lock-in land-and-expand path:** Export fine-tuned checkpoints solely as `safetensors` or `GGUF`, and ban Python pickle files. Verify SHA-256 digests and secret-scrubbed datasets in `srx-audit.db`, and promote models into `srx-llm` (`ADR-0006`) after `EvalPlus` / `SWE-bench` checks pass.
* **Boundary messaging:** Keep PyTorch, `Transformers v5`, CUDA, and `Gradio` `LLaMA-Board` out of `srxd` so everyday coding workflows stay lightweight and pure Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes LlamaFactory Effective Today

* Stands as one of the most adopted `Apache-2.0` fine-tuning frameworks (`76,657` stars, `v0.9.5`) with unified `LoRA`/`QLoRA`/`RLHF` support across 100+ LLMs/VLMs (`Qwen3.5/3.6`, `Gemma 4`), `LLaMA-Board` UI, and major cloud templates.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` pipeline:** Lets teams run custom fine-tuning externally in `LlamaFactory` containers and load the resulting hash-verified GGUF/safetensors weights directly inside `srx-llm`.
* **Zero Python/CUDA bloat in core:** Keeps Sharbh's shipping binary free of PyTorch, `Transformers v5`, and `Gradio` dependencies.
* **Verified weight promotion:** Requires checksum verification and `EvalPlus`/`SWE-bench` sanity checks before promoting fine-tuned weights into `srx-llm` routing tiers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-gigabyte PyTorch/CUDA runtime dependencies inside the core ADE.
* Unsafe pickle model-deserialization paths.
* Unauthenticated browser-served training UIs exposed on shared networks.

---

## Primary Sources

* [hiyouga/LlamaFactory Repository (Apache-2.0)](https://github.com/hiyouga/LlamaFactory)
* [hiyouga/LlamaFactory Releases (v0.9.5)](https://github.com/hiyouga/LlamaFactory/releases)
* [hiyouga/LlamaFactory Issues](https://github.com/hiyouga/LlamaFactory/issues)
* [LlamaFactory Official Documentation](https://llamafactory.readthedocs.io/)

---

## Cross-References

* [Unsloth Dossier](../unsloth/README.md)
* [Axolotl Dossier](../axolotl/README.md)
* [vLLM Dossier](../vllm/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [EvalPlus Dossier](../evalplus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
