# TRL

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [huggingface/trl](https://github.com/huggingface/trl)
* **Access & License:** **Apache-2.0** (`huggingface/trl`)
* **Language / Stack:** Python, PyTorch (built on Hugging Face `transformers`, `peft`, and `accelerate`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TRL**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/trl` | SPDX `Apache-2.0` | release `v1.20.0` | stars `20,049` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

TRL (Transformer Reinforcement Learning, `huggingface/trl`) is Hugging Face's canonical **Apache-2.0** Python library supplying standard trainer classes for LLM post-training and trace distillation:

* **`SFTTrainer` (`SFTConfig`):** Supervised fine-tuning over instruction/tool-call JSONL transcripts.
* **`DPOTrainer` / `KTOTrainer` / `ORPOTrainer`:** Direct preference optimization over accepted-vs-rejected agent diff pairs (e.g., passing vs. failing CI runs).
* **`GRPOTrainer` / `AsyncGRPOTrainer` & `RLOOTrainer`:** Group Relative Policy Optimization generating groups of candidate completions and updating policies via relative group rewards—**eliminating a separate critic/value model**, cutting VRAM overhead for verifiable coding tasks (compiler/test pass/fail rewards).
* **`RewardTrainer`:** Trains standalone outcome or process reward models when programmatic verifiers are unavailable.

---

## Architectural Trade-offs & Limitations

* **Python / PyTorch ecosystem coupling:** Requires an external Python environment (`transformers`, `peft`, `accelerate`) and GPU memory—especially for online RL/GRPO rollout generation.
* **No native Rust or Apple MLX path:** Does not execute directly in Rust or optimize natively for Apple Silicon MLX training without separate tooling.
* **Reward-hacking exposure:** Verifiable coding rewards for `GRPOTrainer` must run inside sandboxed environments (preventing generated patches from modifying tests or disabling assertions to earn reward points).
* **Licensing & supply-chain posture:** **Apache-2.0**, clean permissive licensing across the full library.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reference **Apache-2.0** trainer APIs (`SFTTrainer`, `DPOTrainer`, `GRPOTrainer` / `AsyncGRPOTrainer`, `KTOTrainer`, `RLOOTrainer`, `RewardTrainer`) widely supported across NVIDIA/AMD Linux tooling.
* Critic-free `GRPOTrainer` aligns naturally with automated coding verification signals (Tier 0/1 compiler, lint, `nextest`, and `proptest` outcomes).
* Fewer wrapper abstractions than full orchestration suites, keeping custom reward hooks straightforward.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Canonical Python post-training backend targeted by Sharbh's exported, secret-scrubbed JSONL datasets—never linked into or bundled with Sharbh's Rust binaries.
* **Sandboxed verifiable reward bridge:** When driving `GRPOTrainer` / `AsyncGRPOTrainer`, candidate rollouts are evaluated strictly through Sharbh's OS-sandboxed `srx-verify` / `VerificationEnvelope` gates (read-only locked test harnesses), preventing reward hacking via test tampering or unauthorized network calls.
* **Unified dataset contract:** Sharbh exports identical JSONL trace/preference schemas usable interchangeably by `TRL`, `Axolotl`, or Apache-2.0 `Unsloth` core (`unsloth/*`) depending on hardware and operator preference.

### Structural Weaknesses Sharbh Refuses to Inherit
* Bundling Python, PyTorch, `transformers`, and `accelerate` inside a local-first Rust ADE.
* Letting RL rollout evaluation execute un-sandboxed LLM-generated code directly on the developer's host OS or edit the grading tests.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
