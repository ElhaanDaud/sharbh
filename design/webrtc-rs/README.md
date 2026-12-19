# webrtc-rs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`webrtc-rs`**

---

## Core Concepts & Technical Mechanisms

Async WebRTC data channels without C++ `libwebrtc` build deps (lacks AEC/NS audio DSP and hardware video codecs).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Data-channel foundation inside `ade-collab-worker`; offload multi-party A/V media/codecs to optional `livekit-webrtc`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Async WebRTC data channels without C++ `libwebrtc` build deps (lacks AEC/NS audio DSP and hardware video codecs).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Data-channel foundation inside `ade-collab-worker`; offload multi-party A/V media/codecs to optional `livekit-webrtc`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust**).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
