# LM Studio

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [LM Studio](https://lmstudio.ai)
* **Access & License:** **Proprietary** closed-source GUI *(free for workplace use; commercial distribution restricted)*
* **Language / Stack:** Closed Electron/desktop GUI wrapping `llama.cpp` and MLX engines + OpenAI-compatible localhost server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LM Studio**

---

## Core Concepts & Technical Mechanisms

LM Studio provides a desktop model browser, hardware-fit estimator, quantization downloader, and local OpenAI-compatible HTTP server (`127.0.0.1:1234`) backed by `llama.cpp` and Apple MLX.

---

## Architectural Trade-offs & Limitations

* **Proprietary closed-source binary:** Cannot be redistributed, audited, or embedded inside an `MIT OR Apache-2.0` ADE.
* **Duplicate GUI/Electron footprint:** Running a second desktop app alongside Sharbh consumes idle RAM/VRAM outside Sharbh's Resource Lease Broker.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Convenient turnkey model manager and localhost server already installed on many developer machines.

### How Sharbh Outperforms or Uses It
* **Auto-discovered optional localhost `Interop` endpoint:** Connects to a user's running `127.0.0.1:1234` endpoint through `srx-llm`'s single `LlmTransport` facade.
* Provides first-party open-source local model management directly inside Sharbh without relying on closed GUIs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero closed-source GUI dependency or mandatory third-party model manager for local inference.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
