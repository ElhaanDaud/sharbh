# Ollama

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ollama/ollama](https://github.com/ollama/ollama)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** daemon wrapping `llama.cpp` + OpenAI-compatible localhost HTTP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ollama** (`ollama/ollama`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ollama/ollama` | SPDX `MIT` | release `v0.40.25` | stars `190,800` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Ollama wraps `llama.cpp` inside a user-friendly Go daemon providing model registry pulls, `Modelfile` packaging, automatic GPU detection, and an OpenAI-compatible HTTP endpoint on `127.0.0.1:11434`.

---

## Architectural Trade-offs & Limitations

* **Duplicate daemon & memory contention:** Runs its own persistent Go background daemon outside Sharbh's Resource Lease Broker and duplicates inference serving already covered by `mistral.rs` / `llama-server`.
* **Opaque model pull cache:** Pulling models online conflicts with `Airgap-Local` mode unless weights are pre-staged and verified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Lowest-friction local model onboarding and registry UX for developers who already run Ollama on macOS or Linux.

### How Sharbh Outperforms or Uses It
* **Auto-discovered optional localhost `Interop` endpoint:** Sharbh detects an active `127.0.0.1:11434` Ollama server automatically and routes requests through `srx-llm`'s single `LlmTransport` trait—never bundling Go or Ollama in release archives.
* Coordinates offline/air-gap checks and warns when Ollama VRAM competes with builds or `srx-index`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires installing a separate Go daemon to run local inference (`mistral.rs` / `llama-server` handle native/supervised paths).
* Never pulls unverified remote model blobs implicitly during offline runs.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
