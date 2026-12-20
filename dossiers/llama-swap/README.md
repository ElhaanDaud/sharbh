# llama-swap

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mostlygeek/llama-swap](https://github.com/mostlygeek/llama-swap)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Go standalone binary (zero external dependencies), declarative `config.yaml`, built-in `/ui` web dashboard, custom DSL swap matrix
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`llama-swap`** (`mostlygeek/llama-swap`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mostlygeek/llama-swap` | SPDX `MIT` | release `v285` | stars `6,548` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`llama-swap` (`v285`) is a zero-dependency `MIT` Go HTTP reverse proxy and subprocess supervisor solving single-machine VRAM scarcity for local inference servers (`llama-server`, `vLLM`, `whisper.cpp`, `stable-diffusion.cpp`, `ComfyUI`) that normally host one model per process.

* **On-demand subprocess startup:** Starts the requested model server command only when an incoming HTTP request names that `model`, holding concurrent callers in a queue while weights load.
* **Automatic `ttl` idle eviction:** Shuts down idle backend subprocesses after a configured `ttl` duration (in seconds) to reclaim GPU VRAM and unified RAM.
* **Custom DSL swap matrices:** Declares `groups` and swap-matrix rules controlling which models stay co-resident in VRAM versus which trigger mutual eviction on load.
* **OpenAI and Anthropic API parity:** Proxies `/v1/chat/completions`, `/v1/completions`, embeddings, audio, and Anthropic Messages endpoints transparently.
* **Request rewriting (`stripParams` / `setParams`):** Normalizes client payload fields so heterogeneous coding tools share local backends cleanly.
* **Universal CLI backend runner:** Launches any process speaking HTTP via `cmd` templates substituting `${PORT}` and per-model env vars such as `CUDA_VISIBLE_DEVICES`.
* **Health-check gating:** Polls configured readiness endpoints before forwarding queued client requests, preventing failed first tokens during cold loads.
* **Startup preload hooks:** Optionally boots frequently used primary models immediately on startup rather than waiting for the first caller.
* **Model aliases:** Maps logical names (such as `coding-fast` or `embed`) to concrete quantized weight configurations behind one stable endpoint.
* **Built-in `/ui` dashboard:** Streams live backend logs, tracks active models, and exposes quick test prompts locally.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Single Go `llama-swap` binary (`--config config.yaml`, `--listen`, `--watch-config`). |
| TUI | None | Logs structured stdout/stderr; live log streaming lives inside `/ui`. |
| Desktop GUI | None | No native desktop app; runs headless with browser dashboard. |
| IDE | None | Connects indirectly through OpenAI/Anthropic-compatible base URLs. |
| Web | Full | Built-in `/ui` web console for model testing, status, and live subprocess logs. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Template placeholders:** `${PORT}` assigns dynamic loopback ports to child inference servers so multiple co-resident models never collide.
* **Config hot reload:** `--watch-config` reloads `config.yaml` edits automatically during local tuning sessions.
* **Backend env injection:** Per-model `env` entries set `CUDA_VISIBLE_DEVICES`, `GGML_METAL_*`, or allocator tuning variables cleanly per child process.
* **Distribution:** Ships standalone Go binaries, Homebrew formulas, and Docker/Podman images with zero external runtime dependencies.

---

## Architecture

```mermaid
flowchart LR
  Client["Agents / IDE / CLI Clients"] --> Proxy["llama-swap Go Proxy (:8080 / OpenAI + Anthropic)"]
  Cfg["config.yaml (ttl + Swap Matrix + Filters)"] --> Proxy
  Proxy --> Queue["Load Queue + Health Check Gate"]
  Queue --> M1["llama-server (Model A, :${PORT})"]
  Queue --> M2["whisper.cpp / vLLM / Embedder (:${PORT})"]
  UI["Built-in /ui Log & Test Console"] --> Proxy
```

* Swapping child server processes behind an HTTP proxy solves single-model `llama.cpp` limits simply, yet remains blind to non-HTTP GPU and memory consumers inside an ADE.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `6,548` GitHub stars, release `v285`, pushed `2026-12-20`, license `MIT`.
* **Cold-start trade-off:** Process-level eviction drops OS page/GPU mappings and forces multi-gigabyte disk-to-VRAM reloads on each swap if `ttl` or swap matrices thrash.
* **Benchmark note:** Sharbh contains no measured swap-latency benchmark comparing `llama-swap` `v285` against `srx-kernel`'s Resource Lease Broker.

---

## Architectural Trade-offs, Security & User Pain Points

* **Blind to non-HTTP ADE workloads:** Sees only proxied HTTP requests—zero visibility into `srx-voice` ASR/TTS leases, `srx-index` embedding batches, `srx-verify` build spikes, or desktop GPU UI pressure.
* **Second supervisor daemon:** Ships a separate Go binary, web UI, and `config.yaml` duplicating `srxd` supervision, health checks, logs, and auth boundaries.
* **Unauthenticated localhost port:** Exposes an open local HTTP proxy port reachable by any workspace process unless wrapped separately with tokens or firewall rules.
* **No priority preemption:** A background indexing or secondary agent request can evict an active foreground coding model mid-session without task-priority awareness.
* **Cold-start thrash risk:** Poorly tuned swap matrices cause repeated weight reload stalls on 16 GB–24 GB unified-memory laptops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Crisp `MIT` pattern demonstrating on-demand model startup, `ttl` idle eviction, load queuing, health-check gating, and DSL swap matrices on consumer GPUs.
* Parameter normalization (`stripParams`/`setParams`) insulates clients cleanly from backend flag quirks.
* Zero-dependency Go binary installs trivially via Homebrew or Docker.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust replacement (`Resource Lease Broker`):** Implements host-wide GPU/VRAM/RSS/codec eviction, queuing, `ttl` timers, and swap matrices inside `srx-kernel`—zero Go sidecar or duplicate `config.yaml`.
* **Cross-domain resource visibility:** Arbitrates memory simultaneously across `srx-llm` coding models, `srx-voice` (`Parakeet TDT`, `whisper.cpp`, `Kokoro-82M`), `srx-index` (`fastembed-rs`), and verification workers.
* **Priority-aware preemption:** Distinguishes interactive foreground edits and voice dictation from background indexing or batch runs, preventing background traffic from evicting active coding models mid-turn.
* **Capability-authenticated Unix sockets:** Uses authenticated `UDS` IPC instead of exposing an unauthenticated localhost HTTP proxy port to untrusted workspace processes.

### Structural Weaknesses Sharbh Refuses to Inherit
* No second Go supervisor blind to voice, embedding, and build-worker memory spikes.
* No unauthenticated localhost reverse-proxy port or split YAML config drifting outside `srx-kernel`.
* No blind eviction of active foreground models triggered by low-priority background tasks.

---

## Primary Sources

* [mostlygeek/llama-swap GitHub repository](https://github.com/mostlygeek/llama-swap)
* [llama-swap official site and docs](https://llama-swap.ai/)
* [mostlygeek/llama-swap releases (v285)](https://github.com/mostlygeek/llama-swap/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
