# TRL

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [huggingface/trl](https://github.com/huggingface/trl)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python, PyTorch (built atop Hugging Face `transformers`, `peft`, and `accelerate`; optional streaming `vLLM` rollouts for `AsyncGRPOTrainer`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TRL**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/trl` | SPDX `Apache-2.0` | release `v1.20.0` | stars `20,049` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

TRL (Transformer Reinforcement Learning, `v1.20.0`) is Hugging Face's canonical `Apache-2.0` Python post-training library for supervised fine-tuning, preference optimization, and verifiable-reward RL over exported agent trajectories.

* **`SFTTrainer` (`SFTConfig`):** Runs supervised fine-tuning over instruction/tool-call JSONL datasets with `PEFT` (`LoRA`/`QLoRA`) and sequence packing built in.
* **`DPOTrainer`, `KTOTrainer`, and `ORPOTrainer`:** Optimize directly on accepted-vs-rejected agent diff pairs (for example passing vs failing CI patches) without separate reward networks.
* **`GRPOTrainer` (critic-free online RL):** Samples groups of candidate completions per prompt and normalizes verifiable rewards relative to the group mean — eliminating a separate value/critic model and slashing VRAM overhead.
* **`AsyncGRPOTrainer`:** Decouples rollout generation (via streaming `vLLM` workers) from gradient updates on training GPUs, supporting fast lightweight adapter sync (`LoRA`) across distributed workers.
* **`RLOOTrainer`:** Implements REINFORCE Leave-One-Out policy gradients using group leave-one-out baselines without a value network.
* **`RewardTrainer`:** Trains standalone outcome or process reward models when programmatic compiler/test verifiers are unavailable.
* **Natural fit for coding verifiers:** Compiler, lint, `cargo-nextest`, and `proptest` pass/fail signals translate directly into deterministic `GRPO` reward functions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Python launcher scripts (`trl sft`, `trl dpo`, `accelerate launch`) for GPU training jobs. |
| TUI | None | Standard progress bars and console logs; no interactive TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | Invoked externally on GPU workstations or clusters, never inside editor threads. |
| Web | Partial | Logs metrics optionally to external experiment trackers (`TensorBoard`, `W&B`). |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Distributed launcher:** `accelerate launch` coordinates multi-GPU training, FSDP, and DeepSpeed configs across Linux clusters.
* **Async rollout endpoint:** `AsyncGRPOTrainer` separates `vLLM` rollout serving from trainer GPUs so neither hardware pool idles waiting on variable-length agent trajectories.
* **Shared dataset contract:** Consumes Sharbh's identical taint-scrubbed JSONL trace and preference schemas shared with `Axolotl` and `Apache-2.0` `Unsloth` core.
* **Reward sandbox flag:** Custom coding reward hooks must invoke `srx-verify` inside locked read-only test harnesses — never `exec` raw generated code on the trainer host.

---

## Architecture

```mermaid
flowchart LR
  Traces["Sharbh Taint-Scrubbed JSONL (No Secrets / Holdouts)"] --> TRL["External Python TRL v1.20.0 (Apache-2.0)"]
  TRL --> SFT["SFTTrainer / DPOTrainer (Offline)"]
  TRL --> GRPO["GRPOTrainer / AsyncGRPOTrainer (Online RL)"]
  GRPO --> Roll["vLLM Rollout Server"]
  Roll --> Gate["Sandboxed srx-verify Reward (Read-Only Tests)"]
  Gate --> TRL
```

* Evaluating `GRPO` rollouts strictly inside read-only `srx-verify` sandboxes blocks reward hacking (test edits, assertion deletions, or host escapes).

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `20,049` GitHub stars, release `v1.20.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`huggingface/trl`).
* **VRAM advantage:** Critic-free `GRPOTrainer` and `RLOOTrainer` remove the auxiliary value model required by traditional `PPO`, freeing GPU memory for longer coding contexts.
* **Benchmark note:** Sharbh contains no local GPU fine-tuning throughput comparison between `TRL` `AsyncGRPOTrainer`, `Axolotl`, and `Unsloth`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Python and PyTorch stack weight:** Requires external `transformers`, `peft`, `accelerate`, and GPU VRAM — never embedded inside pure-Rust `srxd`.
* **No native Rust or Apple `MLX` backend:** Optimized primarily for NVIDIA/AMD Linux GPU stacks rather than Apple Silicon `MLX` training.
* **Reward-hacking hazard:** Unconfined coding reward scripts let generated patches edit tests, skip assertions, or touch external networks to game `GRPO` rewards.
* **Rollout host RCE risk:** Executing untrusted LLM-generated completions on the trainer host compromises GPU clusters and datasets.
* **Dataset contamination:** Exporting unscrubbed transcripts leaks secrets, PII, or `srx-oracle` holdout tests into trained model weights permanently.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Canonical `Apache-2.0` post-training APIs (`SFTTrainer`, `DPOTrainer`, `GRPOTrainer`, `AsyncGRPOTrainer`, `KTOTrainer`, `RLOOTrainer`, `RewardTrainer`) widely adopted across Linux GPU clusters.
* Fewer abstraction layers than heavy orchestration suites, simplifying custom deterministic reward functions.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Canonical Python target for Sharbh's secret- and holdout-scrubbed JSONL exports — zero Python/PyTorch bundled inside Sharbh Rust binaries.
* **Sandboxed verifiable reward bridge:** Routes `GRPOTrainer` / `AsyncGRPOTrainer` rollout evaluations strictly through OS-sandboxed `srx-verify` and `VerificationEnvelope` gates with read-only locked test harnesses.
* **Portable schema parity:** Emits identical JSONL trace and preference schemas accepted by `TRL`, `Axolotl`, and `Apache-2.0` `Unsloth` core.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python, PyTorch, `transformers`, or `accelerate` bundled inside a local-first Rust ADE.
* No un-sandboxed RL rollout execution or mutable grading tests enabling reward hacking.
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
