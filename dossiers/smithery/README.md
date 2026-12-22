# Smithery

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Smithery](https://smithery.ai) *(companion CLI repository removed; HTTP 404 as of 2026-12-21)*
* **Access & License:** Companion CLI (`arcadeai-labs/smithery-cli`, HTTP 404 / removed as of 2026-12-21) **AGPL-3.0**; directory backend proprietary/unverified; managed execution proxy **shut down** in late 2026 (acquired by Arcade.dev in August 2026)
* **Language / Stack:** Hosted SaaS metadata catalog plus TypeScript/Node.js CLI (defunct `server.smithery.ai` proxy plane)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Smithery**
<!-- srx:research:start -->
* **Verified Snapshot:** source `smithery.ai` (Arcade.dev acq. Aug 2026; managed proxy shut down; `arcadeai-labs/smithery-cli` returned HTTP 404) | CLI `AGPL-3.0` | verified `2026-12-21` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | `arcadeai-labs/smithery-cli` carries `AGPL-3.0` network copyleft; excluded from Sharbh. |
| **TUI** | None | No terminal UI ships. |
| **Desktop GUI** | None | No desktop app ships. |
| **IDE** | None | Historical installer hooks targeted early `MCP` clients before proxy shutdown. |
| **Web** | Partial | Operates strictly as a non-proxied public metadata catalog linking to vendor `MCP` URLs. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Post-acquisition shutdown (August-late 2026):** After Arcade.dev acquired Smithery, managed proxy infrastructure (`server.smithery.ai`), Smithery API keys, and hosted connection tooling retired permanently.
* **Directory-only survival:** `smithery.ai` remains a public metadata catalog pointing directly to external vendor-hosted `MCP` endpoints and Arcade tooling.
* **Disqualification rationale:** Three overlapping exclusions apply: defunct managed proxy plane, **`AGPL-3.0`** copyleft CLI, and proprietary/unverified catalog backend.

---

## Core Concepts & Technical Mechanisms

Smithery served as an early `MCP` server registry and hosted proxy plane before Arcade.dev acquired it in August 2026 and shut down `server.smithery.ai` in late 2026.

* **Early `MCP` discovery hub:** Introduced searchable installation manifests (`smithery.yaml`) and hosted remote `MCP` connection strings before `modelcontextprotocol/registry` standardized federated metadata.
* **Legacy proxy architecture (retired):** Previously routed client `MCP` traffic and stored credentials on `server.smithery.ai` before moving away from blind intermediary proxying.
* **Direct-URL shift:** Late-2026 layout sends clients straight to vendor-owned `MCP` URLs (`https://...`) without centralized hosting custody.
* **Copyleft client separation:** Packaged `arcadeai-labs/smithery-cli` under `AGPL-3.0`, isolating it legally from Sharbh's permissive `MIT` Cargo graph.
* **Registry vs. gateway separation:** Ecosystem departure from Smithery proxies reinforces separating metadata discovery (`registry`) from local runtime policy enforcement (`AgentPolicyGate` + `Cedar`).
* **Vendor acquisition discontinuity:** SaaS ownership change ended managed API-key custody and hosted connection paths abruptly.
* **Unverified community metadata:** Listing external repos without mandatory `sigstore` attestations leaves namespace squatting and stale-link exposure.
* **Node.js/TypeScript CLI dependency:** Legacy installer required `npm` runtimes outside pure Rust.

```mermaid
flowchart LR
    Client["MCP Client"] --> Dir["smithery.ai Metadata Catalog (Proprietary)"]
    Dir --> Link["Direct Vendor MCP URL"]
    Client -. "Retired late 2026" .-> Proxy["server.smithery.ai Proxy (Shut Down)"]
    Cli["smithery-cli (AGPL-3.0, Excluded)"] -. "Disqualified" .-> Dir
```

---

## Release Notes and Feature Evolution

* **Pre-acquisition phase:** Shipped `smithery.yaml` manifests, `smithery-cli` (`AGPL-3.0`), and hosted `server.smithery.ai` proxy routing.
* **August 2026 acquisition:** Arcade.dev acquired Smithery and moved hosted tooling toward Arcade surfaces.
* **Late 2026 shutdown (verified `2026-12-20`):** Managed proxy `server.smithery.ai` and API keys shut down; `smithery.ai` remains a direct-link metadata directory only.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `smithery.yaml` | Manifest | Historical `MCP` install metadata | Official `MCP` Registry OpenAPI v0.1 |
| `server.smithery.ai` | Proxy | Shut down late 2026 | Direct zero-proxy local connections |
| Smithery API keys | Auth | Retired post-acquisition | Local OS keychain + per-server creds |
| `smithery-cli` | CLI | `AGPL-3.0` Node.js installer (excluded) | Pure-Rust `MIT` registry client |
| Public web catalog | Web | Links directly to vendor `MCP` URLs | Cached local SQLite + `sigstore` check |

---

## Developer Workflow Analysis

1. **Legacy flow (retired):** Developers installed `MCP` servers via `smithery-cli` and routed calls with credentials through `server.smithery.ai`.
2. **Post-shutdown flow:** Users browse `smithery.ai` for vendor URLs and configure direct client connections manually.
3. **Sharbh approach:** Queries the Official `MCP` Registry (`modelcontextprotocol/registry`), caches metadata in local SQLite, checks `sigstore` provenance, and enforces `Cedar` per-tool policy locally.

---

## Empirical Metrics and Benchmarks

* **Shutdown impact:** Managed proxy uptime dropped to `0%` after late-2026 retirement; historical API-key workflows no longer function.
* **Supply-chain exposure:** Public security analyses cited centralized `MCP` hosting flaws (path-traversal and secret-exposure classes) as structural reasons to leave blind third-party proxies.
* **Directory freshness:** Exact broken-link rate across unverified community listings remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` network copyleft hazard:** Companion CLI (`arcadeai-labs/smithery-cli`) cannot link into, bundle with, or supply copied code for Sharbh's `MIT` workspace.
* **Centralized hosting attack surface:** Historical `MCP` hosting-layer flaws showed how one bug in a shared proxy provider risks exposing connected user secrets across tenants.
* **Platform discontinuation risk (pain point):** Users relying on `server.smithery.ai` API keys faced abrupt migration when Arcade.dev shut down hosted proxying.
* **Unverified catalog provenance:** Listing untrusted community repos without `sigstore` verification enables namespace squatting and malicious tool installs.
* **CVEs and advisories:** Public hosting-layer vulnerability writeups are referenced in GitGuardian supply-chain analyses; specific NVD CVE assignments for `smithery-cli` remain `Unmeasured`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Early `MCP` discovery pioneer (`smithery.yaml`); existing web catalog linking direct vendor URLs. |
| **Weaknesses** | Managed proxy `server.smithery.ai` shut down late 2026; `AGPL-3.0` CLI copyleft; proprietary un-hostable backend; `npm`/Node.js CLI tax. |
| **Opportunities** | Adopting Official `MCP` Registry OpenAPI v0.1 with local SQLite caching and direct zero-proxy connections. |
| **Threats** | `AGPL-3.0` contamination, multi-tenant proxy secret leaks, and namespace squatting on unverified directory listings. |

### Strategic Takeaways

* **SO:** Build pure-Rust `MIT` discovery on the Official `MCP` Registry with local offline caching (`FF-MCP-001`).
* **WO:** Pair every discovered `MCP` server with `sigstore` provenance verification and fail-closed `Cedar` per-tool gating.
* **ST:** Exclude `AGPL-3.0` `smithery-cli` code and templates strictly via `cargo-deny` and review gates.
* **WT:** Never route user credentials or live `MCP` traffic through centralized third-party SaaS proxies.

---

## Competitive Positioning and TCO

| Dimension | `Smithery` (`AGPL-3.0` CLI) | `Official MCP Registry` | `Sharbh` (`srx` Client) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` CLI + closed SaaS | Permissive open spec | `MIT` core (`$0`) | Allowlisted only |
| **Idle Footprint** | Defunct proxy + Node.js CLI | HTTP API / mirrorable | Local SQLite inside `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | `0%` self-hostable backend | Mirrorable metadata | Full cached offline catalog | Local-first |
| **Runtime Status** | Proxy shut down late 2026 | Active open standard | Direct zero-proxy calls | Durable default |
| **Sharbh Status** | **Disqualified** | Standard target | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Developer** | Discover and install trustworthy `MCP` servers. | Broken proxy links and unverified entries. | Low; switch config to direct URLs. | Official Registry + `sigstore` checks. |
| **Compliance Lead** | Exclude `AGPL-3.0` network copyleft tooling. | `smithery-cli` carries `AGPL-3.0`. | Zero; never enters Cargo graph. | Pure-Rust `MIT` registry client. |
| **Security Engineer** | Keep tool credentials off shared SaaS proxies. | Central proxy exposed multi-tenant secrets. | Low; rotate keys and connect directly. | Direct local connections + `Cedar`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Squatted directory entry impersonates official server. | Manual vendor URL review. | Mandatory `sigstore` attestation check. |
| **Tampering** | Altered `smithery.yaml` swaps package target. | None on unverified entries. | Pinned digest + signed registry manifest. |
| **Repudiation** | Disputed `MCP` install origin after incident. | Defunct proxy logs. | Signed local install receipt in `srx-audit.db`. |
| **Information Disclosure** | Shared proxy leaks tenant API keys. | Proxy shut down late 2026. | Zero-proxy direct local credential injection. |
| **Denial of Service** | Vendor shutdown breaks all client configs. | Direct vendor URL shift. | Offline SQLite registry cache in `srxd`. |
| **Elevation of Privilege** | Installed `MCP` tool runs unrestricted host commands. | Client-side prompts. | `srx-sandbox` + fail-closed `Cedar` policy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **SaaS proxy shutdown (`server.smithery.ai`)** | High | Confirmed | All proxied `MCP` clients stop | Connection failure | Connect directly to vendor URLs or local stdio. |
| **`AGPL-3.0` CLI code enters `MIT` workspace** | Critical | Low | License compliance breach | `cargo-deny` / audit | Block PR; keep clean-room `MIT` client. |
| **Namespace-squatted malicious `MCP` entry** | Critical | Medium | Host secret theft or RCE | `sigstore` mismatch | Reject unsigned entries by default. |
| **Multi-tenant proxy secret breach** | Critical | Medium | Cross-user token exposure | Security advisory | Never custody secrets in third-party proxies. |
| **Stale broken directory links** | Low | High | Failed server install | HTTP `404` check | Health-check cache + mark deprecated entries. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Early `MCP` developers, `Claude Desktop` or IDE tool builders, and teams that seek quick hosted server discovery. |
| **Positioning & Messaging** | Positioned first as an `MCP` registry and managed proxy (`server.smithery.ai`), then pivoted after Arcade.dev acquisition to a direct-link metadata directory. |
| **Distribution & Acquisition Channels** | Web catalog at `smithery.ai`, `smithery.yaml` repo manifests, and the legacy `arcadeai-labs/smithery-cli` (`AGPL-3.0`, removed HTTP 404). |
| **Pricing, Packaging & Monetization** | Hosted proxy shut down in late 2026; catalog access stays free online while commercial SaaS terms under Arcade.dev remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve developer browse loop on `smithery.ai` that now routes users straight to vendor `MCP` URLs and Arcade tools. |
| **Ecosystem, Partnerships & Moats** | Acquired by Arcade.dev in August 2026; early `MCP` discovery brand competes against the open `modelcontextprotocol/registry` standard. |
| **Retention, Expansion & Risks** | Proxy shutdown, `AGPL-3.0` CLI risk, proprietary backend opacity, and unverified community listings (`Unmeasured` link rot) drive developer churn. |

### Sharbh Counter-GTM Playbook

* **Clean-room risk-removal wedge:** Target teams stranded by the `server.smithery.ai` proxy shutdown and `AGPL-3.0` CLI exposure with zero-proxy local discovery.
* **Migration to `MIT` pure-Rust crates:** Replace `smithery.yaml` and `smithery-cli` flows with Sharbh's `MIT` Official `MCP` Registry client (`FF-MCP-001`) and local SQLite cache inside `srxd` (`<50 MB`). Add `sigstore` verification and `Cedar` `AgentPolicyGate` checks (`ADR-0001`, `ADR-0004`, `ADR-0007`).
* **Auditability and governance messaging:** Prove that Sharbh keeps tool credentials in OS keychains, logs signed install receipts in `srx-audit.db`, and isolates `AGPL-3.0` code out of the Cargo graph (`ADR-0006`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically proved demand for searchable `MCP` server discovery before the Official `MCP` Registry emerged; late-2026 pivot confirms moving away from blind third-party proxies toward direct endpoints.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and discovery defaults due to `AGPL-3.0` CLI licensing, managed proxy shutdown, and proprietary backend opacity (`ADR-0001`, `ADR-0006`).
* **Federated pure-Rust replacement:** Uses an `MIT` Official `MCP` Registry client (OpenAPI v0.1 + local SQLite cache) with `sigstore` attestation checks, `Cedar` per-tool gating, and direct zero-proxy connections (`ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`, `FF-MCP-001`).
* **Durable offline discovery:** Local cached metadata removes exposure to SaaS acquisitions or proxy shutdowns (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link, vendor, or copy `AGPL-3.0` code from `smithery-cli`.
* Never rely on a centralized third-party proxy exposed to multi-tenant secret leaks or abrupt shutdown.
* Never treat unverified directory entries as trusted `MCP` installs.

---

## Primary Sources

* [Smithery Official Site](https://smithery.ai)
* `arcadeai-labs/smithery-cli` (HTTP 404 / removed as of 2026-12-21; `AGPL-3.0`, Excluded)
* [Official MCP Registry (`modelcontextprotocol/registry`)](https://github.com/modelcontextprotocol/registry)
* [GitGuardian: MCP Hosting Supply-Chain Analysis](https://blog.gitguardian.com)

---

## Cross-References

* [Glama Dossier](../glama/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
