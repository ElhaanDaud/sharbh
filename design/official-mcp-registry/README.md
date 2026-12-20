# Official MCP Registry

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [modelcontextprotocol/registry](https://github.com/modelcontextprotocol/registry)
* **Access & License:** **Apache-2.0** *(legacy un-relicensed code remains MIT; non-spec docs CC-BY-4.0)*
* **Language / Stack:** OpenAPI specification (v0 / v0.1); Go + PostgreSQL reference server (`modelcontextprotocol/registry`, Docker / `ko` builds)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Official MCP Registry** (`modelcontextprotocol/registry`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/registry` | SPDX `NOASSERTION` | release `v1.8.41` | stars `7,585` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Official MCP Registry provides the canonical metadata catalog (`registry.modelcontextprotocol.io`) for discovering Model Context Protocol servers across public and private ecosystems.

* **Decoupled discovery plane:** Publishes OpenAPI-backed REST metadata (v0 / v0.1) separating server discovery (package coordinates, transport types, repository metadata, versions) from execution, sandboxing, and credential management.
* **Federated topology:** Supports public root discovery plus private organizational sub-registries implementing the same OpenAPI contract.
* **Reference implementation:** Ships as a Go HTTP service backed by PostgreSQL, deployed via Docker or `ko`.

---

## Architectural Trade-offs & Limitations

* **Metadata only:** Provides no runtime isolation, OAuth token vaulting, egress control, or per-tool policy enforcement.
* **Heavy reference server footprint:** Running a Go server plus PostgreSQL is excessive for a single-user local-first desktop/CLI ADE or an offline enterprise cache.
* **No built-in trust enforcement:** Listing metadata alone does not guarantee artifact integrity or safe installation without signature verification and pinned digests.
* **Risk of unpinned installs:** Common registry instructions suggest `npx` or `uvx` invocations without immutable hashes, creating supply-chain exposure.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Establishes an open, Apache-2.0 federated discovery standard independent of proprietary SaaS directories (such as Smithery's defunct proxy or closed Glama).
* Separates catalog metadata from execution so clients can substitute their own security, caching, and runtime layers.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Sharbh implements a clean-room Rust registry client and offline private sub-registry cache against the public OpenAPI v0.1 specification, eliminating Go and PostgreSQL entirely.
* **Local SQLite cache with zero daemon overhead:** Sub-registry entries and resolved digests live inside Sharbh's local SQLite metadata store within the `<50 MB` idle `srxd` footprint, enabling offline search and air-gapped mirrored catalogs.
* **Verification before execution:** Catalog entries are paired with offline/online `sigstore` bundle verification pinning `(OIDC issuer, subject, repo)` and immutable content-addressed file descriptor (CAS FD) execution, blocking mutable-path TOCTOU and unpinned `npx`/`uvx` commands.
* **Policy-gated runtime:** Discovered servers run behind a single `AgentPolicyGate` hop with Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* Refuses to bundle or require Go or PostgreSQL for local discovery and private sub-registry caching.
* Refuses to treat registry listing metadata as a trust root without cryptographic provenance (`sigstore`) and digest pinning.
* Refuses to copy upstream Go server code; Sharbh builds strictly from the public OpenAPI v0.1 wire specification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
