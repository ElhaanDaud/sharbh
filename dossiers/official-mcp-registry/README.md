# Official MCP Registry

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [modelcontextprotocol/registry](https://github.com/modelcontextprotocol/registry)
* **Access & License:** Open-source, **Apache-2.0** *(legacy un-relicensed code **MIT**; non-spec docs **CC-BY-4.0**; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** `OpenAPI` specification (`v0` / `v0.1`), `Go` HTTP server + `PostgreSQL` (`Docker` / `ko`), `server.json` metadata schema, `mcp-publisher` CLI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Official MCP Registry** (`modelcontextprotocol/registry`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/registry` | SPDX `NOASSERTION` | release `v1.8.41` | stars `7,585` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Official `MCP` Registry (`v1.8.41`) is the canonical federated metadata catalog (`registry.modelcontextprotocol.io`) for publishing and discovering Model Context Protocol servers across public and private enterprise ecosystems.

* **Decoupled metadata catalog:** Stores `server.json` manifests mapping server names, versions, and transports to upstream hosts (`npm`, `PyPI`, `Docker Hub`, or remote URLs)—never hosting raw executable code itself.
* **`OpenAPI` v0 / v0.1 contract:** Publishes machine-readable REST schemas so independent clients, aggregators, and private registries stay wire-compatible.
* **Verified namespace ownership:** Uses reverse-DNS identifiers (such as `io.github.user/server-name`) proved via `GitHub OAuth`/`OIDC` or domain DNS/HTTP verification to curb typosquatting.
* **Discovery and query APIs:** Lets `MCP` clients query server versions, active status, capability declarations (`tools`, `prompts`, `resources`), and exact connection transports programmatically.
* **Publisher CLI (`mcp-publisher`):** Initializes `server.json` templates, validates schemas locally, handles auth tokens, and automates release publishing in CI.
* **Federated sub-registry model:** Enables organizations to self-host private internal sub-registries speaking the identical `OpenAPI` contract to curate and whitelist approved servers.
* **Go + `PostgreSQL` reference server:** Ships as a containerized `Go` API service backed by `PostgreSQL`, built with `Docker Compose` or `ko`.
* **License transition (`Apache-2.0`):** Moved new code and contributions to `Apache-2.0`, while older un-relicensed files remain `MIT` and non-spec documentation uses `CC-BY-4.0`.
* **Discovery without execution:** Intentionally excludes runtime sandboxing, credential vaulting, egress mediation, or cryptographic binary signing.
* **Ecosystem replacement for closed directories:** Provides an open, neutral root replacing proprietary SaaS proxies or closed third-party directories.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `mcp-publisher` CLI scaffolds, validates, authenticates, and publishes `server.json` entries. |
| TUI | None | REST API and JSON outputs only. |
| Desktop GUI | None | No desktop app. |
| IDE | Partial | Consumed indirectly by IDEs/ADEs querying `registry.modelcontextprotocol.io` APIs. |
| Web | Full | Public web catalog and OpenAPI docs hosted at `registry.modelcontextprotocol.io`. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Manifest filename (`server.json`):** Declares canonical reverse-DNS `name`, `version`, `packages`, `remotes`, and transport metadata validated before upload.
* **Container tooling:** Upstream builds images with `ko` and provides `docker-compose` stacks pairing the `Go` registry binary with `PostgreSQL`.
* **Namespace auth proofs:** Supports `GitHub` OIDC/OAuth tokens and DNS/HTTP domain ownership challenges before namespace claims.
* **Unpinned-install risk:** Many published `server.json` snippets reference floating `npx` or `uvx` invocations without immutable digests—requiring client-side pinning and signature checks.

---

## Architecture

```mermaid
flowchart LR
  Pub["Maintainer CI (mcp-publisher + server.json)"] --> Auth["Namespace Proof (GitHub OIDC / DNS)"]
  Auth --> API["MCP Registry API (Go + OpenAPI v0.1)"]
  API --> PG["PostgreSQL Metadata Store"]
  API --> Sub["Private Org Sub-Registries"]
  API --> Client["MCP Client / Sharbh Rust Cache (SQLite)"]
  Client --> Sig["sigstore Pinning + CAS-FD Execution"]
```

* Separating metadata discovery from package hosting lets Sharbh replace `Go` + `PostgreSQL` locally with a tiny pure-Rust `OpenAPI v0.1` client and `SQLite` mirror.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `7,585` GitHub stars, release `v1.8.41`, pushed `2026-12-19`, GitHub API SPDX `NOASSERTION` (`Apache-2.0` / legacy `MIT` / `CC-BY-4.0`).
* **Local footprint contrast:** Running `Go` + `PostgreSQL` locally far exceeds Sharbh's `<50 MB` idle `srxd` budget, whereas a local `SQLite` catalog cache fits effortlessly in-process.
* **Benchmark note:** Sharbh contains no measured query-latency benchmark comparing `modelcontextprotocol/registry` `v1.8.41` against Sharbh's local `SQLite` cache.

---

## Architectural Trade-offs, Security & User Pain Points

* **Metadata-only trust gap:** Registry presence alone does not guarantee artifact integrity, vulnerability status, or safe execution without `sigstore` verification and digest pinning.
* **Heavy `Go` + `PostgreSQL` stack:** Deploying the reference server locally or on laptops is disproportionate for solo offline developers or small air-gapped caches.
* **Floating `npx` / `uvx` exposure:** Registry entries encouraging unpinned runtime downloads open supply-chain attacks if executed directly without hash locks.
* **Zero runtime isolation:** Provides no sandboxing, OAuth token vaulting, egress allowlists, or per-tool `Cedar` policy checks.
* **Mixed-license SPDX noise:** GitHub API returns `NOASSERTION` due to `Apache-2.0`, legacy `MIT`, and `CC-BY-4.0` files living together in one repository.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Open `Apache-2.0` federated discovery standard independent of proprietary SaaS proxies or closed directories.
* Clean `OpenAPI v0.1` contract separates catalog metadata from client runtime, policy, and sandboxing layers.
* Reverse-DNS namespace verification curbs basic publisher impersonation.

### How Sharbh Outperforms or Uses It
* **Pure-Rust client and `SQLite` sub-registry cache:** Clean-room implements an `OpenAPI v0.1` client and offline mirror cache directly in Rust backed by local `SQLite` inside `<50 MB` idle `srxd`—eliminating `Go` and `PostgreSQL` entirely.
* **Cryptographic verification before launch:** Pairs registry entries with `sigstore` bundle checks pinning `(OIDC issuer, subject, repo)` and immutable `CAS-FD` execution, blocking mutable-path TOCTOU and floating `npx`/`uvx` commands.
* **Policy-gated execution plane:** Launches discovered servers strictly behind `AgentPolicyGate`, Z3-analyzable `Cedar` policies, OS sandboxing (`Landlock`/microVM), and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Go` or `PostgreSQL` requirement for local discovery or air-gapped sub-registry caching.
* No treating unsigned listing metadata as an implicit trust root.
* Zero copied upstream `Go` server code; built strictly from the public `OpenAPI v0.1` wire contract.

---

## Primary Sources

* [modelcontextprotocol/registry GitHub repository](https://github.com/modelcontextprotocol/registry)
* [Official MCP Registry portal](https://registry.modelcontextprotocol.io/)
* [modelcontextprotocol/registry releases (v1.8.41)](https://github.com/modelcontextprotocol/registry/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
