# Exo

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [exo-explore/exo](https://github.com/exo-explore/exo)
* **Access & License:** Open-source, **Apache-2.0** for `exo-explore/exo` v1.0+ *(note: legacy org repos such as `ex-exo` carried `GPL-3.0` and are excluded)*
* **Language / Stack:** Python (control plane and coordinator), Rust (low-level runtime helpers), Swift (macOS wrapper), TypeScript/Svelte (web dashboard), `Apple MLX` + `mlx-distributed`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Exo** (`exo-explore/exo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `exo-explore/exo` | SPDX `Apache-2.0` | release `v1.0.71` | stars `48,885` | pushed `2026-11-06` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Exo (`v1.0.71`) is a peer-to-peer distributed inference cluster that pools unified memory across everyday consumer devices—primarily Apple Silicon Macs—to serve frontier open-weight models (`DeepSeek`, `Qwen`, `Llama`) exceeding any single machine's RAM.

* **Decentralized P2P architecture:** Removes rigid master-worker setups so every node discovers peers automatically on the local network and participates in cluster coordination.
* **`RDMA` over Thunderbolt:** Supports `RDMA` over Thunderbolt 4/5 on compatible M-series Macs (enabled via `rdma_ctl enable` in Recovery Mode on TB5), bypassing TCP/IP kernel overhead for activation transfers.
* **`Apple MLX` + `mlx-distributed`:** Uses Apple's `MLX` framework for unified-memory inference and `mlx-distributed` for cross-node tensor synchronization.
* **Topology-aware auto-parallelism:** Profiles each node's free memory, compute capacity, and live link bandwidth (Thunderbolt RDMA vs Ethernet/Wi-Fi) to shard model layers proportionally.
* **Tensor and pipeline parallelism:** Splits transformer layers across heterogeneous Macs, enabling larger context windows and faster token generation than single-host memory swap.
* **Zero-config device discovery:** Discovers peers automatically upon launch so adding another Mac expands cluster capacity without manual MPI/NCCL rank files.
* **OpenAI/Claude/Ollama APIs:** Exposes compatible HTTP endpoints (`http://localhost:52415`) for Chat Completions, Claude Messages, and Ollama clients.
* **Built-in web dashboard:** Visualizes live cluster topology, link speeds, memory utilization, model downloads, and an interactive chat UI in the browser.
* **Ring-memory weighted partitioning:** Allocates layer slices proportionally to node RAM capacity so 16 GB, 32 GB, and 128 GB Macs contribute together.
* **Legacy `GPL-3.0` repo boundary:** Only `exo-explore/exo` v1.0+ is `Apache-2.0`; older experimental org repos (`ex-exo`) carry `GPL-3.0` and must never be linked or referenced.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Node launcher, topology diagnostics, and API server startup commands. |
| TUI | None | Logs structured status; primary visual view runs in the local web dashboard. |
| Desktop GUI | Partial | Swift macOS menu/app wrapper manages node lifecycle on Apple Silicon hosts. |
| IDE | None | Integrates indirectly through OpenAI/Anthropic/Ollama HTTP endpoints. |
| Web | Full | Built-in Svelte dashboard on `localhost:52415` showing topology, links, model downloads, and chat. |
| Mobile | None | No supported mobile compute node runtime in v1.0. |
| Tablet | None | No supported tablet compute node runtime in v1.0. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Thunderbolt 5 `RDMA` setup:** On macOS TB5 systems, enabling kernel-bypass `RDMA` requires running `rdma_ctl enable` from macOS Recovery Mode before starting `exo`.
* **Linux CPU fallback:** Linux builds fall back to `mlx[cpu]` (requiring C++ toolchains such as `g++12`); native CUDA support remains experimental outside Apple Silicon.
* **API port:** Default HTTP dashboard and compatible inference API bind port `52415`.
* **Community integrations:** IDE plugins such as DevoxxGenie and local OpenAI-compatible CLI agents point directly at Exo's local endpoint.

---

## Architecture

```mermaid
flowchart LR
  Client["Sharbh srx-llm (LlmTransport)"] --> API["HTTP API (OpenAI / Claude / Ollama)"]
  API --> Coord["Exo P2P Coordinator (Python + Rust)"]
  Coord --> Topo["Topology Profiler (RAM + Link Speed)"]
  Topo --> N1["Mac Node A (MLX Shard 1)"]
  Topo --> N2["Mac Node B (MLX Shard 2)"]
  N1 --- Link["Thunderbolt RDMA or LAN"]
  Link --- N2
  Dash["Svelte Web Dashboard (:52415)"] --> Coord
```

* Exo separates LAN topology scheduling from per-node `MLX` tensor execution, allowing Sharbh to consume the cluster strictly as a remote HTTP inference tier.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `48,885` GitHub stars, release `v1.0.71`, pushed `2026-11-06`, license `Apache-2.0`.
* **Upstream speedup claims:** Exo's public repo cites up to ~99% inter-device latency cut from `RDMA` over Thunderbolt versus standard TCP, plus ~1.8x (2 nodes) and ~3.2x (4 nodes) tensor-parallel speedups on supported topologies. Sharbh has not independently benchmarked Exo locally.
* **Daemon weight:** Multi-language Python + Rust + Swift + Svelte + `MLX` stack exceeds Sharbh's `<50 MB` idle RSS target by a wide margin.

---

## Architectural Trade-offs, Security & User Pain Points

* **Apple Silicon anchor:** First-class acceleration requires macOS Apple Silicon and `MLX`; Linux and x86_64 users face slower CPU-only fallback or experimental CUDA forks.
* **Fragile LAN fault domain:** Laptop sleep, lid close, Thunderbolt unplug, or Wi-Fi drops abort sharded generation mid-token without circuit breaking and fallback tiers.
* **Heavy multi-language stack:** Bundling Python, Swift, Svelte, and `MLX` directly inside a native Rust ADE breaks binary minimalism and cross-platform packaging.
* **Org-level license trap:** Historical sibling repos like `ex-exo` carry `GPL-3.0`; compliance scans must pin strictly to `exo-explore/exo` v1.0+ (`Apache-2.0`).
* **LAN privacy exposure:** Sharding prompts across peer machines transmits private repository activations across LAN links unless Thunderbolt or encrypted local networks are enforced.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Turnkey `Apache-2.0` LAN clustering enables Apple Silicon developers to run massive open-weight models locally without cloud API fees.
* Automatic topology discovery removes manual MPI/NCCL rank setup across mixed-RAM Macs.
* Compatible OpenAI, Claude, and Ollama HTTP APIs plug cleanly into existing developer tools.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connected over HTTP behind Sharbh's circuit-broken `LlmTransport` trait inside `srx-llm`. Never embedded inside `srxd`.
* **Explicit failover tier warning:** Detects peer sleep or Thunderbolt disconnects via health checks and alerts the user when degrading back to single-device `llama.cpp` or `mistral.rs`.
* **`Cedar` egress allowlisting:** Ensures private repository context leaves the primary laptop only toward explicitly trusted LAN cluster endpoints approved by `AgentPolicyGate`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python + Swift + Svelte + `MLX` control plane embedded in Sharbh's pure-Rust daemon.
* No assumption that distributed LAN inference remains reachable offline on a single traveling laptop.
* Zero linkage or code reference to legacy `GPL-3.0` org repositories (`ex-exo`).

---

## Primary Sources

* [exo-explore/exo GitHub repository](https://github.com/exo-explore/exo)
* [Exo Labs official website](https://exolabs.net/)
* [exo-explore/exo v1.0.71 release notes](https://github.com/exo-explore/exo/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
