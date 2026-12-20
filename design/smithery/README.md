# Smithery

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Smithery](https://smithery.ai)
* **Access & License:** Companion CLI (`arcadeai-labs/smithery-cli`) **AGPL-3.0**; directory backend proprietary/unverified; managed proxy **shut down** *(acquired by Arcade.dev in August 2026)*
* **Language / Stack:** Hosted SaaS metadata directory + TypeScript/Node-era CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Smithery**

---

## Core Concepts & Technical Mechanisms

Smithery originally operated as a centralized MCP server directory, packaging layer, and managed execution proxy.

* **Post-acquisition shutdown (August 2026):** Following acquisition by Arcade.dev, managed proxy infrastructure (`server.smithery.ai`), API keys, and hosted connection tooling were deprecated and shut down in late 2026.
* **Remaining surface:** `smithery.ai` continues only as a public, non-proxied metadata catalog linking out to direct vendor MCP URLs and Arcade runtime tooling.
* **Copyleft CLI:** The companion CLI (`arcadeai-labs/smithery-cli`) carries `AGPL-3.0`.

---

## Architectural Trade-offs & Limitations

* **Defunct execution plane:** Proxied runtime features that previously distinguished Smithery are shut down.
* **Incompatible license:** `AGPL-3.0` on the CLI conflicts with Sharbh's `MIT` core boundary.
* **SaaS dependency:** The remaining web catalog is proprietary/unverified and cannot be self-hosted or mirrored offline under permissive terms.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically simplified early MCP server discovery before the Official MCP Registry (`modelcontextprotocol/registry`) standardized federated metadata.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and discovery defaults due to the late-2026 proxy shutdown, `AGPL-3.0` copyleft CLI, and proprietary/unverified directory backend.
* **First-party replacement:** Sharbh implements a pure-Rust MCP registry client and offline SQLite sub-registry cache targeting the `Apache-2.0` Official MCP Registry OpenAPI v0.1 specification, paired with `sigstore` provenance verification and immutable CAS FD execution.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never depends on centralized commercial SaaS proxies that can be shut down post-acquisition.
* Never links, vendors, or wraps `AGPL-3.0` CLI tooling inside Sharbh's `MIT` workspace.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
