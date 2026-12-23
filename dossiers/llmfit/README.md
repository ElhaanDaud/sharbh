# llmfit

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [AlexsJones/llmfit](https://github.com/AlexsJones/llmfit) *(`llmfit.org`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** CLI + **`ratatui`** interactive TUI + optional HTTP REST server (`--port 8787`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **llmfit** (`AlexsJones/llmfit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AlexsJones/llmfit` | SPDX `MIT` | release `v1.1.27` | stars `41,845` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Subcommands `llmfit recommend`, `llmfit fit`, `llmfit plan`, `llmfit system`, `llmfit doctor`, and `llmfit serve`. |
| **TUI** | Full | Default interactive `ratatui` interface with keyboard navigation, filters, leaderboards, and hardware presets. |
| **Desktop GUI** | None | Runs inside a terminal emulator only. |
| **IDE** | None | Consumed externally through CLI `--json` output or HTTP REST server. |
| **Web** | Partial | Community leaderboard metadata pulls from `localmaxxing.com`; no browser app ships in the binary. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime override:** `llmfit recommend --force-runtime` bypasses default Apple Silicon `mlx` selection (for example `llamacpp`).
* **Uncensored filter:** `llmfit fit --uncensored -n 10` isolates abliterated or uncensored model entries.
* **Reverse hardware sizing:** `llmfit plan "<model>"` calculates required VRAM, RAM, and memory bandwidth for a target model and context length.
* **Cluster metadata endpoint:** `llmfit serve` starts a node-level HTTP REST API on port `8787` for external schedulers.
* **TUI simulation keys:** `S` and `H` toggle `27+` hardware presets to test model fit on hardware you do not own.

---

## Core Concepts and Technical Mechanisms

* **Multi-vendor hardware probe:** Detects NVIDIA `CUDA`, Apple Silicon `Metal`, AMD `ROCm`, Intel `OneAPI`, and multi-GPU memory pools.
* **Mixture-of-Experts (`MoE`) accounting:** Tracks active parameters separately from total parameters for architectures such as DeepSeek and Mixtral.
* **Dynamic quantization ladder:** Evaluates `GGUF`, `EXL2`, and `MLX` quantization levels against memory bandwidth, weight footprint, and KV cache overhead.
* **Four-pillar score model:** Ranks each candidate across `Quality`, `Speed` (estimated tokens per second), `Fit` (VRAM/RAM residency), and `Context`.
* **Spillover penalty:** Scores partial CPU/RAM offload lower than full GPU/unified-memory residency so users see performance cliffs before download.
* **Hardware preset simulator:** Ships `27+` built-in hardware profiles so engineers evaluate target deployments without physical access.
* **Headless JSON output:** `llmfit recommend --json` prints structured telemetry and ranked entries for shell pipelines such as `jq` or CI scripts.
* **Use-case filtering:** `llmfit recommend --use-case coding --limit <N>` restricts rankings to task-specific candidates.
* **Interactive download queue:** TUI key `D` exposes a download manager with queue state, history, and deletion controls.
* **Community benchmark integration:** TUI keys `b` and `I` display `localmaxxing.com` community leaderboards and live inference benchmarks.
* **Why Sharbh supersedes it:** Sharbh ships hardware detection, quant-ladder math, and real local calibration natively inside `crates/srx-llm/src/fit.rs` with zero external binary requirement.

```mermaid
flowchart LR
    Host["Local Host (CUDA / Metal / ROCm / OneAPI)"] --> Probe["Hardware Probe (VRAM / RAM / Bandwidth)"]
    Probe --> Catalog["Model & Quant Catalog (GGUF / EXL2 / MLX)"]
    Catalog --> Score["4-Pillar Scorer (Quality / Speed / Fit / Context)"]
    Score --> Tui["ratatui TUI (j/k, /, b, I, A, S/H, D)"]
    Score --> Cli["CLI JSON (recommend / fit / plan / serve :8787)"]
```

---

## Release Notes and Feature Evolution

* **`v1.1.27` (pushed `2026-12-22`, verified `2026-12-23`, `41,845` stars, `MIT`):** Active Rust CLI/TUI release covering multi-GPU detection, MoE active-parameter sizing, `27+` hardware presets, `localmaxxing.com` leaderboards, and `llmfit serve` (`:8787`).
* **Evolution from advisor to node service:** Expanded from static terminal tables into reverse planning (`llmfit plan`), live benchmark triggers (`I`), and an HTTP API for cluster schedulers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `llmfit recommend --json` | CLI flag | Prints machine-readable profile and rankings | `srx llm recommend --json` (`fit.rs`) |
| `llmfit recommend --limit <N>` | CLI flag | Caps result count | Top-N selector in `fit.rs` |
| `llmfit recommend --use-case` | CLI flag | Filters candidates by task (e.g. `coding`) | Task profile in `srx-llm` |
| `llmfit recommend --force-runtime` | CLI flag | Overrides default backend selection | `SRX_LLM_LOCAL_ENGINE` override |
| `llmfit fit --perfect -n 5` | CLI flag | Restricts list to full-memory fits | Hard memory-budget filter in `fit.rs` |
| `llmfit plan "<model>"` | CLI subcommand | Reverse-calculates hardware needs | Future `fit.rs` planner mode |
| `llmfit serve` | CLI subcommand | Node REST API on port `8787` | Internal `srxd` capability API |
| `j` / `k` / `/` | TUI keys | Navigate and filter model list | Sharbh TUI table navigation |
| `b` / `I` / `A` | TUI keys | Leaderboards, live benchmarks, score weights | `CalibrationStore` v2 metrics |
| `S` / `H` / `D` | TUI keys | Hardware presets and download manager | Profile simulator and asset cache |

---

## Developer Workflow Analysis

1. **Inspect local host:** Developer runs `llmfit` or `llmfit system` to read detected GPU VRAM, unified memory, and CPU specs.
2. **Filter coding candidates:** Developer executes `llmfit recommend --use-case coding --limit 5` or presses `/` in the TUI.
3. **Verify memory margin:** Engineer checks whether the chosen `GGUF`, `EXL2`, or `MLX` quant fits cleanly without host swap spillover.
4. **Plan remote hardware:** Platform engineer runs `llmfit plan` or switches presets with `S`/`H` before workstation purchases.
5. **Run diagnostics:** User runs `llmfit doctor` when GPU detection disagrees with system tooling.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and startup latency:** `Unmeasured` inside Sharbh's benchmark harness.
* **GitHub traction:** `41,845` stars on `AlexsJones/llmfit` (`MIT`), release `v1.1.27`, pushed `2026-12-22`.
* **Catalog coverage:** Reports `27+` built-in hardware presets in upstream documentation; exact total model count changes across releases and is `Undisclosed` as a fixed constant.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); monitor upstream `AlexsJones/llmfit` security advisories.
* **External network fetch:** TUI leaderboard (`b`) and download manager (`D`) contact external hosts (`localmaxxing.com` and model hubs); strict air-gap workflows must stay offline.
* **Unauthenticated REST server:** `llmfit serve` exposes hardware inventory on port `8787`; bind strictly to loopback or place behind authenticated TLS.
* **User pain points:** Static throughput estimates can diverge from real runtime speed under concurrent builds, swap pressure, or KV quantization settings.

