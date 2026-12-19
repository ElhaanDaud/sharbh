# Context7 (`upstash/context7`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Client / CLI / MCP wrapper **MIT**; hosted documentation index backend **Proprietary** (Upstash SaaS)
* **Language / Stack:** TypeScript / **Node.js** MCP client calling remote Upstash API
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Context7** (`upstash/context7`)

---

## Core Concepts & Technical Mechanisms

Context7 injects version-specific library documentation and code snippets directly into coding-agent prompts via MCP, reducing hallucinated deprecated APIs.

---

## Architectural Trade-offs & Limitations

* **Offline / `Airgap-Local` hazard:** Despite the **MIT** client wrapper license, Context7 **requires outbound access to Upstash's proprietary hosted index backend**. It stops working offline and exposes which dependencies/versions a developer is querying.
* **Prompt-injection surface:** Fetched third-party documentation enters model context and requires low `TrustRank` handling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Keeps coding agents aligned with current library APIs across rapidly moving frameworks.

### How Sharbh Outperforms or Uses It
* **Opt-in remote MCP server only (`Interop`):** Blocked under `Airgap-Local` egress mode; when enabled explicitly under `Internet-Relay`, requests traverse Sharbh's host egress proxy and returned snippets carry low `TrustRank` so docs cannot trigger privileged tool calls.
* **Offline-first complement:** Local doc indexing (`rustdoc`, local crate sources in `CARGO_HOME`, vendored docs inside `ade-index.db`) handles offline Rust/repo documentation with zero network egress.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never assumes an MIT MCP client wrapper means the underlying service is open-source or offline-capable.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
