# Restate (`restatedev/restate`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Source-available, **`BSL-1.1`** for core server *(converts to Apache-2.0 after 4 years)*; client SDKs **MIT**
* **Language / Stack:** **Rust** single-binary server (Tokio) + polyglot SDKs
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Restate** (`restatedev/restate`)

---

## Core Concepts & Technical Mechanisms

Restate combines log-centric durable execution with Virtual Objects for low-latency per-step checkpointing across distributed LLM and tool loops.

---

## Architectural Trade-offs & Limitations

* **Non-OSI `BSL-1.1` server license:** Fails Sharbh's `MIT OR Apache-2.0` core and bundling allowlist (`AGENTS.md` Section 1, Section 17.2).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean single-binary Rust design showing how virtual-actor step journaling cuts latency for inner agent loops.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Zero bundling, linking, or code copying from the `BSL-1.1` server.
* Sharbh implements equivalent local step durability directly over MIT `rusqlite` transactional checkpoints in `ade-kernel.db` (plus optional MIT `Temporal` for distributed team clusters).

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero `BSL-1.1` source-available licensing encumbrance inside Sharbh.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
