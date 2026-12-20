# vLLM

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [vllm-project/vllm](https://github.com/vllm-project/vllm)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** + **CUDA** (PagedAttention, continuous batching)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **vLLM** (`vllm-project/vllm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vllm-project/vllm` | SPDX `Apache-2.0` | release `v0.35.0` | stars `99,175` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

vLLM is a high-throughput multi-GPU serving engine using **PagedAttention**, continuous batching, and tensor parallelism to expose OpenAI-compatible HTTP APIs across LAN/cluster NVIDIA GPU nodes.

---

## Architectural Trade-offs & Limitations

* **Heavy Python/CUDA server footprint:** Built for dedicated Linux GPU hosts and team clusters rather than single-user laptops or macOS Apple Silicon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Standard Apache-2.0 engine for shared team/LAN GPU servers handling parallel multi-agent burst traffic.

### How Sharbh Outperforms or Uses It
* **Optional LAN/cluster OpenAI-compatible `Interop` endpoint:** Configured behind Sharbh's `LAN/VPN-Mesh` egress tier and routed through `srx-llm`'s single `LlmTransport` + host credential-injecting proxy.
* Solo offline laptops remain fully operational via `mistral.rs` / `llama-server` / `mlx-lm`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python/CUDA serving infrastructure or assumes dedicated NVIDIA GPU clusters for local ADE usage.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
