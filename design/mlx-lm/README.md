# `mlx-lm`

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** + Apple **MLX** unified-memory framework
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`mlx-lm`** (`ml-explore/mlx-lm`)

---

## Core Concepts & Technical Mechanisms

`mlx-lm` executes quantized local LLMs on Apple Silicon using Apple's MLX array framework, exploiting unified memory bandwidth and Metal kernels for high single-user token throughput and low idle overhead.

---

## Architectural Trade-offs & Limitations

* **Apple Silicon-only:** Not portable to Linux x86-64/ARM64 workstations.
* **Python runtime dependency:** Incompatible with embedding inside Sharbh's pure-Rust `ade-daemon` or core release archives.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers leading tokens-per-second on Apple Silicon unified memory for 4-bit/8-bit quantized coding models.

### How Sharbh Outperforms or Uses It
* **Auto-discovered optional localhost `Interop` endpoint on Apple Silicon:** Connects over OpenAI-compatible HTTP via `ade-llm-worker`'s single `LlmTransport` facade when a user runs `mlx_lm.server` locally.
* Tracked under Sharbh's **Resource Lease Broker** so MLX unified-memory allocations pause or yield to interactive builds and desktop rendering under pressure.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never couples Sharbh's cross-platform Rust core to Python or macOS-only MLX dependencies.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8A, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
