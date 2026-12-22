# Official MCP Registry

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [modelcontextprotocol/registry](https://github.com/modelcontextprotocol/registry)
* **Access & License:** Open-source, **Apache-2.0** *(legacy un-relicensed code **MIT**; non-spec docs **CC-BY-4.0**; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** `OpenAPI` specification (`v0` / `v0.1`), `Go` HTTP server + `PostgreSQL` (`Docker` / `ko`), `server.json` metadata schema, `mcp-publisher` CLI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Official MCP Registry** (`modelcontextprotocol/registry`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/registry` | SPDX `NOASSERTION` | release `v1.8.41` | stars `7,593` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.8.41`, pushed `2026-12-19`):** Upstream maintains `7,585` GitHub stars under mixed licensing (`Apache-2.0`, legacy `MIT`, `CC-BY-4.0` docs; API reports `NOASSERTION`).
* **Contract stabilization (`OpenAPI v0 / v0.1`):** Separates `server.json` discovery metadata from package registries (`npm`, `PyPI`, `Docker Hub`) and remote HTTP endpoints.
* **Namespace verification growth:** Uses reverse-DNS names (`io.github.user/server-name`) backed by `GitHub OAuth`/`OIDC` and DNS/HTTP domain challenges to curb impersonation.
* **Publisher tooling (`mcp-publisher`):** Automates manifest initialization, local schema checks, token authentication, and CI uploads across public and private sub-registries.
* **Scope boundary:** Leaves binary signing, sandboxing, credential vaulting, and egress mediation outside the registry server.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `server.json` `name` / `version` | Manifest | Reverse-DNS identifier and version metadata validated before publish. | Verified reverse-DNS key indexed in local `SQLite` catalog inside `srxd`. |
| `packages` / `remotes` | Manifest | Links to `npm`, `PyPI`, `Docker Hub`, or remote URL transports. | Digest-pinned `CAS-FD` references with `sigstore` bundle verification. |
| `GitHub OIDC` / DNS proof | Auth | Proves namespace ownership before catalog registration. | Verifies `(OIDC issuer, subject, repo)` pins before local trust acceptance. |
| `mcp-publisher` CLI | Publish | Scaffolds, validates, authenticates, and pushes `server.json` records. | Pure-Rust `srx` subcommand speaks the public `OpenAPI v0.1` wire contract. |
| `Go` + `PostgreSQL` / `ko` | Server | Reference self-hosted API server deployed via `Docker Compose` or `ko`. | In-process pure-Rust `SQLite` sub-registry mirror inside `<50 MB` idle `srxd`. |
| `OpenAPI v0 / v0.1` | API | Machine-readable REST schema for federated clients and sub-registries. | Typed pure-Rust HTTP client wrapped behind a first-party Sharbh trait. |

---

## Developer Workflow Analysis

1. **Scaffold and validate:** The publisher writes `server.json` with `mcp-publisher`, declares reverse-DNS names and transports, and validates fields locally.
2. **Prove and publish:** CI submits the manifest with a `GitHub OIDC` token or DNS challenge to `registry.modelcontextprotocol.io` or a private sub-registry.
3. **Discover and inspect:** Clients query the `OpenAPI v0.1` endpoint for server versions, active status, and declared `tools`, `prompts`, and `resources`.
4. **Replace runtime gap in Sharbh:** Instead of executing floating `npx` or `uvx` commands, Sharbh caches metadata in `SQLite`, checks `sigstore` pins, and launches servers through `Cedar` policies and OS sandboxes.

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

## SWOT Analysis

* **Strengths:** Open `Apache-2.0` discovery contract (`OpenAPI v0.1`), reverse-DNS namespace proofs, federated sub-registry design, and broad ecosystem momentum (`7,585` stars at `v1.8.41`).
* **Weaknesses:** Requires `Go` and `PostgreSQL` for self-hosting, ships metadata without runtime verification, and exposes mixed-license `NOASSERTION` SPDX metadata.
* **Opportunities:** Gives Sharbh a clean public wire contract for an offline `SQLite` mirror paired with `sigstore` pinning and `CAS-FD` execution.
* **Threats:** Floating `npx`/`uvx` commands in public manifests enable supply-chain drift, and unsigned listing metadata invites false operator trust.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Weak or misconfigured namespace checks could let attackers claim lookalike server names. | Require verified reverse-DNS `(OIDC issuer, subject, repo)` `sigstore` pins before trust. |
| Tampering | Unpinned `npm`, `PyPI`, or container tags can change after manifest publication. | Resolve artifacts into immutable `CAS-FD` digests and block floating execution paths. |
| Repudiation | Listing updates without client-side transparency logs obscure who published a release. | Record verified catalog snapshots and signature checks inside `srx-audit.db`. |
| Information Disclosure | Remote `MCP` servers declared in `server.json` can exfiltrate workspace tokens if unmediated. | Route outbound calls through host credential-injecting egress proxies with allowlists. |
| Denial of Service | Unbounded queries or `Go`/`PostgreSQL` crashes stall client server discovery. | Serve cached reads from local `SQLite` with offline air-gap continuity. |
| Elevation of Privilege | Discovered servers launched directly inherit host user privileges and environment secrets. | Launch every server behind `AgentPolicyGate`, `Cedar` rules, and `Landlock`/microVM sandboxes. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Official MCP Registry (`v1.8.41`) | Hosted SaaS Directories | Sharbh Pure-Rust Cache (`srxd`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` / legacy `MIT` / `CC-BY-4.0` | Proprietary terms | Core `MIT` clean-room client |
| Self-host stack | `Go` HTTP server + `PostgreSQL` | Closed vendor cloud | In-process `SQLite` inside `srxd` |
| Idle RSS / footprint | Heavy server + DB footprint (`Unmeasured` locally) | Cloud-only SaaS | Target `<50 MB` total `srxd` idle RSS |
| Air-gap / offline mode | Requires local `Go` + `PostgreSQL` cluster | No offline mode | Native offline `SQLite` mirror cache |
| Artifact pinning | Optional; common floating `npx`/`uvx` links | Vendor-dependent | Mandatory `sigstore` + `CAS-FD` pin |
| Operating cost / TCO | DB ops + hosting + external security layer | Seat or gateway pricing | Zero DB ops; local-first runtime |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer (federated governance):** Needs an approved private catalog of `MCP` servers with low hosting cost and zero `PostgreSQL` maintenance overhead.
* **Security team (supply-chain gate):** Needs digest-pinned artifacts, `sigstore` provenance, and `Cedar` policy checks instead of trusting unsigned directory listings.
* **Solo developer (offline discovery):** Needs fast local search over previously inspected servers during air-gapped flights without running containers.
* **Switching friction and migration:** Teams adopt Sharbh's `SQLite` mirror cleanly because it consumes the existing `OpenAPI v0.1` contract without migrating upstream `server.json` files.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Floating runtime hijack | Manifest points to mutable `npx` or `uvx` package tag | Compromised tool code executes locally | Critical | Reject unpinned launches; require immutable `CAS-FD` digest and `sigstore` proof. |
| Local registry outage | Upstream portal unreachable or `PostgreSQL` unavailable | Agent discovery stalls during startup | High | Serve verified last-known snapshot from local `SQLite` cache in offline mode. |
| Namespace impersonation | Typosquatted reverse-DNS name passes casual review | Operator installs untrusted server | High | Display verified `OIDC` issuer/subject pin state and require explicit policy grant. |
| Mixed-license contamination | Repo mixes `Apache-2.0`, `MIT`, and `CC-BY-4.0` files | Compliance scanner flags `NOASSERTION` | Medium | Clean-room implement from public `OpenAPI v0.1` spec; zero copied upstream `Go` code. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `MCP` server authors, platform engineering teams, and `IDE` or `ADE` vendors that need canonical server discovery and federated private sub-registries. |
| **Positioning & Messaging** | Positions as the open, vendor-neutral discovery root (`registry.modelcontextprotocol.io`, `OpenAPI v0/v0.1`) with reverse-DNS `server.json` manifests and `GitHub OIDC` or DNS namespace proofs. |
| **Distribution & Acquisition Channels** | Distributed through `modelcontextprotocol/registry` (`7,593` stars, `v1.8.41`), the public web catalog, `mcp-publisher` CI workflows, and `Docker Compose` or `ko` images. |
| **Pricing, Packaging & Monetization** | Open-source at `$0` under mixed `Apache-2.0`, legacy `MIT`, and `CC-BY-4.0` docs (GitHub API reports `NOASSERTION`); monetization is `None`, while TCO lands on self-hosted `Go` plus `PostgreSQL` ops. |
| **Sales Motion & Adoption Loop** | Standard-driven ecosystem flywheel: maintainers publish `server.json` via `mcp-publisher`, which draws `MCP` clients and enterprise sub-registry deployments on the same `OpenAPI v0.1` contract. |
| **Ecosystem, Partnerships & Moats** | Official `Model Context Protocol` governance, reverse-DNS ownership proofs, and multi-client adoption create a strong catalog-standard moat despite zero runtime sandboxing. |
| **Retention, Expansion & Risks** | Protocol incumbency drives retention. Yet floating `npx` or `uvx` links, absent `sigstore` verification, `NOASSERTION` SPDX noise, and heavy `Go` plus `PostgreSQL` hosting hinder air-gapped use. |

### Sharbh Counter-GTM Playbook

* **Supply-chain & footprint displacement wedge:** Target platform teams blocked by heavy `Go` plus `PostgreSQL` self-host requirements, `NOASSERTION` mixed-license flags, and unpinned floating `npx` or `uvx` server entries.
* **Clean-room `SQLite` migration path:** Implement the public `OpenAPI v0.1` contract inside `<50 MB` `srxd` via an offline `SQLite` mirror and `sigstore` `(OIDC issuer, subject, repo)` pins. Gate execution with `CAS-FD`, `AgentPolicyGate`, `Cedar`, and `Landlock` or microVMs (`ADR-0006`, `ADR-0007`, `ADR-0010`).
* **Crisp counter-messaging:** Frame the upstream portal as an unsigned metadata directory. `MIT` Sharbh turns `OpenAPI v0.1` discovery into zero-DB, cryptographically pinned execution.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Post-Quantum Cryptography ADR](../../adr/0010-pqc.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
