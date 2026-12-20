# Smithery

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Smithery](https://smithery.ai) | [arcadeai-labs/smithery-cli](https://github.com/arcadeai-labs/smithery-cli)
* **Access & License:** Companion CLI (`arcadeai-labs/smithery-cli`) **AGPL-3.0**; directory backend proprietary/unverified; managed execution proxy **shut down** in late 2026 (acquired by Arcade.dev in August 2026)
* **Language / Stack:** Hosted SaaS metadata catalog plus TypeScript/Node.js CLI (defunct `server.smithery.ai` proxy plane)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Smithery**
<!-- srx:research:start -->
* **Verified Snapshot:** source `smithery.ai` (Arcade.dev acq. Aug 2026; managed proxy shut down) | CLI `AGPL-3.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | `arcadeai-labs/smithery-cli` carries `AGPL-3.0` network copyleft; excluded from Sharbh. |
| **TUI** | None | No terminal UI ships. |
| **Desktop GUI** | None | No desktop app ships. |
| **IDE** | None | Historical installer hooks targeted early MCP clients prior to proxy shutdown. |
| **Web** | Partial | Operates strictly as a non-proxied public metadata catalog linking to vendor MCP URLs. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Post-acquisition shutdown (August-late 2026):** Following Arcade.dev's acquisition of Smithery, managed proxy infrastructure (`server.smithery.ai`), Smithery API keys, and hosted connection tooling were deprecated and retired.
* **Directory-only survival:** `smithery.ai` remains a public metadata catalog pointing directly to external vendor-hosted MCP endpoints and Arcade tooling.
* **Disqualification rationale:** Three overlapping exclusions apply — defunct managed proxy plane, **`AGPL-3.0`** copyleft CLI, and proprietary/unverified catalog backend.

---

## Core Concepts and Technical Mechanisms

* **Early MCP discovery hub:** Pioneered searchable installation manifests (`smithery.yaml`) and hosted remote MCP connection strings before `modelcontextprotocol/registry` standardized federated metadata.
* **Legacy proxy architecture (retired):** Previously routed client MCP traffic and stored credentials on `server.smithery.ai` before transitioning away from blind intermediary proxying.
* **Direct-URL shift:** Late-2026 architecture directs clients straight to vendor-owned MCP URLs (`https://...`) without centralized hosting custody.
* **Copyleft client separation:** Packaged `arcadeai-labs/smithery-cli` under `AGPL-3.0`, isolating it legally from Sharbh's permissive `MIT` Cargo graph.
* **Registry vs. gateway separation:** Industry migration away from Smithery proxies reinforces separating metadata discovery (`registry`) from local runtime policy enforcement (`AgentPolicyGate` + `Cedar`).

```mermaid
flowchart LR
    Client["MCP Client"] --> Dir["smithery.ai Metadata Catalog (Proprietary)"]
    Dir --> Link["Direct Vendor MCP URL"]
    Client -. "Retired late 2026" .-> Proxy["server.smithery.ai Proxy (Shut Down)"]
    Cli["smithery-cli (AGPL-3.0, Excluded)"] -. "Disqualified" .-> Dir
```

---

## Empirical Metrics and Benchmarks

* **Shutdown impact:** Managed proxy uptime dropped to `0%` upon late-2026 retirement; historical API-key workflows no longer function.
* **Supply-chain exposure metrics:** Public security analyses cited centralized MCP hosting flaws (path-traversal / secret-exposure classes) as structural drivers behind moving off blind third-party proxies.
* **Directory freshness:** Exact broken-link rate across unverified community listings remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` network copyleft hazard:** Companion CLI (`arcadeai-labs/smithery-cli`) cannot link into, bundle with, or supply copied code for Sharbh's `MIT` workspace.
* **Centralized hosting attack surface:** Historical MCP hosting-layer flaws demonstrated how a single bug in a shared proxy provider risks exposing connected user secrets across tenants.
* **Platform discontinuation risk:** Users relying on `server.smithery.ai` API keys faced abrupt migration when Arcade.dev shut down hosted proxying.
* **Unverified catalog provenance:** Listing untrusted community repos without `sigstore` verification enables namespace squatting and malicious tool installs.

---

## Architectural Trade-offs and Limitations

* **Defunct runtime value:** Core managed execution features are gone.
* **Proprietary catalog lock-in:** Cannot mirror or self-host the directory backend offline under permissive terms.
* **Node.js/TS CLI footprint:** Legacy installer depended on npm runtimes outside pure Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically proved demand for searchable MCP server discovery before the Official MCP Registry emerged; late-2026 pivot confirms moving away from blind third-party proxies toward direct endpoints.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and discovery defaults due to `AGPL-3.0` CLI licensing, managed proxy shutdown, and proprietary backend opacity (`ADR-0001`, `ADR-0006`).
* **Federated pure-Rust replacement:** Uses an `MIT` Official MCP Registry client (OpenAPI v0.1 + local SQLite cache) with `sigstore` attestation checks, `Cedar` per-tool gating, and direct zero-proxy connections (`ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`, `FF-MCP-001`).
* **Durable offline discovery:** Local cached metadata eliminates vulnerability to SaaS acquisitions or proxy shutdowns (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link, vendor, or copy `AGPL-3.0` code from `smithery-cli`.
* Never rely on a centralized third-party proxy vulnerable to multi-tenant secret exposure or abrupt shutdown.
* Never treat unverified directory entries as trusted MCP installs.

---

## Primary Sources

* [Smithery Official Site](https://smithery.ai)
* [arcadeai-labs/smithery-cli (`AGPL-3.0`, Excluded)](https://github.com/arcadeai-labs/smithery-cli)
* [Official MCP Registry (`modelcontextprotocol/registry`)](https://github.com/modelcontextprotocol/registry)
* [GitGuardian: MCP Hosting Supply-Chain Analysis](https://blog.gitguardian.com)

---

## Cross-References

* [Glama Dossier](../glama/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
