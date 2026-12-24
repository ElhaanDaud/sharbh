# Firecrawl

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [firecrawl/firecrawl](https://github.com/firecrawl/firecrawl) *(transferred from `mendableai/firecrawl`; `firecrawl.dev`)*
* **Access & License:** Open-source copyleft, **AGPL-3.0**
* **Language / Stack:** **TypeScript** API & CLI (`apps/`, `firecrawl-cli/`, `firecrawl-skills/`, `firecrawl-workflows/`, `docker-compose.yaml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Firecrawl** (`firecrawl/firecrawl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `firecrawl/firecrawl` | SPDX `AGPL-3.0` | release `v2.11.0` | stars `222,649` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `npx -y firecrawl-cli@latest scrape https://firecrawl.dev` with zero signup or API key. |
| **TUI** | None | CLI output and JSON/Markdown only. |
| **Desktop GUI** | None | Runs as a local binary, self-hosted server, or cloud API. |
| **IDE** | Partial | Ships `firecrawl-skills/`, `firecrawl-cli-skills/`, and `AGENTS.md` / `CLAUDE.md` integration packs. |
| **Web** | Full | Hosted Firecrawl Cloud and **Alexandria** data catalog (`alexandria.firecrawl.dev`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Three deployment modes:** **Firecrawl Local** (single local binary with Markdown, `MCP` server, and localhost API), **Firecrawl Cloud** (adds search, Interact, Agent, and Alexandria), and **Self-hosting** (`apps/api`, `SELF_HOST.md`).
* **Agent skill packs:** Root tree ships `firecrawl-cli/`, `firecrawl-cli-skills/`, `firecrawl-skills/`, `firecrawl-workflows/`, and `skills/`.
* **Self-host compose:** Uses `docker-compose.yaml` and `SELF_HOST.md`.

---

## Core Concepts and Technical Mechanisms

* **Agent web extraction:** Converts dynamic `JavaScript` web pages into clean `Markdown`, structured `JSON`, and screenshots to trim downstream LLM token waste.
* **Zero-signup CLI entrypoint:** Ships `firecrawl-cli` so operators run `npx -y firecrawl-cli@latest` with the `scrape` subcommand without an API key.
* **Local-first `MCP` bridge:** **Firecrawl Local** exposes a `localhost` HTTP API and `MCP` server binary for direct agent connection without cloud signup.
* **Self-hosted TypeScript stack:** Serves the backend API from `apps/api` inside `apps/` alongside root container manifests in `docker-compose.yaml` and `SELF_HOST.md`.
* **Agent skill distribution:** Packages prompt and integration packs across `firecrawl-skills/`, `firecrawl-cli-skills/`, `firecrawl-workflows/`, `skills/`, `AGENTS.md`, and `CLAUDE.md`.
* **Cloud execution modes:** **Firecrawl Cloud** adds web search, **Interact**, and **Agent** loops on top of single-page scraping (`v2.11.0`).
* **Alexandria structured catalog:** Connects `alexandria.firecrawl.dev` data providers covering company filings, court records, and research papers through one cloud API key.
* **Repository lineage:** Transferred upstream ownership from `mendableai/firecrawl` to `firecrawl/firecrawl` and keeps `firecrawl.dev` as its canonical web domain.
* **SSRF and taint boundary:** Self-hosted crawlers that fetch arbitrary URLs require egress filtering for `169.254.169.254` and `RFC1918` subnets plus untrusted-data framing.
* **Disqualification license gate:** Sharbh excludes `firecrawl/firecrawl` because `AGPL-3.0` requires network-service source disclosure incompatible with Sharbh's `Apache-2.0` core.
* **Clean-room Sharbh replacement:** Sharbh builds pure-Rust extraction inside `srx` and `srxd` under `Landlock` or `Seatbelt` (`ADR-0007`) and logs `SHA-256` receipts in `srx-audit.db` with `ByoProxyInjected` auth.

```mermaid
flowchart LR
    Agent["AI Agent / MCP Host"] --> Mode{"Deployment Mode"}
    Mode --> Local["Firecrawl Local (Binary + MCP)"]
    Mode --> Self["Self-Hosted (apps/api + Docker)"]
    Mode --> Cloud["Firecrawl Cloud + Alexandria"]
    Cloud --> Out["Clean Markdown / JSON / Screenshots"]
    Out --> Lic["Blocked: AGPL-3.0 Copyleft License"]
```

---

## Release Notes and Feature Evolution

* **`v2.11.0` (`2026-06-19`, pushed `2026-12-21`, `222,646` stars, `11,640` forks, `AGPL-3.0`):** Massive web-knowledge platform adding Firecrawl Local single-binary `MCP` mode, zero-signup `firecrawl-cli`, Interact/Agent modes, and Alexandria structured data providers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Service layout:** Houses server code under `apps/`, CLI in `firecrawl-cli/`, workflow templates in `firecrawl-workflows/`, and self-host guides in `SELF_HOST.md`.
* **Container manifest:** Uses root `docker-compose.yaml` for self-hosted deployments.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Sharbh does not copy source code, prompts, templates, or schemas from `firecrawl/firecrawl`.
2. **Upstream quickstart:** External developers run `npx -y firecrawl-cli@latest scrape https://firecrawl.dev` or mount Firecrawl Local over `MCP`.
3. **Cloud scale path:** Teams needing JS-heavy crawling and Alexandria data providers authenticate against Firecrawl Cloud.
4. **Sharbh clean-room alternative:** Build pure-Rust `MIT` HTML-to-Markdown extraction and untrusted-web framing natively inside Sharbh with zero `AGPL-3.0` linkage.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified `AGPL-3.0` license; never linked or benchmarked in-tree).
* **GitHub traction:** `222,646` stars, `11,640` forks, and `1,048` open issues on `firecrawl/firecrawl` (`AGPL-3.0`), release `v2.11.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license risk:** `AGPL-3.0` requires network-service source disclosure and prohibits linking into Sharbh's `Apache-2.0` core.
* **Web SSRF and prompt injection:** Scraping arbitrary dynamic web pages exposes crawlers to SSRF and indirect prompt injection inside fetched HTML/Markdown.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,048` open issues; older tagged release (`2026-06-19`) relative to daily commits; hosted dependency for Alexandria and cloud search.

---

## Architectural Trade-offs and Limitations

* **`AGPL-3.0` barrier vs clean-room `MIT`:** Strong observable UX (`scrape` to clean Markdown + `MCP`), yet legally incompatible with Sharbh core embedding.
* **Node/TypeScript/Docker vs pure Rust:** Self-hosting `apps/api` carries heavier container and memory overhead than a native Rust HTML-to-Markdown extractor.
* **Cloud data lock-in:** Alexandria datasets live strictly inside Firecrawl Cloud rather than open local formats.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`222,646` stars), clean Markdown extraction for dynamic JS pages, Firecrawl Local `MCP` mode, zero-signup CLI test, and Alexandria data providers.
* **Weaknesses:** Excluded `AGPL-3.0` copyleft license, `1,048` open issues, lagging release tag (`2026-06-19`), and cloud-only Alexandria access.
* **Opportunities:** Validates offering a pure-Rust `MIT` HTML-to-Markdown fetcher with token-budget trimming and untrusted-data framing inside `srx`.
* **Threats:** Compliance-strict teams avoid `AGPL-3.0` scraping servers in favor of permissive `MIT` native extractors.

---

## Competitive Positioning and TCO

| Dimension | Firecrawl (`v2.11.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `AGPL-3.0` (copyleft, excluded) | Clean-room `MIT` core |
| Runtime stack | TypeScript / `apps/api` / Docker | Native pure-Rust `srx` |
| Web output | Clean Markdown / JSON / screenshots | Scrubbed Markdown + taint framing |
| SSRF / prompt defense | Caller / server configuration | Egress allowlists + untrusted framing |
| Cloud data catalog | Alexandria (cloud-only) | Optional open `MCP` `Interop` sources |
| Credential storage | API key env / CLI | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Disqualifying `firecrawl` removes `AGPL-3.0` compliance exposure and Docker self-hosting cost while guiding Sharbh's clean-room `MIT` web extractor.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Research engineer:** Wants clean, low-token Markdown extracted from dynamic web pages over CLI or `MCP`.
* **Compliance operator:** Needs permissive `MIT` web-extraction tooling without `AGPL-3.0` copyleft obligations.
* **Security team:** Needs strict SSRF IP blocking and untrusted-data framing on every scraped web page.
* **Switching costs:** Low; Markdown extraction and standard `MCP` interfaces swap cleanly without vendor schema lock-in.

---

## STRIDE Threat Model

| Category | Risk in Firecrawl (`v2.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Redirects lure crawler onto lookalike phishing domains | Show final resolved URL and provenance stamp |
| **Tampering** | Scraped webpage injects hidden prompt instructions | Wrap all web text as untrusted data frames |
| **Repudiation** | Cached extracts obscure fetch timestamp or source | Stamp URL and SHA-256 hash inside `srx-audit.db` |
| **Information Disclosure** | Self-hosted scraper probes private LAN/metadata IPs | Block loopback and RFC1918 egress by default |
| **Denial of Service** | Infinite crawl links exhaust RAM and tokens | Hard depth, byte, and token budget caps |
| **Elevation of Privilege** | Headless browser exploits host runtime | Run extraction inside `Landlock`/`Seatbelt` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Copyleft code copied into `MIT` repo | `AGPL-3.0` license breach | Critical | License audit gate | Disqualify strictly in `dossiers/` |
| Indirect prompt injection in scraped page | Hijacked downstream agent | Critical | Taint labeling | Frame web output as untrusted data |
| SSRF hits cloud metadata (`169.254.169.254`) | IAM credential theft | Critical | Egress IP filter | Deny private/link-local targets by default |
| Large dynamic page bloats context window | Token spike or truncation | Medium | Pre-pack estimator | Trim boilerplate and enforce byte caps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI application developers, research engineers, and agent builders who need dynamic JavaScript web pages converted into token-lean Markdown or JSON. |
| **Positioning & Messaging** | Markets Firecrawl (`AGPL-3.0`, `v2.11.0`, `222,649` stars) as web knowledge infrastructure uniting zero-signup `firecrawl-cli` with cloud scale and structured catalogs. |
| **Distribution & Acquisition Channels** | Acquires developers via GitHub (`222,649` stars, `11,640` forks), `npx -y firecrawl-cli@latest`, `firecrawl-skills/`, `firecrawl-workflows/`, and `firecrawl.dev`. |
| **Pricing, Packaging & Monetization** | Uses an open-core `AGPL-3.0` model: Firecrawl Local (`MCP` binary) and `docker-compose.yaml` self-hosted `apps/api` funnel into paid Firecrawl Cloud (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Lands bottom-up with zero-signup `npx` scrape runs and local `MCP`, then expands teams into cloud search, Interact/Agent modes, and Alexandria (`alexandria.firecrawl.dev`). |
| **Ecosystem, Partnerships & Moats** | Builds moat via `firecrawl-skills/`, `AGENTS.md`/`CLAUDE.md` integration packs, and cloud-exclusive Alexandria data providers (company filings, court records, papers). |
| **Retention, Expansion & Risks** | Faces `AGPL-3.0` copyleft rejection in permissive stacks, `1,048` open issues, Docker self-host weight, SSRF exposure, and indirect prompt injection in scraped payloads. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and stack wedge:** Disqualify `firecrawl/firecrawl` strictly on `AGPL-3.0` copyleft exposure and replace multi-service Docker/TypeScript stacks with zero-container `MIT` Rust extraction.
* **Native pure-Rust migration path:** Deliver fast HTML-to-Markdown conversion, token-budget trimming, and optional open `MCP` or headless-browser `Interop` directly inside `srx` and `srxd` (`ADR-0007`).
* **SSRF and taint governance messaging:** Block loopback and `169.254.169.254` metadata IPs by default under `Landlock` or `Seatbelt` confinement. Pair `ByoProxyInjected` auth with `srx-audit.db` SHA-256 fetch receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes Firecrawl Effective Today

* Proves huge demand (`222,646` stars) for agent-ready web extraction uniting clean Markdown conversion, `MCP` local mode, zero-signup CLI UX, and dynamic JS rendering.

### How Sharbh Outperforms or Uses It

* **Clean-room `MIT` pure Rust:** Replaces `AGPL-3.0` servers with fast, native `MIT` HTML-to-Markdown extraction and optional headless browser `Interop`.
* **SSRF-safe and taint-framed:** Blocks private/metadata IPs by default and labels every fetched web page as untrusted data inside `srxd` (`ADR-0007`).
* **Zero-container footprint:** Runs lightweight web extraction directly inside `srx` with commit-like hash provenance in `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Excluded `AGPL-3.0` copyleft license incompatible with Sharbh's `Apache-2.0` core.
* Heavy multi-service self-hosting stack (`apps/api` + Docker Compose).
* Cloud-only Alexandria lock-in and un-framed scraped web payloads.

---

## Primary Sources

* [firecrawl/firecrawl Repository (AGPL-3.0)](https://github.com/firecrawl/firecrawl)
* [firecrawl/firecrawl Releases](https://github.com/firecrawl/firecrawl/releases)
* [firecrawl/firecrawl Issues](https://github.com/firecrawl/firecrawl/issues)
* [Firecrawl Official Site (firecrawl.dev)](https://firecrawl.dev)

---

## Cross-References

* [Steel Browser Dossier](../steel-browser/README.md)
* [Gitingest Dossier](../gitingest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
