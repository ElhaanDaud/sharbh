# Glama

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Glama](https://glama.ai) | [punkpeye/awesome-mcp-servers](https://github.com/punkpeye/awesome-mcp-servers)
* **Access & License:** **Proprietary** closed-source SaaS (`glama.ai`, freemium and paid workspace tiers; separate community list `awesome-mcp-servers` is `MIT`)
* **Language / Stack:** Closed hosted web registry, automated inspection scanner, and managed SSE / streamable-HTTP reverse-proxy gateway
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Glama**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `punkpeye/awesome-mcp-servers` | SPDX `MIT` | stars `99,430` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | No official open-source local gateway binary ships. |
| **TUI** | None | Web-only directory and workspace administration. |
| **Desktop GUI** | None | Accessed through browser UIs and remote `MCP` URLs. |
| **IDE** | Indirect | IDEs and agents connect to Glama's hosted reverse-proxy `MCP` endpoints. |
| **Web** | Full | Primary directory, A-D server security grades, playground, and OAuth token vaulting portal. |
| **Mobile** | None | Responsive web viewing only. |
| **Tablet** | None | Responsive web viewing only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Automated A-D grading:** Scans public `MCP` repositories to score license metadata, maintenance activity, and heuristic security checks.
* **Managed reverse-proxy gateway:** Routes SSE and streamable-HTTP `MCP` tool calls through Glama servers with hosted OAuth token vaulting, request logging, and per-tool access rules.
* **Disqualification rationale:** Closed-source SaaS gateway and proprietary directory backend violate Sharbh's `MIT` clean-room, auditable, zero-egress boundary.
* **Separate `MIT` community asset:** Creator-maintained `awesome-mcp-servers` stays separate (`MIT`) from the proprietary `glama.ai` platform.

---

## Core Concepts & Technical Mechanisms

Glama (`glama.ai`) is a proprietary closed-source `MCP` directory, automated A-D security grader, and managed reverse-proxy gateway that centralizes OAuth token vaulting and tool routing in multi-tenant SaaS.

* **Unified `MCP` directory:** Indexes public community `MCP` servers with searchable metadata, capability schemas, and quality scores.
* **Opaque A-D grading engine:** Assigns closed-source heuristic grades across license metadata, maintenance signals, and security checks.
* **Managed reverse-proxy gateway:** Routes SSE and streamable-HTTP `MCP` calls through vendor-hosted intermediary servers.
* **Hosted OAuth token vaulting:** Stores user credentials server-side so cloud or browser agents invoke downstream tools indirectly.
* **Multi-tenant workspace RBAC:** Applies per-tool allowlists and request logging strictly inside paid SaaS workspace tiers.
* **Separate `MIT` community list:** `punkpeye/awesome-mcp-servers` remains open-source (`MIT`) independently of `glama.ai`.
* **Zero offline registry cache:** Discovery, grading, and proxying require continuous external cloud connectivity.
* **Centralized proxy blast radius:** Multi-tenant SaaS hosting concentrates OAuth credentials and tool traffic inside one vendor target.
* **Closed heuristic opacity:** Proprietary A-D grades cannot be reproduced offline or checked like `sigstore` attestations and SBOMs.
* **Open federated replacement:** Sharbh queries the Official `MCP` Registry (`OpenAPI v0.1`) into local SQLite with `sigstore`, `osv-scanner`, and `Cedar` `AgentPolicyGate` (`FF-MCP-001`).

```mermaid
flowchart LR
    Agent["Cloud / Local Agent"] --> Proxy["Glama Hosted Reverse Proxy (Proprietary)"]
    Proxy --> Vault["Hosted OAuth Token Vault"]
    Proxy --> Grade["Opaque A-D Grading Engine"]
    Proxy --> Target["Upstream Third-Party MCP Server"]
```

---

## Release Notes and Feature Evolution

* **Platform snapshot (`2026-12-20`):** Closed-source SaaS registry and reverse-proxy gateway (`glama.ai`) with freemium and paid workspace tiers.
* **Ecosystem shift:** Competes with the emerging open `modelcontextprotocol/registry` standard for metadata discovery.
* **Community separation:** `punkpeye/awesome-mcp-servers` continues separately under `MIT`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Public `MCP` catalog | Web | Searchable closed-backend directory | Official `MCP` Registry + SQLite cache |
| A-D security grade | Scanner | Closed heuristic rating | Deterministic `osv-scanner` + `rustsec` + `sigstore` |
| Hosted reverse proxy | Gateway | Routes SSE / streamable-HTTP | Direct local or pinned-egress `srx-mcp` |
| OAuth token vault | Secrets | Stored on third-party SaaS | Local OS keyring + `srx-sandbox` proxy |
| Workspace RBAC | Policy | SaaS multi-tenant allowlists | Local `Cedar` `AgentPolicyGate` |

---

## Developer Workflow Analysis

1. **Discover server:** Developer browses `glama.ai` directory and checks vendor-assigned A-D grades.
2. **Vault credentials:** Team connects downstream OAuth tokens into Glama's hosted SaaS proxy portal.
3. **Proxy tool calls:** Agents invoke remote SSE/streamable-HTTP endpoints passing through Glama servers.
4. **Sharbh approach:** Queries the open Official `MCP` Registry into a local SQLite cache, verifies `sigstore`/SBOM/license attestations locally, and gates direct tool calls inside `Cedar` `AgentPolicyGate` with OS-keyring credentials (`FF-MCP-001`).

---

## Empirical Metrics and Benchmarks

* **Index breadth:** Indexes thousands of public `MCP` servers (`glama.ai/mcp/servers`); exact verified active counts change daily (`Undisclosed` fixed baseline).
* **Grading false-negative rate:** Independent accuracy measurements comparing opaque A-D vendor grades against deterministic `osv-scanner`, `rustsec`, and `sigstore` verification remain `Unmeasured`.
* **Proxy hop latency:** Added round-trip overhead routing local `stdio`/HTTP `MCP` traffic through remote Glama cloud servers remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **High-value centralized proxy risk (pain point):** Routing multi-tenant `MCP` traffic and OAuth credentials through one third-party cloud proxy creates a single blast radius.
* **CVEs and advisories:** No public open-source CVE tracker exists for Glama's closed backend as of `2026-12-20`.
* **Opaque trust scoring (pain point):** Closed A-D grading heuristics cannot be reproduced offline or audited cryptographically.
* **Mandatory cloud egress (pain point):** Breaks `AirgapLocal` and strict-privacy repositories requiring zero third-party proxy hops.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Human-readable `MCP` discovery UX paired with hosted OAuth vaulting eases cloud-only connector setup. |
| **Weaknesses** | Closed proprietary SaaS backend and gateway; opaque A-D grades; centralized multi-tenant secret risk; `0%` offline registry cache; proxy hop latency. |
| **Opportunities** | Delivering transparent, offline-cached Official `MCP` Registry discovery backed by reproducible `sigstore`, SBOM, and `Cedar` gates (`FF-MCP-001`). |
| **Threats** | Multi-tenant proxy breaches exposing vaulted tokens across customers; open registries superseding proprietary directories. |

### Strategic Takeaways

* **SO:** Connect natively to the Official `MCP` Registry (`OpenAPI v0.1`) with local SQLite caching for offline discovery.
* **WO:** Replace opaque A-D grades with reproducible `osv-scanner`, `rustsec`, `cargo-deny`, and `sigstore` checks.
* **ST:** Keep OAuth tokens strictly in local OS keyrings injected by `srx-sandbox` egress proxies—never third-party multi-tenant vaults.
* **WT:** Exclude closed-source intermediary `MCP` proxies permanently from Sharbh core paths.

---

## Competitive Positioning and TCO

| Dimension | `Glama` (SaaS) | `Smithery` (Proxy EOL) | `Sharbh` (`srx-mcp` + Registry) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Proprietary` (freemium/paid) | `AGPL-3.0` CLI / retired proxy | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Remote SaaS proxy hop | Retired (`0%`) | Direct local/pinned `srx-mcp` | Zero proxy hop |
| **Offline / Air-Gap** | `0%` offline | `0%` offline proxy | Local SQLite cache + `AirgapLocal` | Offline-capable |
| **Trust Proof** | Opaque A-D heuristic | Unverified catalog | `sigstore` + SBOM + `Cedar` | Cryptographic audit |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AppSec Engineer** | Vet third-party `MCP` servers reproducibly. | Opaque A-D vendor scores cannot be audited. | Low; open `MCP` manifests. | `sigstore` + SBOM + `osv-scanner`. |
| **Privacy-First Dev** | Run `MCP` tools with zero cloud middleman. | Multi-tenant OAuth vault holds secrets. | Low; direct `MCP` URLs. | OS keyring + direct `srx-mcp`. |
| **Air-Gapped Team** | Discover approved `MCP` servers offline. | SaaS-only directory requires internet. | Zero; local SQLite mirror. | Cached Official `MCP` Registry. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Squatting repo mimics trusted `MCP` server. | Heuristic repo grading. | `sigstore` publisher attestation checks. |
| **Tampering** | SaaS proxy alters `MCP` tool payload in transit. | Vendor-managed TLS. | Direct endpoint connection + zero middleman. |
| **Repudiation** | Disputed tool call logged only in SaaS portal. | Paid workspace logs. | Local immutable `srx-audit.db` receipts. |
| **Information Disclosure** | Multi-tenant proxy breach leaks OAuth tokens. | Hosted vault isolation. | Keep secrets strictly in local OS keyring. |
| **Denial of Service** | Vendor outage blocks all proxied `MCP` tools. | SaaS availability SLA. | Direct local/pinned endpoints stay live. |
| **Elevation of Privilege** | Over-scoped `MCP` tool exceeds intended rights. | Paid SaaS RBAC rules. | Local `Cedar` `AgentPolicyGate` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **SaaS proxy breach leaks OAuth tokens** | Critical | Low | Cross-tenant credential theft | Security notice | Local OS keyring + `srx-proxy --broker`. |
| **False-clean A-D grade masks malware** | High | Medium | Compromised tool installed | Post-install alert | Deterministic SBOM + `osv-scanner` + `Cedar`. |
| **Proxy downtime halts agent tools** | Medium | Medium | Tool calls fail globally | HTTP `5xx` | Direct local/pinned `MCP` connections. |
| **Vendor pricing locks team logs** | Low | Medium | Cost spike or lost audit trail | Renewal invoice | Open local `srx-audit.db` records. |
| **Confused `awesome-mcp-servers` license** | Low | Low | Policy misread | SPDX audit | Treat `MIT` list separately from SaaS. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-first agent developers and workspace admins seeking browsable `MCP` server grades and hosted OAuth connector proxying. |
| **Positioning & Messaging** | Proprietary web `MCP` catalog (`glama.ai`) pairing automated A-D server security grades with a managed SSE and streamable-HTTP reverse-proxy gateway. |
| **Distribution & Acquisition Channels** | Web portal discovery on `glama.ai` reinforced by creator-maintained `punkpeye/awesome-mcp-servers` (`MIT`, `99,430` stars) and IDE URL paste. |
| **Pricing, Packaging & Monetization** | Proprietary closed-source SaaS with freemium discovery and paid multi-tenant workspace RBAC tiers; exact pricing and active server counts remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers find servers via `awesome-mcp-servers` or `glama.ai`, inspect A-D scores, and vault downstream OAuth tokens into Glama's hosted proxy. |
| **Ecosystem, Partnerships & Moats** | Strong top-of-funnel SEO and community distribution linked to the `99,430`-star `awesome-mcp-servers` directory. |
| **Retention, Expansion & Risks** | Multi-tenant OAuth vaulting creates a concentrated cloud breach target, opaque A-D grades resist offline audits, and proxy hops break `AirgapLocal`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Eliminate third-party OAuth vault exposure, closed proxy hops, and opaque A-D grading risk with zero proprietary SaaS dependency (`ADR-0001`, `ADR-0006`).
* **Migration to `MIT` Rust crates:** Query the Official `MCP` Registry (`OpenAPI v0.1`) into local SQLite (`FF-MCP-001`). Run `srx-mcp` via `Cedar`, `srx-proxy --broker`, and `srx-audit.db` (`ADR-0004`, `ADR-0007`).
* **Auditability & governance messaging:** Replace unverified heuristic grades with reproducible `sigstore` publisher attestations, SBOMs, `osv-scanner`, `rustsec`, and `cargo-deny` enforcement offline.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Human-readable `MCP` server grading paired with hosted OAuth vaulting helps cloud-only teams screen third-party connectors quickly.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default `MCP` discovery because both the hosted gateway and directory backend are proprietary SaaS (`ADR-0001`, `ADR-0006`).
* **Local-first pure-Rust replacement:** Pairs a native Official `MCP` Registry client (OpenAPI v0.1 + local SQLite cache) with `sigstore` verification, CI SBOM/license checks, `Cedar` per-tool gating inside `AgentPolicyGate`, and OS-keyring credential injection in the `srx-sandbox` host egress proxy (`ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`, `FF-MCP-001`).
* **Zero intermediary cloud hop:** Direct local or pinned-egress connections eliminate third-party proxy exposure and keep offline caches usable (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never route local tool calls or OAuth tokens through a closed-source multi-tenant SaaS proxy.
* Never substitute opaque vendor A-D grades for reproducible local SBOM, license, and `sigstore` checks.
* Never copy proprietary Glama code, grading prompts, or schemas.

---

## Primary Sources

* [Glama Official Site](https://glama.ai)
* [Official MCP Registry (`modelcontextprotocol/registry`)](https://github.com/modelcontextprotocol/registry)
* [punkpeye/awesome-mcp-servers (`MIT`)](https://github.com/punkpeye/awesome-mcp-servers)

---

## Cross-References

* [Smithery Dossier](../smithery/README.md)
* [Sigstore Dossier](../sigstore/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
