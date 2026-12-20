# Exo

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [exo-explore/exo](https://github.com/exo-explore/exo)
* **Access & License:** Current main repo (`exo-explore/exo`, v1.0+) **Apache-2.0** *(note: older experimental/archived repos under the org such as `ex-exo` were **`GPL-3.0`**)*
* **Language / Stack:** Python (control plane, coordinator, workers), Rust (networking and low-level runtime helpers), Swift (macOS app/menu wrapper), TypeScript/Svelte (web UI), **Apple MLX + `mlx-distributed`**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Exo** (`exo-explore/exo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `exo-explore/exo` | SPDX `Apache-2.0` | release `v1.0.71` | stars `48,885` | pushed `2026-11-06` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Exo (`exo-explore/exo`) pools multiple machines on a local LAN to run LLMs whose memory footprint exceeds any single device:

* **Peer-to-peer LAN discovery & partitioning:** Discovers peer devices automatically and shards model layers/tensors via **pipeline and tensor parallelism** based on live topology and available memory.
* **RDMA over Thunderbolt:** On compatible Apple Silicon macOS hardware, uses RDMA over Thunderbolt to lower inter-device activation-transfer latency compared with standard Wi-Fi/Ethernet TCP.
* **Compatible API surfaces:** Exposes OpenAI Chat Completions / Responses, Claude Messages, and Ollama-compatible HTTP endpoints so coding tools can treat a LAN cluster like one local model server.

---

## Architectural Trade-offs & Limitations

* **Apple MLX hardware anchor:** Primary acceleration targets Apple Silicon macOS (`mlx-distributed`). Linux defaults to slow CPU-only `mlx[cpu]` (requiring toolchains like `g++12`); native Linux CUDA support (`mlx-cuda` or forks) remains experimental/roadmap.
* **Heavy multi-language stack:** Combining Python, Rust, Swift, TypeScript/Svelte, and MLX makes Exo completely unsuitable for embedding inside Sharbh's `<50 MB` idle Rust daemon.
* **LAN fragility & fault domain:** Multi-Mac sharded inference breaks mid-request whenever a laptop sleeps, disconnects from Thunderbolt, or drops off Wi-Fi; it requires explicit circuit breaking and fallback tiers.
* **Org repo license watch-item:** Only `exo-explore/exo` v1.0+ is **Apache-2.0**; older org repos such as `ex-exo` carry **`GPL-3.0`** and must never be referenced or bundled.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** (v1.0+) turnkey LAN clustering letting Apple Silicon developers run larger open-weight models locally across paired Macs using RDMA over Thunderbolt.
* Exposes standard OpenAI/Anthropic/Ollama HTTP endpoints requiring zero proprietary cloud APIs.
* Automatic topology discovery removes manual MPI/NCCL rank configuration for casual home-lab clusters.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connected strictly over HTTP behind Sharbh's circuit-broken **`LlmTransport`** trait inside `srx-llm`—never embedded or shipped as Sharbh's primary local runtime.
* **Explicit failover tier warning:** Because LAN peer sleep/disconnect drops sharded generation, Sharbh monitors Exo health checks and surfaces an explicit failover tier warning when degrading back to a smaller single-device local model (`llama.cpp` / `mistral.rs`).
* **Policy & egress gating:** Remote LAN cluster traffic still passes Sharbh's `Cedar` authorization, `AgentPolicyGate`, and egress allowlist so private repo context only leaves the local machine to explicitly trusted peer endpoints.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a multi-language Python + Swift + Svelte + MLX control plane inside `srxd`.
* Assuming distributed LAN inference stays available offline when traveling on a single laptop.
* Touching legacy **`GPL-3.0`** sibling repositories (`ex-exo`).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
