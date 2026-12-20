# Headroom (`headroomlabs-ai/headroom`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/headroomlabs-ai/headroom` (also mirrored under `chopratejas/headroom`)
* **Access and License:** Open-source **`Apache-2.0`**
* **Language / Stack:** Local HTTP proxy, CLI wrappers (`headroom wrap claude`, `headroom wrap codex`), Python/TS SDKs, MCP server, Rust-accelerated JSON module, and ~500 MB `Kompress` prose model
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `headroomlabs-ai/headroom` | SPDX `Apache-2.0` | release `v0.46.0` | stars `82,349` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Headroom compresses LLM context payloads between coding agents and model providers. It preserves exact raw payloads locally for recovery on demand.

### Pipeline Stages

* **`ContentRouter`:** Classifies each context block by type (JSON, code, logs, or prose) and routes it to a matching compressor.
* **`SmartCrusher`:** Uses Rust-accelerated parsing (under `50 ms`) to collapse repeated JSON arrays, deduplicate keys, and flatten nested objects (`60–95%` reduction).
* **`CodeAwareCompressor`:** Parses source code via Tree-sitter to strip comments, docstrings, and excess whitespace while it keeps logic intact.
* **`Kompress` (`Kompress-v2-base`):** Runs a ~500 MB compact model trained on agent traces to compress prose, docs, and unstructured logs.
* **`CCR` (Compress-Cache-Retrieve):** Stores raw uncompressed bytes locally by content hash. Agents call `headroom_retrieve` to fetch full detail when needed.
* **`CacheAligner`:** Normalizes volatile timestamps, request IDs, and shifting prefixes inside live messages so provider prompt KV-cache prefixes hit.

### Reported Benchmarks

* **Code search (100 results):** `17,765` tokens drop to `1,408` tokens (`~92%` cut).
* **SRE incident logs:** `65,694` tokens drop to `5,118` tokens (`~92%` cut).
* **GitHub issue triage:** `54,174` tokens drop to `14,761` tokens (`~73%` cut).
* **General codebase exploration:** `78,502` tokens drop to `41,254` tokens (`~47%` cut).
* **Net multi-prompt inputs:** `~26–40%+` input-token cuts with `95–100%` reported accuracy on QA and eval suites.

---

## Architectural Trade-offs and Limitations

* **External proxy hop:** Running Headroom as a local HTTP proxy adds a Python or TypeScript process outside `AgentPolicyGate` and local-CA custody.
* **Unmanaged model memory:** The optional `Kompress` ~500 MB weights consume RAM or VRAM outside a host-wide lease broker.
* **Lossy-code risk:** Stripping comments or docstrings can erase safety invariants, `SAFETY:` notes, or contract comments that an agent needs.
* **Separate MCP surface:** Exposing `headroom_retrieve` via an external MCP server adds extra schema tokens and round-trips.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Routes JSON, code, logs, and prose to specialized compressors instead of applying one blind text filter.
* Protects server-side prompt KV-cache prefixes through `CacheAligner` stabilization.
* Pairs aggressive compression with lossless hash-keyed recovery (`CCR`).

### How Sharbh Outperforms or Uses It

* **In-process pure-Rust pipeline (`srx-agent`):** Sharbh runs prefix stabilization, JSON collapse, AST skeletons, and `CAS` storage directly in Rust with zero Python proxy hop.
* **Single `read_cas_span` primitive:** Sharbh exposes one native `CAS` span reader instead of a separate external MCP server.
* **Safety-comment preservation:** Sharbh preserves `SAFETY:`, doc contracts, and compiler directives during AST skeleton generation.
* **Lease-governed prose compression:** Any optional neural prose compressor runs inside `srx-llm` under explicit VRAM leases.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python or Node.js proxy processes sitting outside `AgentPolicyGate`.
* Unmanaged 500 MB sidecar models outside the Resource Lease Broker.
* Blind comment stripping that deletes safety invariants from source files.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Caveman Dossier](../caveman/README.md)
* [RTK Dossier](../rtk/README.md)
* [Design Directory Index](../INDEX.md)
