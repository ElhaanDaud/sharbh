# TRL

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [huggingface/trl](https://github.com/huggingface/trl)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python, PyTorch (built atop Hugging Face `transformers`, `peft`, and `accelerate`; optional streaming `vLLM` rollouts for `AsyncGRPOTrainer`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TRL**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/trl` | SPDX `Apache-2.0` | release `v1.20.0` | stars `20,057` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python launcher scripts (`trl sft`, `trl dpo`, `accelerate launch`) for GPU training jobs. |
| **TUI** | None | Standard progress bars and console logs; no interactive TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | None | Called externally on GPU hosts or clusters, never inside editor threads. |
| **Web** | Partial | Logs metrics optionally to external trackers (`TensorBoard`, `W&B`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Distributed launcher:** `accelerate launch` coordinates multi-GPU training, `FSDP`, and `DeepSpeed` configs across Linux clusters.
* **Async rollout endpoint:** `AsyncGRPOTrainer` separates `vLLM` rollout serving from trainer GPUs so neither pool idles on variable-length trajectories.
* **Shared dataset contract:** Reads Sharbh's identical taint-scrubbed `JSONL` trace and preference schemas shared with `Axolotl` and `Apache-2.0` `Unsloth` core.
* **Reward sandbox flag:** Custom coding reward hooks must call `srx-verify` inside locked read-only test harnesses, never `exec` raw model code on the trainer host.

---

## Core Concepts and Technical Mechanisms

`TRL` (Transformer Reinforcement Learning, `v1.20.0`, `Apache-2.0`) is Hugging Face's Python post-training library for supervised fine-tuning, preference tuning, and verifiable-reward RL over exported agent trajectories.

* **`SFTTrainer` (`SFTConfig`):** Runs supervised fine-tuning over tool-call `JSONL` data with built-in `PEFT` (`LoRA`/`QLoRA`) and sequence packing.
* **`DPOTrainer`:** Optimizes directly on accepted-vs-rejected agent diff pairs without a separate reward model.
* **`KTOTrainer` and `ORPOTrainer`:** Support unpaired binary preference data and reference-free preference tuning.
* **`GRPOTrainer` (critic-free RL):** Samples completion groups per prompt and normalizes verifiable rewards to drop the separate critic network and cut VRAM.
* **`AsyncGRPOTrainer`:** Splits streaming `vLLM` rollout generation from GPU gradient updates with lightweight `LoRA` adapter sync.
* **`RLOOTrainer`:** Computes REINFORCE Leave-One-Out policy gradients from group baselines without a value model.
* **`RewardTrainer`:** Trains standalone outcome or process reward models when programmatic test verifiers do not exist.
* **Verifier-native rewards:** Turns compiler, lint, `cargo-nextest`, and `proptest` outcomes straight into deterministic `GRPO` reward signals.
* **Distributed `accelerate` scaling:** Runs multi-GPU `FSDP` and `DeepSpeed` jobs across Linux training nodes.
* **Portable `JSONL` parity:** Shares Sharbh's taint-scrubbed export schema with `Axolotl` and `Apache-2.0` `Unsloth` core.

```mermaid
flowchart LR
  Traces["Sharbh Taint-Scrubbed JSONL (No Secrets / Holdouts)"] --> TRL["External Python TRL v1.20.0 (Apache-2.0)"]
  TRL --> SFT["SFTTrainer / DPOTrainer (Offline)"]
  TRL --> GRPO["GRPOTrainer / AsyncGRPOTrainer (Online RL)"]
  GRPO --> Roll["vLLM Rollout Server"]
  Roll --> Gate["Sandboxed srx-verify Reward (Read-Only Tests)"]
  Gate --> TRL
```

---

## Release Notes and Feature Evolution

* **Critic-free RL wave (`GRPOTrainer` / `AsyncGRPOTrainer`):** Cut VRAM by dropping critic networks and decoupling streaming `vLLM` rollouts.
* **`v1.20.0` (`20,049` stars, pushed `2026-12-20`):** Active `Apache-2.0` release covering `SFT`, `DPO`, `KTO`, `ORPO`, `GRPO`, `RLOO`, and `RewardTrainer`.
* **Sharbh intake status (verified `2026-12-20`):** Canonical external Python post-training **`Interop`** target fed by scrubbed `JSONL` exports.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `trl sft` / `trl dpo` | CLI | Offline `SFT`/`DPO` training launch | Reads scrubbed `JSONL` |
| `accelerate launch` | Launcher | Multi-GPU `FSDP` / `DeepSpeed` | External Linux GPU host |
| `AsyncGRPOTrainer` | RL loop | Streams `vLLM` rollouts async | Reward gated by `srx-verify` |
| `PEFT` (`LoRA`/`QLoRA`) | Config | Low-memory adapter tuning | Exported back to local weights |
| Holdout scrub rule | Sharbh | Strips secrets and oracle tests | Pre-export privacy gate |

---

## Developer Workflow Analysis

1. **Export clean traces:** Sharbh writes taint-scrubbed `JSONL` trajectories with secrets, PII, and `srx-oracle` holdouts stripped.
2. **Run offline `SFT`/`DPO`:** External GPU host trains adapters using `SFTTrainer` or `DPOTrainer`.
3. **Run online `GRPO` safely:** `AsyncGRPOTrainer` sends rollouts strictly to read-only OS-sandboxed `srx-verify` harnesses.
4. **Prevent reward hacking:** Locked test suites block generated patches from editing assertions or hitting external networks.
5. **Deploy adapter locally:** Trained adapter weights return to local inference only after passing blind `srx-oracle` evals.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `20,049` GitHub stars, release `v1.20.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`huggingface/trl`).
* **VRAM advantage:** Critic-free `GRPOTrainer` and `RLOOTrainer` drop the auxiliary value model needed by `PPO`, freeing GPU memory for longer contexts.
* **Benchmark note:** Sharbh holds no local GPU fine-tuning throughput comparison between `TRL` `AsyncGRPOTrainer`, `Axolotl`, and `Unsloth` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Python` and `PyTorch` weight:** Needs `transformers`, `peft`, `accelerate`, and GPU VRAM, never embedded in pure-Rust `srxd`.
* **No native Rust or `MLX` backend:** Built mainly for NVIDIA/AMD Linux GPUs rather than Apple Silicon `MLX` training.
* **Reward-hacking hazard:** Unconfined reward scripts let patches edit tests, skip assertions, or call networks to game `GRPO`.
* **Rollout host RCE risk:** Running untrusted model completions on the trainer host compromises GPU clusters and datasets.
* **Dataset contamination:** Unscrubbed transcripts bake secrets, PII, or `srx-oracle` holdout tests into trained weights permanently.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.20.0` as of `2026-12-20`; un-sandboxed rollout execution remains the critical risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Canonical `Apache-2.0` APIs (`20,049` stars, `v1.20.0`); critic-free `GRPO`/`RLOO`; `AsyncGRPOTrainer` + `vLLM`; lean abstraction layer. |
| **Weaknesses** | Heavy Python/PyTorch stack; Linux GPU focus (no Apple `MLX`); external reward sandboxing required. |
| **Opportunities** | Turn `srx-verify` deterministic pass/fail signals into clean `GRPO` rewards for local coding models (`FF-TRN-001`). |
| **Threats** | Rollout RCE on GPU hosts, reward hacking via mutable tests, and permanent secret/holdout memorization in weights. |

### Strategic Takeaways

* **SO:** Feed taint-scrubbed Sharbh `JSONL` exports into external `TRL` for `SFT`, `DPO`, and `GRPO` tuning (`FF-TRN-001`).
* **WO:** Keep `Python`, `PyTorch`, `transformers`, and `accelerate` completely outside Sharbh's `MIT` Cargo workspace (`ADR-0001`, `ADR-0002`).
* **ST:** Sandbox every `GRPO` reward check inside read-only `srx-verify` harnesses and strip secrets/holdouts before export (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never execute untrusted rollout completions directly on a GPU trainer host (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `TRL` (`Apache-2.0` `Interop`) | `Axolotl` / `Unsloth` | `mlx_lm.tuner` (Mac) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (GPU infra cost) | Permissive core | `MIT` (`$0` local Mac) | Open pipeline |
| **Idle Footprint** | External Python/GPU cluster | External Python/GPU | Apple `UMA` on demand | Zero ADE RSS |
| **Offline / Air-Gap** | Local GPU cluster possible | Local GPU cluster | Full offline Mac | Scrubbed export |
| **RL Support** | `GRPO`, `AsyncGRPO`, `RLOO`, `DPO` | Config-driven wrappers | `LoRA`/`QLoRA` only | Verifier rewards |
| **Sharbh Status** | Canonical Python `Interop` | Companion `Interop` | Mac `Interop` | Clean `JSONL` API |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ML Engineer** | Tune coding models with `GRPO`. | Wiring safe compiler rewards. | Low; standard `JSONL` schema. | Sandboxed `srx-verify` reward. |
| **Security Engineer** | Stop secrets entering weights. | Raw transcripts leak keys/PII. | Zero; pre-export scrub gate. | Holdout + secret scrubber. |
| **Solo Developer** | Keep desktop ADE lean. | PyTorch ruins `<50 MB` binary. | Zero; external GPU only. | Pure-Rust core unchanged. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered base model loaded for RL. | Hub SHA pinning. | Record checkpoint digest in run config. |
| **Tampering** | Rollout edits grading test to pass. | Read-only harness requirement. | Run `srx-verify` with immutable tests. |
| **Repudiation** | Unreproducible trained adapter. | Seed/config logging. | Track `JSONL` export hash in receipt. |
| **Information Disclosure** | Secret baked into model weights. | Taint-scrubbed export pipeline. | Scan export `JSONL` before upload. |
| **Denial of Service** | Infinite loop in rollout reward. | Worker timeouts. | Enforce hard CPU/wall limits in sandbox. |
| **Elevation of Privilege** | Generated code RCE on GPU host. | External sandbox required. | Never run `exec` on trainer host. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Un-sandboxed rollout RCE** | Critical | Medium | GPU cluster compromise | Sandbox policy gate | Isolate all rewards in `srx-verify`. |
| **Secret/holdout baked into weights** | Critical | Medium | Permanent leak in model | Pre-export secret scan | Scrub traces; retrain from clean data. |
| **Reward hacking edits test files** | High | High | Useless fine-tuned model | Immutable test mount | Reject any diff touching grading tests. |
| **OOM on long `GRPO` context** | Medium | High | Crashed training job | GPU VRAM monitor | Lower batch size or use `LoRA`. |
| **Python stack breaks on upgrade** | Low | Medium | Stalled external job | Pinned lockfile check | Keep `TRL` isolated from `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineers and post-training researchers who run `SFT`, `DPO`, `KTO`, `ORPO`, `GRPO`, or `RLOO` on Linux NVIDIA or AMD GPUs. |
| **Positioning & Messaging** | Official Hugging Face `Apache-2.0` post-training library that pairs lean Python trainers (`SFTTrainer`, `GRPOTrainer`, `AsyncGRPOTrainer`) with `PEFT` and `vLLM`. |
| **Distribution & Acquisition Channels** | Hugging Face ecosystem (`huggingface/trl`, `20,057` stars, `v1.20.0`), PyPI wheels, `accelerate launch` recipes, and official Hugging Face docs. |
| **Pricing, Packaging & Monetization** | Pure `Apache-2.0` open-source library (`$0` license) that drives Hugging Face Hub usage and external GPU compute (`Undisclosed` infra spend). |
| **Sales Motion & Adoption Loop** | Developer-led Python script adoption atop `transformers`, `peft`, and `accelerate`. Teams scale up to multi-GPU `FSDP`/`DeepSpeed` and async `vLLM` clusters. |
| **Ecosystem, Partnerships & Moats** | Canonical integration with Hugging Face Hub checkpoints, `vLLM` rollouts, and critic-free `GRPO` that cuts VRAM demand. |
| **Retention, Expansion & Risks** | Dominant Linux GPU stickiness, limited by heavy `Python`/`PyTorch` stacks, zero Apple `MLX` support, and reward-hacking or RCE hazards on un-sandboxed hosts. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Position `TRL` as Sharbh's optional external Python `Interop` target (`FF-TRN-001`). Feed it taint-scrubbed `JSONL` exports with secrets, PII, and `srx-oracle` holdouts stripped.
* **Zero-lock-in land-and-expand path:** Share one portable `JSONL` schema across `TRL`, `Axolotl`, and `Apache-2.0` `Unsloth` core. Gate every `GRPO` reward check through read-only `srx-verify` (`ADR-0004`, `ADR-0005`, `ADR-0007`) before weights return to `srx-llm`.
* **Boundary messaging:** Keep `Python`, `PyTorch`, `transformers`, and `accelerate` completely outside Sharbh's `MIT` Cargo workspace (`ADR-0001`, `ADR-0002`). Desktop `srxd` stays lean while GPU clusters handle external post-training.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Canonical `Apache-2.0` post-training APIs (`SFTTrainer`, `DPOTrainer`, `GRPOTrainer`, `AsyncGRPOTrainer`, `KTOTrainer`, `RLOOTrainer`, `RewardTrainer`) widely adopted on Linux GPU clusters.
* Fewer abstraction layers than heavy suites, easing custom deterministic reward functions.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** Canonical Python target for Sharbh's secret- and holdout-scrubbed `JSONL` exports with zero Python or PyTorch bundled inside Sharbh Rust binaries (`ADR-0001`, `ADR-0006`, `FF-TRN-001`).
* **Sandboxed verifiable reward bridge:** Routes `GRPOTrainer` / `AsyncGRPOTrainer` rollout checks strictly through OS-sandboxed `srx-verify` and `VerificationEnvelope` gates with read-only locked tests (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Portable schema parity:** Emits identical `JSONL` trace and preference schemas read by `TRL`, `Axolotl`, and `Apache-2.0` `Unsloth` core (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Python, PyTorch, `transformers`, or `accelerate` bundled inside a local-first Rust ADE.
* No un-sandboxed RL rollout runs or mutable grading tests that allow reward hacking.
* No unredacted transcripts carrying secrets or holdouts entering model training corpora.

---

## Primary Sources

* [huggingface/trl GitHub repository](https://github.com/huggingface/trl)
* [TRL official documentation](https://huggingface.co/docs/trl/index)
* [TRL GRPOTrainer guide](https://huggingface.co/docs/trl/grpo_trainer)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
