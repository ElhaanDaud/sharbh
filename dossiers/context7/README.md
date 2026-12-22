# Context7 (`upstash/context7`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [upstash/context7](https://github.com/upstash/context7)
* **Access & License:** **Mixed** — client, CLI, and MCP wrapper (`@upstash/context7-mcp`) are **`MIT`**; hosted documentation index backend is **Proprietary** (**Upstash SaaS**)
* **Language / Stack:** **TypeScript / Node.js** MCP client (`stdio` / `HTTP`) querying Upstash's remote documentation API
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Context7** (`upstash/context7`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `upstash/context7` | SPDX `MIT` | release `@upstash/context7-mcp@4.9.15` | stars `66,767` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Context7 (`upstash/context7`) is an Upstash MCP server that injects up-to-date, version-specific library documentation and code snippets directly into coding-agent prompts, cutting hallucinated deprecated APIs.

* **Two core MCP tools:** Exposes `resolve-library-id` and `get-library-docs` (aliased as `query-docs` in some client builds) over MCP.
* **`resolve-library-id` lookup:** Accepts required `libraryName` (e.g., `Next.js`) and `query` parameters to return exact Context7 IDs (`/owner/repo` or `/owner/repo/version`).
* **`get-library-docs` retrieval:** Takes `context7CompatibleLibraryID` / `libraryId`, optional `topic` (e.g., `"routing"`, `"hooks"`), and `tokens` budget.
* **Token-budget floor (`1000`–`5000`):** Defaults `tokens` to `5000` and clamps values below `1000` automatically up to `1000`.
* **Dual transport (`--transport`):** Supports local `stdio` (default via `npx -y @upstash/context7-mcp`) and remote `HTTP` endpoints.
* **CLI auth precedence:** `--api-key <KEY>` overrides `CONTEXT7_API_KEY`; the server does not auto-parse `.env` files.
* **Corporate proxy awareness:** Detects standard `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY`, and `http_proxy` environment variables automatically.
* **Client-wide compatibility:** Drop-in `.mcp.json` / `.cursor/mcp.json` support across Cursor, Windsurf, Claude Code, and VS Code.
* **Thin MIT wrapper design:** Keeps local JS code minimal while offloading crawling, chunking, ranking, and version storage to Upstash's remote index.
* **Metadata-egress trade-off:** Every `resolve-library-id` call reveals which libraries, versions, and engineering queries a developer works on to Upstash SaaS.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Wrapper (`npx`) | Launches `@upstash/context7-mcp` stdio/HTTP MCP server via Node.js. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | MCP target | Plugs into Cursor, Windsurf, Claude Code, and VS Code via MCP JSON config. |
| Web | SaaS backend | Upstash hosted docs catalog (`context7.com`); no IDE workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI flags:** `--api-key <KEY>` (precedence over env var) and `--transport <stdio|http>`.
* **Environment variables:** `CONTEXT7_API_KEY` (explicit shell/MCP `env` block required; no `.env` autoload), `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY`, `http_proxy`.
* **Default token clamp:** `tokens` defaults to `5000` with minimum floor `1000`.

---

## Architecture

```mermaid
flowchart LR
    Agent["Sharbh srx-agent (Internet-Relay Only)"] --> Gate["AgentPolicyGate (Low TrustRank Tag)"]
    Gate --> Proxy["Host Egress Proxy (Sealed CONTEXT7_API_KEY)"]
    Proxy --> MCP["@upstash/context7-mcp (MIT Wrapper v4.9.15)"]
    MCP --> Tool1["resolve-library-id / get-library-docs"]
    Tool1 --> SaaS["Upstash Proprietary Hosted Docs Index"]
    Airgap["Airgap-Local Mode"] -. "Blocked (Use Local rustdoc / CARGO_HOME)" .-> Gate
```

---

## Release Notes and Feature Evolution

* **`@upstash/context7-mcp@4.9.15` (`pushed 2026-12-18`, `66,705` stars, `MIT` client over proprietary Upstash SaaS index):** Ships `resolve-library-id` and `get-library-docs` (`query-docs`) MCP tools over `stdio` and `HTTP` transports with `1000`–`5000` token clamps.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Env / Parameter | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Auth precedence** | `--api-key <KEY>` over `CONTEXT7_API_KEY` | Explicit config required; no `.env` autoload | Host-sealed egress proxy secret |
| **Transport mode** | `--transport <stdio\|http>` | Defaults to local `stdio` MCP | Pinned `Internet-Relay` MCP only |
| **Proxy env vars** | `HTTPS_PROXY`, `HTTP_PROXY` (and lowercase) | Routes outbound Upstash HTTPS calls | Sharbh fail-closed egress proxy |
| **Token budget** | `tokens` parameter | Defaults to `5000`; clamps below `1000` up to `1000` | Context budget gate (`srx-agent`) |
| **Lookup filters** | `libraryName`, `query`, `topic` | Resolves `/owner/repo/version` docs IDs | Offline `srx-index.db` `rustdoc` fallback |

---

## Developer Workflow Analysis

1. **Pin MCP client:** Developer registers a pinned `@upstash/context7-mcp` version in MCP config with `CONTEXT7_API_KEY`.
2. **Resolve library ID:** Agent calls `resolve-library-id` with `libraryName` and `query` to retrieve an exact versioned library ID.
3. **Fetch bounded docs:** Agent calls `get-library-docs` with optional `topic` and `tokens` (`1000`–`5000`) to avoid prompt bloat.
4. **Offline fallback:** Under `Airgap-Local`, Sharbh blocks outbound Upstash calls and searches local `rustdoc` and `CARGO_HOME` sources.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** `@upstash/context7-mcp@4.9.15` holds `66,705` GitHub stars with active commits pushed `2026-12-18`.
* **Token defaults:** `get-library-docs` caps output at `5,000` tokens by default with a `1,000`-token minimum floor.
* **Measured runtime benchmarks:** Upstream publishes no reproducible API-hallucination reduction percentages or p95 network latency percentiles across languages (`unmeasured` offline fallback parity).

---

## Architectural Trade-offs, Security & User Pain Points

* **Offline / `Airgap-Local` failure:** Despite the `MIT` client wrapper license, Context7 requires outbound HTTPS to Upstash's proprietary hosted index—dead offline.
* **Dependency & query telemetry leakage:** Reveals internal crate/library names, target versions, and topic queries to an external SaaS provider.
* **Prompt-injection surface:** Third-party scraped documentation injected verbatim into prompts carries indirect prompt-injection risk if not tagged low `TrustRank`.
* **MIT-wrapper licensing illusion:** Teams frequently assume the `MIT` GitHub badge implies a self-hostable open-source documentation backend.
* **Node.js `npx` supply-chain churn:** Unpinned `npx -y @upstash/context7-mcp` pulls execute fresh remote JS code outside pinned SBOM checks.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Popular `MIT` MCP client (`@upstash/context7-mcp@4.9.15`, `66,705` stars), clean `resolve-library-id` / `get-library-docs` tools, `1000`–`5000` token clamps, and proxy env support. |
| **Weaknesses** | Hosted Upstash SaaS backend is proprietary (dead offline/`Airgap-Local`), leaks library/query metadata, and unpinned `npx -y` creates supply-chain churn. |
| **Opportunities** | Offer opt-in pinned `Internet-Relay` `Interop` through Sharbh's host egress proxy (`CONTEXT7_API_KEY` sealed) while indexing `rustdoc` and `CARGO_HOME` offline in `srx-index.db`. |
| **Threats** | `MIT` GitHub badge misleads teams expecting a self-hostable backend; third-party scraped docs injected verbatim carry indirect prompt-injection risk. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Context7` (`@upstash/context7-mcp`)** | `MIT` client + proprietary Upstash SaaS backend (pricing `Undisclosed` in dossier) | Versioned remote library docs lookup over `stdio`/`HTTP` MCP. | Requires outbound HTTPS; leaks query/library metadata. |
| **`Sharbh srx-index.db`** | `MIT` (`$0` core software) | Offline `rustdoc`, `CARGO_HOME`, and vendored repo doc search. | Zero egress or SaaS dependency; covers local/vendored docs. |
| **Static local markdown / `llms.txt`** | Open repo docs (`$0`) | Simple zero-network reference files. | Manual maintenance and no ranked topic retrieval. |

* **Operational TCO:** Client wrapper is free (`MIT`); SaaS tier pricing, API-hallucination reduction percentages, and p95 latency percentiles remain `Undisclosed` or `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Framework Developer Persona:** Resolves versioned IDs (`/owner/repo/version`) with `resolve-library-id` to reduce deprecated API hallucinations.
* **Enterprise Proxy Operator:** Routes `CONTEXT7_API_KEY` traffic cleanly through `HTTPS_PROXY`/`HTTP_PROXY` with pinned versions.
* **Offline / Airgap Rust Engineer:** Uses `srx-index.db` over local `rustdoc` and `CARGO_HOME` with zero SaaS telemetry leakage.
* **Switching costs:** Low because `.mcp.json` / `.cursor/mcp.json` definitions swap cleanly to pinned versions or local `srx-index.db` tools.

---

## STRIDE Threat Model

| Threat | Mechanism in `Context7` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned `npx -y @upstash/context7-mcp` executes tampered remote packages. | Pin exact versions and checksums inside user-global config; block implicit `npx`. |
| **Tampering** | Third-party scraped docs carry indirect prompt injections into agent context. | Tag all returned snippets low `TrustRank` before prompt ingestion. |
| **Repudiation** | Remote doc index updates silently without pinning local retrieved snapshots. | Record retrieved library ID, version, and token budget in task logs. |
| **Information Disclosure** | `resolve-library-id` reveals internal dependencies and queries to Upstash SaaS. | Block completely under `Airgap-Local`; opt-in `Internet-Relay` only. |
| **Denial of Service** | Oversized docs bloat prompts or Upstash outage stalls lookup loops. | Enforce `1000`–`5000` token clamps and local `rustdoc`/`CARGO_HOME` fallback. |
| **Elevation of Privilege** | `--api-key` passed in shell history or `.env` leaks into untrusted workers. | Seal `CONTEXT7_API_KEY` strictly inside the host egress proxy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Offline / `Airgap-Local` lookup fails** | Medium | High | Egress block / timeout | Fall back to local `srx-index.db` (`rustdoc` + `CARGO_HOME`). |
| **Dependency / query metadata leaks to SaaS** | Medium | High | `Internet-Relay` policy review | Keep opt-in only; disable under `Airgap-Local`. |
| **Indirect prompt injection via fetched docs** | High | Medium | `TrustRank` policy check | Tag external docs low `TrustRank`; block privileged tool calls. |
| **Unpinned `npx -y` pulls bad npm release** | High | Low | Supply-chain audit failure | Require explicit version and checksum pinning. |
| **Misunderstood `MIT` wrapper vs. SaaS backend** | Low | Medium | Compliance / architecture audit | Document mixed license boundary clearly inside dossier and config. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Framework developers using `Cursor`, `Windsurf`, `Claude Code`, or `VS Code` who want fresh versioned library docs without hallucinated deprecated APIs. |
| **Positioning & Messaging** | Markets `Context7` (`@upstash/context7-mcp@4.9.15`, `66,767` stars) as instant version-specific doc injection (`resolve-library-id` plus `get-library-docs` within `1000`–`5000` tokens). |
| **Distribution & Acquisition Channels** | Distributes as a one-line `npx -y @upstash/context7-mcp` `.mcp.json` snippet on GitHub (`upstash/context7`) backed by `context7.com` SaaS. |
| **Pricing, Packaging & Monetization** | Pairs an `MIT` TypeScript `MCP` wrapper with a proprietary `Upstash` hosted docs index requiring `CONTEXT7_API_KEY` (`Undisclosed` exact paid SaaS tiers in dossier). |
| **Sales Motion & Adoption Loop** | Zero-friction PLG: developers paste `npx` into `.mcp.json`, verify `HTTPS_PROXY` compatibility in enterprise setups, and authenticate `CONTEXT7_API_KEY` for scale. |
| **Ecosystem, Partnerships & Moats** | Captures massive `IDE` mindshare via Upstash's curated versioned index, creating a misconception that the `MIT` repo includes a self-hostable backend. |
| **Retention, Expansion & Risks** | Risks `Airgap-Local` failure (`0%` offline), query/dependency metadata leaks to `Upstash`, unpinned `npx -y` supply-chain churn, and indirect prompt injection. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Offer `Context7` strictly as an opt-in pinned `Internet-Relay` `MCP` target (`srx-agent`), keeping outbound calls routed through Sharbh's host egress proxy with `CONTEXT7_API_KEY` sealed on host.
* **Zero-lock-in land-and-expand:** Block `Context7` automatically under `Airgap-Local`, tag remote snippets low `TrustRank` behind `AgentPolicyGate`, and serve local `rustdoc`, `CARGO_HOME`, and vendored repo docs offline from `srx-index.db`.
* **Boundary messaging:** Enjoy `Context7` on open `Internet-Relay` tasks when desired without mistaking an `MIT` client wrapper for a self-hostable offline documentation plane.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* High-signal versioned docs lookup with tight `tokens` ceilings (`1,000`–`5,000`) keeping coding agents aligned with fast-moving frameworks.

### How Sharbh Outperforms or Uses It

* **Opt-in remote MCP `Interop`:** Blocked completely under `Airgap-Local`; when enabled explicitly under `Internet-Relay`, pinned versions run through Sharbh's host egress proxy (`CONTEXT7_API_KEY` sealed on host) and tag all returned snippets low `TrustRank`.
* **Zero-egress local doc indexing:** `srx-index.db` indexes local `rustdoc`, `CARGO_HOME` crate sources, and vendored repo docs offline with zero SaaS dependency or metadata leaks.
* **Zero implicit `npx` pulls:** Pins versions and checksums explicitly inside user-global config.

### Structural Weaknesses Sharbh Refuses to Inherit

* Treating an `MIT` MCP client wrapper as proof of an open-source, offline-capable backend.
* Granting externally fetched third-party documentation high `TrustRank` capable of invoking privileged tools.

---

## Primary Sources

* [upstash/context7 GitHub repository](https://github.com/upstash/context7)
* [Context7 official website and docs](https://context7.com/docs)
* [Upstash Context7 announcement blog](https://upstash.com/blog/context7-llmtxt-cursor)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
