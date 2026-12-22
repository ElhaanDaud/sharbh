# Exo

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [exo-explore/exo](https://github.com/exo-explore/exo)
* **Access & License:** Open-source, **Apache-2.0** for `exo-explore/exo` v1.0+ *(note: legacy org repos such as `ex-exo` carried `GPL-3.0` and are excluded)*
* **Language / Stack:** Python (control plane and coordinator), Rust (low-level runtime helpers), Swift (macOS wrapper), TypeScript/Svelte (web dashboard), `Apple MLX` + `mlx-distributed`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Exo** (`exo-explore/exo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `exo-explore/exo` | SPDX `Apache-2.0` | release `v1.0.71` | stars `48,897` | pushed `2026-11-06` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.0.71`, pushed `2026-11-06`):** Upstream `exo-explore/exo` holds `48,885` GitHub stars under `Apache-2.0` (legacy `GPL-3.0` org repos like `ex-exo` excluded).
* **Decentralized `v1.0.x` P2P cluster:** Eliminated rigid master-worker setup so Macs discover peers automatically and share ring-memory-weighted tensor/pipeline shards.
* **Thunderbolt 4/5 `RDMA` support:** Enabled kernel-bypass `RDMA` (`rdma_ctl enable` in macOS Recovery Mode on TB5) to cut inter-device activation latency.
* **Compatible APIs and dashboard:** Serves OpenAI, Claude Messages, and Ollama endpoints plus a Svelte web topology dashboard on `http://localhost:52415`.
* **Platform and license boundary:** First-class acceleration anchors on macOS Apple Silicon + `MLX`, while Linux falls back to CPU `mlx[cpu]` (`g++12`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `http://localhost:52415` | API & UI | Serves OpenAI/Claude/Ollama APIs and Svelte cluster dashboard. | Consumed strictly as remote HTTP endpoint via `LlmTransport`. |
| `rdma_ctl enable` | macOS TB5 | Enables Thunderbolt 5 kernel-bypass `RDMA` in Recovery Mode. | Host OS setup outside Sharbh runtime; zero root automation. |
| `mlx[cpu]` (`g++12`) | Linux fallback | Runs CPU-only `MLX` when Apple Silicon is unavailable. | Sharbh defaults Linux/solo laptops to `llama.cpp`/`mistral.rs`. |
| Topology auto-discovery | LAN cluster | Discovers peers and profiles RAM/link bandwidth automatically. | Allowed only toward explicitly trusted `Cedar` LAN endpoints. |
| Org SPDX pin | Compliance | `exo-explore/exo` v1.0+ is `Apache-2.0`; legacy `ex-exo` is `GPL-3.0`. | Pin strictly to `v1.0+` HTTP endpoints; zero legacy code reuse. |

---

## Developer Workflow Analysis

1. **Prepare cluster nodes:** The operator enables optional TB5 `RDMA` on compatible Apple Silicon Macs and launches `exo` nodes on the local network.
2. **Shard large open weights:** Exo profiles free RAM and link speeds, auto-partitioning `DeepSeek`, `Qwen`, or `Llama` layers across mixed-RAM Macs.
3. **Point `srx-llm` at API:** Configure `http://localhost:52415` behind Sharbh's circuit-broken `LlmTransport` trait and trusted LAN `Cedar` allowlist.
4. **Handle disconnect gracefully:** When a peer sleeps or unplugs, Sharbh detects health failure and notifies the user while failing back to single-host `llama.cpp`/`mistral.rs`.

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

## SWOT Analysis

* **Strengths:** Turnkey `Apache-2.0` LAN clustering (`48,885` stars at `v1.0.71`), zero MPI/NCCL setup, Thunderbolt `RDMA`, and OpenAI/Claude/Ollama HTTP parity.
* **Weaknesses:** Anchored to Apple Silicon + `MLX`, fragile LAN fault domain (laptop sleep/unplug aborts sharded tokens), heavy Python/Rust/Swift/Svelte stack, and legacy `ex-exo` `GPL-3.0` confusion.
* **Opportunities:** Lets multi-Mac teams run large local open-weight models behind `srx-llm` `LlmTransport` with zero cloud API fees.
* **Threats:** Unencrypted LAN sharding leaks private repo activations across peers, and mid-token disconnects stall agent runs without circuit-breaker failover.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Auto-discovered LAN peers could impersonate trusted cluster nodes. | Allowlist explicit trusted LAN cluster endpoints via `Cedar` policies. |
| Tampering | Rogue peer nodes on shared Wi-Fi alter forwarded layer activations. | Prefer direct Thunderbolt `RDMA` or encrypted private LAN links. |
| Repudiation | Distributed Svelte UI logs sit outside local workspace audit trails. | Log remote endpoint selections and failovers inside `srx-audit.db`. |
| Information Disclosure | Sharded activations traverse peer machines across local networks. | Restrict context egress strictly via `AgentPolicyGate` allowlists. |
| Denial of Service | Peer sleep, lid close, or cable unplug drops sharded inference mid-turn. | Wrap calls in circuit-broken `LlmTransport` with local fallback alerts. |
| Elevation of Privilege | Multi-language Python/Swift/Svelte runtime widens host attack surface. | Keep Exo strictly out-of-process HTTP `Interop`; zero code in `srxd`. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Exo (`v1.0.71`) | Cloud Frontier APIs | Sharbh (`srx-llm` + Optional `Exo`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (legacy `ex-exo` `GPL-3.0`) | Proprietary SaaS | Core `MIT` (`Interop` HTTP only) |
| Runtime stack | Python + Rust + Swift + Svelte + `MLX` | Cloud-only | Pure-Rust `LlmTransport` + local engine |
| Local laptop footprint | Heavy multi-language stack | Zero | `<50 MB` idle `srxd` daemon |
| Hardware target | Apple Silicon primary (`mlx[cpu]` Linux) | Any device online | Cross-platform + optional Mac cluster |
| Air-gap / offline mode | Full LAN offline clustering | No offline mode | Single-laptop offline + LAN cluster |
| Operating cost / TCO | Existing Mac hardware + electricity | Per-token API pricing | Zero API fee + automatic local failover |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-Mac local AI builder:** Needs unified memory pooling across 16–128 GB Macs to run large open weights without cloud bills.
* **Traveling developer:** Needs automatic warning and fallback to single-laptop `llama.cpp`/`mistral.rs` when cluster peers go offline.
* **Security / compliance lead:** Needs clear isolation from legacy `GPL-3.0` org repos and strict LAN egress allowlisting.
* **Switching friction and migration:** Connecting over OpenAI/Claude/Ollama HTTP lets teams add or remove Exo without changing agent workflows.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Mid-token cluster drop | Mac sleeps or Thunderbolt cable unplugs | Stalled or aborted generation | High | Detect via health checks; alert and fail back to local `srx-llm`. |
| Unintended LAN egress | Auto-discovery connects untrusted Wi-Fi peer | Private prompt activations exposed | Critical | Require explicit `Cedar` allowlist for trusted LAN endpoints. |
| Legacy `GPL-3.0` mixup | Referencing or pulling older `ex-exo` repo | Copyleft compliance breach | Critical | Pin strictly to `exo-explore/exo` `v1.0+` HTTP `Interop` only. |
| Linux CPU slowdown | Non-Mac host falls back to `mlx[cpu]` | Poor interactive token latency | Medium | Default non-Apple hosts to `llama.cpp`/`mistral.rs` locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-Mac local AI builders and Apple Silicon teams that pool `16–128 GB` unified-memory Macs to serve large open-weight models (`DeepSeek`, `Qwen`, `Llama`). |
| **Positioning & Messaging** | Markets Exo (`exo-explore/exo`, `exolabs.net`) as `Apache-2.0` P2P cluster inference with Thunderbolt `RDMA` (`~99%` latency cut and `1.8x–3.2x` speedup claims, `Unmeasured` locally). |
| **Distribution & Acquisition Channels** | Acquires developers via GitHub (`48,897` stars at `v1.0.71`), OpenAI/Claude/Ollama API compatibility (`localhost:52415`), and community IDE plugins like DevoxxGenie. |
| **Pricing, Packaging & Monetization** | Ships `exo-explore/exo` `v1.0+` free under `Apache-2.0` (`$0`; legacy `ex-exo` `GPL-3.0` excluded). Users supply Mac hardware; enterprise revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve lab adoption: install `exo`, auto-discover LAN peers via ring-memory partitioning, open the Svelte dashboard, and point agents at port `52415`. |
| **Ecosystem, Partnerships & Moats** | Anchors deeply on `Apple MLX`, `mlx-distributed`, and Thunderbolt 4/5 `RDMA` (`rdma_ctl enable`), paired with drop-in OpenAI, Anthropic, and Ollama HTTP endpoints. |
| **Retention, Expansion & Risks** | More Macs expand memory retention. However, laptop sleep or cable unplug drops sharded generation, and `mlx[cpu]` plus multi-language bloat limit single-laptop use. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect `exo-explore/exo` `v1.0+` strictly as an out-of-process HTTP `Interop` tier behind `srx-llm` `LlmTransport` (`ADR-0011`), never inside `<50 MB` `srxd`.
* **Zero-lock-in expansion path:** Keep Exo cluster capacity on LANs while `srx-llm` health checks fail over to single-host `llama.cpp` or `mistral.rs` during travel (`ADR-0006`).
* **Boundary messaging:** Enforce `Cedar` and `AgentPolicyGate` LAN allowlists (`ADR-0007`), log failovers in `srx-audit.db`, and isolate Sharbh from legacy `GPL-3.0` `ex-exo` code.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Turnkey `Apache-2.0` LAN clustering enables Apple Silicon developers to run massive open-weight models locally without cloud API fees.
* Automatic topology discovery removes manual MPI/NCCL rank setup across mixed-RAM Macs.
* Compatible OpenAI, Claude, and Ollama HTTP APIs plug cleanly into existing developer tools.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connected over HTTP behind Sharbh's circuit-broken `LlmTransport` trait inside `srx-llm`. Never embedded inside `srxd`.
* **Explicit failover tier warning:** Detects peer sleep or Thunderbolt disconnects via health checks and alerts the user when degrading back to single-device `llama.cpp` or `mistral.rs`.
* **`Cedar` egress allowlisting:** Checks that private repository context leaves the primary laptop only toward explicitly trusted LAN cluster endpoints approved by `AgentPolicyGate`.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
