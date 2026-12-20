# llama-swap

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mostlygeek/llama-swap](https://github.com/mostlygeek/llama-swap)
* **Access & License:** Open-source, **MIT** (`mostlygeek/llama-swap`)
* **Language / Stack:** Go standalone binary (zero external dependencies), YAML configuration, built-in web UI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`llama-swap`** (`mostlygeek/llama-swap`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mostlygeek/llama-swap` | SPDX `MIT` | release `v285` | stars `6,548` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`llama-swap` is a transparent OpenAI/Anthropic-compatible HTTP reverse proxy and subprocess supervisor for local inference backends (`llama-server`, `vLLM`, `whisper.cpp`, `stable-diffusion.cpp`, ComfyUI). Its core operational value solves single-machine VRAM scarcity:

* **On-demand startup & request queuing:** Starts the requested model subprocess only when a matching HTTP request arrives, holding concurrent callers in a queue while weights load.
* **Idle TTL eviction:** Terminates idle model processes after a configured `ttl` timeout to reclaim VRAM/RAM.
* **Swap matrices & concurrency limits:** Declares which models may stay co-resident in memory (`groups`/swap matrices) versus which trigger automatic mutual eviction.
* **Request rewriting:** Normalizes upstream payloads via `stripParams` and `setParams` so heterogeneous clients share local backends safely.

---

## Architectural Trade-offs & Limitations

* **Cold-start reload latency:** Process-level swapping unloads OS mappings and reloads multi-gigabyte model weights from disk on every swap, introducing noticeable first-token delays if leases are poorly tuned.
* **Blind to non-HTTP ADE workloads:** Because `llama-swap` only sees proxied HTTP LLM requests, it has **zero visibility into** `srx-voice` ASR/TTS VRAM leases, `srx-index` embedding batches, `srx-verify` build spikes, or desktop GPU UI memory pressure.
* **Separate Go sidecar & YAML drift:** Shipping another standalone Go binary + web UI + YAML config creates a second supervisor alongside `srxd` with split health checks, logging, and authentication boundaries.
* **Licensing & supply-chain posture:** **MIT** (permissive design reference; excluded as Sharbh's permanent supervisor).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT**-licensed single-binary pattern proving on-demand model startup, TTL idle eviction, request queuing during load, and swap-matrix mutual exclusion make multi-model local setups practical on consumer GPUs.
* Clean parameter-normalization hooks (`stripParams`/`setParams`) insulating clients from backend-specific server flags.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Sharbh builds host-wide GPU/VRAM/RSS/codec eviction, request queuing, TTL unload timers, and swap-matrix policies **natively inside `srx-kernel`'s Resource Lease Broker**—with zero Go sidecar binary or duplicate YAML configuration.
* **Cross-domain resource visibility (beyond HTTP):** Unlike `llama-swap`, Sharbh's broker arbitrates memory across **every** local consumer simultaneously: `srx-llm` coding models, `srx-voice` (`Parakeet TDT`, `whisper.cpp`, `Kokoro-82M`), `srx-index` (`fastembed-rs`), and background verification workers.
* **Warm-cache & priority preemption:** Leases distinguish interactive user edits/dictation from background indexing or batch distillation runs, preventing background tasks from evicting an active foreground coding model mid-session.
* **Authenticated IPC + zero open localhost port:** Local worker control travels over capability-authenticated Unix sockets instead of exposing an unauthenticated local HTTP proxy port to arbitrary workspace processes.

### Structural Weaknesses Sharbh Refuses to Inherit
* Running a second Go process supervisor blind to voice, embedding, and build-worker memory usage.
* Exposing an unauthenticated localhost reverse-proxy port with separate YAML config drift outside `srx-kernel`.
* Blindly tearing down an active foreground model during a background indexing or secondary agent request.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