---

## Architectural Trade-offs and Limitations

* **Estimate vs measurement:** Analytical memory-bandwidth formulas run instantly offline, yet they cannot replace live runtime calibration for TTFT, decode speed, and RSS ceilings.
* **Standalone tool boundary:** `llmfit` selects a model but does not own the inference lease broker, KV arena, or Cargo-build memory backpressure loop.
* **Single-purpose UI:** Ships an independent `ratatui` TUI separate from the developer's editor, terminal multiplexer, and agent orchestrator.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast `MIT` Rust binary with `41,845` stars (`v1.1.27`), MoE math, multi-vendor GPU probes, and `27+` hardware presets. | Standalone CLI/TUI cannot enforce live memory leases, cancel tokens, or measure real active-build RSS contention. |
| **Opportunities** | **Threats** |
| Standardize portable model-fit JSON schemas across local inference tools and cluster schedulers. | ADEs and runners (`srx-llm`, `Ollama`, `LM Studio`) embed native fit checks directly inside the inference path. |

* **Strategic takeaway:** `llmfit` proves high developer demand for pre-flight quant sizing; Sharbh absorbs that workflow into `crates/srx-llm/src/fit.rs` backed by measured `CalibrationStore` v2 data.

---

## Competitive Positioning and TCO

| Dimension | llmfit (`v1.1.27`) | Sharbh `srx-llm` (`fit.rs`) |
| :--- | :--- | :--- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Rust CLI + `ratatui` TUI | Pure-Rust `srx-llm` library and CLI |
| Sizing basis | Analytical catalog estimates + community board | Offline quant ladder + `CalibrationStore` v2 |
| Live memory lease | None (advisory only) | Integrated with `srxd` Resource Lease Broker |
| Offline / air-gap | Partial (leaderboard/downloads need network) | Full offline quant-ladder calculation |
| Governance | Single-repo OSS (`AlexsJones/llmfit`) | First-party audited Sharbh workspace |

* **Operational TCO:** Embedding fit logic directly in `srx-llm` removes a separate binary install, eliminates catalog drift, and ties model selection to live RSS budgets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Solo laptop developer:** Wants an instant answer on which coding quant fits `16 GB` or `32 GB` RAM without trial-and-error downloads.
* **ML ops engineer:** Uses `llmfit plan` and `llmfit serve` (`:8787`) to size workstations or feed node availability to schedulers.
* **Air-gapped developer:** Needs offline quant-ladder recommendations that never call external leaderboard APIs.
* **Switching costs:** Very low; `llmfit` is stateless CLI tooling, so teams adopt `srx llm fit` and `srx llm recommend` immediately with zero migration state.

