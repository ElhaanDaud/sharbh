# llama-swap

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mostlygeek/llama-swap](https://github.com/mostlygeek/llama-swap)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Go standalone binary (zero external dependencies), declarative `config.yaml`, built-in `/ui` web dashboard, custom DSL swap matrix
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`llama-swap`** (`mostlygeek/llama-swap`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mostlygeek/llama-swap` | SPDX `MIT` | release `v285` | stars `6,564` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

* Swapping child server processes behind an HTTP proxy solves single-model `llama.cpp` limits directly, yet remains blind to non-HTTP GPU and memory consumers inside an ADE.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`v285`, pushed `2026-12-20`):** Upstream sustains rapid release velocity with `6,548` GitHub stars under the permissive `MIT` license.
* **Multi-backend expansion:** Grew beyond `llama-server` to supervise `vLLM`, `whisper.cpp`, `stable-diffusion.cpp`, `ComfyUI`, and arbitrary HTTP CLI backends.
* **API surface parity:** Added Anthropic Messages pass-through alongside OpenAI `/v1/chat/completions`, `/v1/completions`, embeddings, and audio endpoints.
* **Swap-matrix DSL and config reload:** Introduced `groups` co-residency matrices, `ttl` idle eviction, `stripParams`/`setParams` payload filters, and `--watch-config` hot reload.
* **Built-in `/ui` observability:** Added a browser console streaming live subprocess logs, active model state, and interactive prompt tests.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `--config config.yaml` | CLI | Loads declarative model commands, aliases, groups, and proxy filters. | Single unified `.srx/` policy and lease configuration inside `srxd`. |
| `--listen` | CLI | Binds HTTP reverse-proxy port (example `:8080`) for local clients. | Capability-authenticated `UDS` IPC replaces open localhost HTTP ports. |
| `--watch-config` | CLI | Reloads `config.yaml` edits live without full supervisor restart. | Transactional config reload inside `srx-kernel` preserves active leases. |
| `ttl` | Per-model | Evicts idle subprocesses after N seconds to reclaim VRAM/RAM. | Priority-aware `Resource Lease Broker` evicts idle low-priority workers. |
| `groups` / swap matrix | Routing | Defines co-resident model sets versus mutually exclusive evictions. | Cross-domain matrix spans `srx-llm`, `srx-voice`, `srx-index`, and `srx-verify`. |
| `${PORT}` / `env` | Subprocess | Injects dynamic loopback ports and `CUDA_VISIBLE_DEVICES` / `GGML_METAL_*`. | Managed worker spawn with isolated environment and watchdog teardown. |
| `stripParams` / `setParams` | Proxy | Rewrites request fields across incompatible OpenAI/Anthropic callers. | Typed `srx-llm` trait adapter normalizes provider differences in Rust. |

---

## Developer Workflow Analysis

1. **Author model config:** The developer writes `config.yaml` defining backend `cmd` templates with `${PORT}`, `env` vars, aliases, `ttl` timers, and `groups` swap rules.
2. **Start proxy daemon:** The operator runs `llama-swap --config config.yaml --watch-config` to expose one OpenAI/Anthropic endpoint and `/ui` log console.
3. **Route agent requests:** Coding clients call logical model aliases; `llama-swap` queues callers, spawns weights on demand, polls readiness, and evicts idle peers.
4. **Unify inside Sharbh:** Instead of running a second Go proxy blind to voice and indexing, `srx-kernel` arbitrates every GPU, VRAM, and RAM lease over authenticated `UDS` IPC.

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

## SWOT Analysis

* **Strengths:** Zero-dependency `MIT` Go binary, active `v285` cadence (`6,548` stars), practical `ttl`/swap-matrix controls, and OpenAI/Anthropic API parity.
* **Weaknesses:** Blind to non-HTTP ADE workloads (voice, embeddings, builds), duplicates daemon supervision, lacks priority preemption, and defaults to unauthenticated localhost HTTP.
* **Opportunities:** Validates core consumer-GPU swapping mechanics that Sharbh implements natively inside `srx-kernel`'s cross-domain Resource Lease Broker.
* **Threats:** Rapid model thrash degrades unified-memory laptops, and open localhost ports expose local inference compute to untrusted workspace processes.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Any local process can connect to an unauthenticated localhost HTTP listener. | Use partitioned `UDS` sockets enforcing `SO_PEERCRED`/`LOCAL_PEERCRED` and capability tokens. |
| Tampering | Malformed `stripParams`/`setParams` edits or untrusted `config.yaml` alter `cmd` execution. | Keep untrusted repo configs unable to weaken policy; enforce `AgentPolicyGate`. |
| Repudiation | Ephemeral `/ui` logs lack durable audit attribution for which caller evicted a model. | Record lease grants, evictions, and caller IDs inside `srx-audit.db`. |
| Information Disclosure | Shared localhost proxy lacks per-workspace tenant separation across prompt payloads. | Scope `srx-llm` calls per session/worktree identity with redaction policies. |
| Denial of Service | Low-priority background requests can thrash VRAM and evict active coding models. | Enforce priority-aware preemption so interactive edits outrank background indexing. |
| Elevation of Privilege | Shell `cmd` templates execute backend binaries with host user privileges. | Spawn inference workers inside scoped sandbox profiles with strict resource limits. |

---

## Competitive Positioning and TCO

| Capability / Dimension | `llama-swap` (`v285`) | Dedicated Multi-Model Server (`vLLM`) | Sharbh Resource Lease Broker |
| --- | --- | --- | --- |
| License | `MIT` | `Apache-2.0` | Core `MIT` |
| Runtime stack | Standalone Go HTTP proxy | Heavy Python/CUDA stack | In-process pure-Rust `srx-kernel` |
| Idle RSS / footprint | Separate Go daemon (`Unmeasured` here) | Multi-GB server overhead | Target `<50 MB` idle `srxd` RSS |
| Cross-domain arbitration | HTTP model servers only | LLM workloads only | `srx-llm` + `srx-voice` + `srx-index` + builds |
| Air-gap / offline mode | Fully offline with local weights | Fully offline with local weights | Fully offline with local weights |
| Operating cost / TCO | Extra daemon + manual swap tuning | High GPU cost for solo laptops | Zero sidecar; prevents VRAM thrash |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Local-LLM developer:** Needs automatic model switching and `ttl` eviction on a 16 GB–24 GB unified-memory laptop without restarting servers manually.
* **Privacy-focused team:** Needs air-gapped OpenAI/Anthropic parity over local hardware with zero cloud API spend.
* **ADE operator:** Needs one unified supervisor that coordinates coding LLMs, voice ASR/TTS, embeddings, and build spikes without eviction storms.
* **Switching friction and migration:** Moving aliases from `config.yaml` into `.srx/` eliminates a second Go daemon while retaining logical model names.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| VRAM swap thrash | Competing callers hit mutually exclusive `groups` | Repeated multi-GB cold reload stalls | High | Add priority queuing, hysteresis windows, and lease hold timers in `srx-kernel`. |
| Background eviction | Indexing job triggers swap during live coding turn | Interactive edit stalls mid-generation | High | Preempt or defer background leases while foreground edit/voice leases are active. |
| Unauthorized local access | Workspace script hits open localhost proxy port | Secret prompt leakage or compute abuse | High | Replace TCP localhost listener with peer-authenticated `UDS` IPC. |
| Orphaned child process | Supervisor crashes before reaping backend server | Stuck GPU VRAM remains allocated | Medium | Attach process-group watchdogs (`SIGTERM` -> 3 s -> `SIGKILL`) to every worker. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local-LLM developers and privacy self-hosters on 16 GB-24 GB laptops or single-GPU workstations who juggle multiple inference servers. |
| **Positioning & Messaging** | Solves single-model VRAM scarcity for `llama-server`, `vLLM`, `whisper.cpp`, `stable-diffusion.cpp`, and `ComfyUI` via on-demand startup, `ttl` eviction, and `groups` swap matrices (`v285`). |
| **Distribution & Acquisition Channels** | Driven by `6,564` GitHub stars on `mostlygeek/llama-swap`, standalone zero-dependency Go binaries, Homebrew formulas, Docker/Podman images, and `/ui` console screenshots. |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` Go binary; commercial licensing, hosted tiers, or vendor monetization are `Undisclosed` (none documented). |
| **Sales Motion & Adoption Loop** | Developers drop one `config.yaml` with `cmd` `${PORT}` templates, logical aliases, and `--watch-config`, then point any OpenAI or Anthropic coding client at `:8080`. |
| **Ecosystem, Partnerships & Moats** | OpenAI and Anthropic Messages parity, `stripParams`/`setParams` payload rewriting, and zero-dependency Go packaging across macOS, Linux, and containers. |
| **Retention, Expansion & Risks** | Blindness to non-HTTP GPU/RAM spikes (voice, embeddings, builds), unauthenticated localhost HTTP exposure, absent priority preemption, and duplicate daemon management limit ADE-wide scaling. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Capture `llama-swap` users hit by mid-turn coding model evictions from background indexing, voice ASR/TTS, or builds. Win security teams who reject unauthenticated localhost `:8080` HTTP proxies.
* **Migration and proof-of-value motion:** Import `config.yaml` aliases into `.srx/` and route calls through `srx-kernel`'s `Resource Lease Broker` (`ADR-0011`, `specs/kernel.md`) over `SO_PEERCRED`/`LOCAL_PEERCRED` `UDS` IPC (`ADR-0006`). Coordinate priority preemption across `srx-llm`, `srx-voice`, `srx-index`, and `srx-verify`.
* **Counter-messaging:** Remove the second Go supervisor and split YAML config, and stop unified-memory thrash via hysteresis windows. Enforce process-group watchdogs, `AgentPolicyGate` (`ADR-0007`), and `srx-audit.db` lease receipts under `MIT`.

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
* [Inference ADR](../../adr/0011-inference.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