---

## STRIDE Threat Model

| Category | Risk in llmfit (`v1.1.27`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue leaderboard endpoint injects fake speed rankings | Disable remote leaderboard fetches in `AirgapLocal` |
| **Tampering** | Altered model download via TUI download manager | Verify SHA-256 checksums before local weight activation |
| **Repudiation** | Missing audit link between chosen quant and host policy | Record selected profile and limits in `srx-audit.db` |
| **Information Disclosure** | `llmfit serve` (`:8787`) leaks host GPU/RAM inventory | Keep probe data inside local `srxd` IPC only |
| **Denial of Service** | Over-optimistic fit causes macOS swap thrash or OOM | Pair fit estimates with `CalibrationStore` v2 RSS caps |
| **Elevation of Privilege** | Unsafe subprocess invocation during live benchmark | Run hardware probes without shell expansion |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Hardware probe misses unified memory limit | Recommends oversized quant | High | First-load RSS spike | Subtract OS headroom and verify via `CalibrationStore` v2 |
| Stale analytical speed estimate | Slow decode during builds | Medium | Live TTFT/tok-s telemetry | Store measured `engine_profile` and `kv_quant` data |
| Unreachable `localmaxxing.com` API | Leaderboard panel empty | Low | Timeout error | Fall back cleanly to offline quant-ladder math |
| Port `8787` exposed on LAN | Host inventory disclosure | Medium | Network policy audit | Never bind discovery endpoints to `0.0.0.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers, local-AI enthusiasts, and homelab or platform engineers sizing open-weight LLMs on consumer and workstation GPUs. |
| **Positioning & Messaging** | Frames hardware-aware model selection as one zero-config command that stops wasted multi-GB downloads and OOM crashes. |
| **Distribution & Acquisition Channels** | Distributed via `AlexsJones/llmfit` (`41,845` stars, `v1.1.27`, `MIT`), `llmfit.org`, and JSON CLI pipelines. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI and TUI (`$0`); commercial support or revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral bottom-up terminal adoption driven by instant TUI visual fit scoring and community `localmaxxing.com` benchmarks. |
| **Ecosystem, Partnerships & Moats** | Broad GPU vendor detection plus `27+` presets and community leaderboard data; low switching barrier limits lock-in. |
| **Retention, Expansion & Risks** | Native fit advisors inside `srx-llm`, `Ollama`, and desktop managers erode standalone utility retention. |

### Sharbh Counter-GTM Playbook

* **Built-in measured sizing:** Ship `srx llm fit` and `srx llm recommend` directly inside `crates/srx-llm/src/fit.rs` under `MIT` core (`ADR-0011`, `ADR-0006`).
* **Calibration over guesswork:** Replace static leaderboard estimates with local `CalibrationStore` v2 profiles recording `kv_quant`, `engine_profile`, TTFT, and peak RSS.
* **Offline-first boundary:** Require zero external leaderboard traffic and tie chosen quants directly into `srxd` memory lease enforcement.

---

## How Sharbh Surpasses or Uses This

### What Makes llmfit Effective Today

* Reached `41,845` stars (`v1.1.27`, `MIT`) as a fast Rust CLI/TUI that detects multi-vendor GPUs, handles MoE active parameters, simulates `27+` presets, and ranks quants across four dimensions.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust replacement:** Implements offline hardware auto-detection and quant-ladder recommendation natively in `crates/srx-llm/src/fit.rs` (`srx llm fit`, `srx llm recommend`).
* **Closed-loop calibration:** Extends static sizing with `CalibrationStore` schema v2 (`kv_quant`, `engine_profile`) backed by measured `srx-llm-local` benchmarks (`ADR-0011`).
* **Unified `probe.rs` discovery:** Pairs fit recommendations with loopback runtime fingerprinting in `crates/srx-llm/src/probe.rs` inside the `MIT` core (`ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Standalone sizing decoupled from live KV-cache budgets and active-build RSS pressure.
* Unverified external leaderboard calls inside offline or air-gapped developer workspaces.
* Unauthenticated node-level HTTP inventory endpoints (`:8787`) exposed outside local IPC.

---

## Primary Sources

* [AlexsJones/llmfit Repository (MIT)](https://github.com/AlexsJones/llmfit)
* [llmfit Project Website](https://llmfit.org/)

---

## Cross-References

* [llama.cpp Dossier](../llama-cpp/README.md)
* [mlx-lm Dossier](../mlx-lm/README.md)
* [SGLang Dossier](../sglang/README.md)
* [oMLX Dossier](../omlx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
