# LiteLLM

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [BerriAI/litellm](https://github.com/BerriAI/litellm)
* **Access & License:** Open-core: **MIT** core SDK/proxy + proprietary `litellm/enterprise/` *(requires `LITELLM_LICENSE` for SSO/SAML, audit logs, advanced guardrails, and granular RBAC/budgets)*
* **Language / Stack:** Python SDK & FastAPI-style HTTP proxy gateway (OpenAI-compatible endpoints, virtual keys, PostgreSQL backend)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LiteLLM** (`BerriAI/litellm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BerriAI/litellm` | SPDX `NOASSERTION` | release `v1.114.2` | stars `65,434` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `litellm --model --port` launches the Python OpenAI-compatible HTTP proxy. |
| **TUI** | None | Console logs only. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | Indirect | Consumed as an OpenAI-compatible HTTP gateway URL. |
| **Web** | Full | Commercial/admin proxy dashboard gated partly by `LITELLM_LICENSE`. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Enterprise license gate:** `LITELLM_LICENSE` unlocks SSO/SAML, RBAC, guardrails, and audit logs under `litellm/enterprise/`.
* **Auth & routes:** Bearer virtual keys in `Authorization` query PostgreSQL `LiteLLM_VerificationToken`; `/v1/chat/completions` and `POST /mcp-rest/` stdio test routes expose critical attack paths.
* **Floating container tags:** Mutable tags (`latest`, `main-latest`, `main-stable`) amplified the October 21, 2026 `v1.107.0` breach.

---

## Core Concepts & Technical Mechanisms

LiteLLM provides a Python translation and proxy gateway unifying requests, fallbacks, virtual keys, and spend tracking across many LLM providers. Its disqualification inside Sharbh stems from both its architectural/licensing footprint and repeated severe **2026 supply-chain compromises and critical CVEs**:

* **March 24, 2026 supply-chain compromise (`v1.82.7`, `v1.82.8`):**
  * Triggered via an unpinned/compromised **Trivy** scanner inside LiteLLM's CI/CD workflow; trojanized wheels remained live on PyPI for ~40 minutes.
  * `v1.82.7` injected malicious code into `litellm/proxy/proxy_server.py` (executed on import).
  * `v1.82.8` planted a persistent Python startup hook (`litellm_init.pth` at the wheel root) that executed automatically whenever the Python interpreter initialized — even without importing `litellm`.
  * Payload: three-stage toolkit delivering a credential harvester (SSH keys, cloud secrets, Kubernetes configs, `.env` files), a Kubernetes lateral-movement module, and a persistent systemd backdoor (`sysmon.service`).
* **October 21, 2026 release-pipeline breach (`v1.107.0`):**
  * Modified `v1.107.0` wheels plus Docker tags (`latest`, `main-latest`, `main-stable`) remained live for ~2 hours.
  * Attackers used stolen GitHub CLI OAuth tokens to trigger LiteLLM's private release workflow against a look-alike fork (`Berri-AI/litellm`, with an extra hyphen), producing packages that carried deceptive official build provenance.
  * Payload: Python startup infostealer (developer environment, cloud keys, browser data, AI proxy configs) plus a second-stage Remote Access Trojan (RAT).
* **`CVE-2026-42208` (Pre-authentication SQL injection):**
  * Affected `1.81.16–1.83.6` (patched in `1.83.7`).
  * API key verification concatenated the caller-supplied Bearer token from the `Authorization` header directly into a raw SQL `SELECT` query against `LiteLLM_VerificationToken`.
  * Allowed unauthenticated attackers to dump PostgreSQL contents (including API keys and credentials) via routes such as `/v1/chat/completions`; active exploitation in the wild was observed within 36 hours of disclosure.
* **`CVE-2026-42271` (Command injection / RCE via MCP endpoints, CISA KEV):**
  * Affected `1.74.2–1.83.6` (patched in `1.83.7` and subsequent releases).
  * Flaws in MCP server preview/test endpoints (`POST /mcp-rest/` stdio test handlers), combined with a Starlette Host header validation bypass, enabled unauthenticated remote command execution against the proxy host.

```mermaid
flowchart LR
    Client["Client Requests (/v1/chat/completions)"] --> Proxy["LiteLLM FastAPI Proxy (Disqualified)"]
    Proxy --> Db["Postgres LiteLLM_VerificationToken (CVE-2026-42208)"]
    Proxy --> Mcp["MCP Test Handler POST /mcp-rest/ (CVE-2026-42271)"]
    Proxy --> Pipe["Compromised PyPI / Docker Pipeline (v1.82.7-8 / v1.107.0)"]
```

---

## Release Notes and Feature Evolution

* **`v1.114.2` (`pushed 2026-12-20`, `65,357` stars, `Disqualified`):** Followed two 2026 supply-chain compromises (`v1.82.7`/`v1.82.8` on March 24, 2026 and `v1.107.0` on October 21, 2026) plus `CVE-2026-42208` and `CVE-2026-42271` (patched in `1.83.7`); maintainers later moved to CI/CD v2 and keyless `cosign`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Env / Route / Artifact | Observed Risk / Behavior | Sharbh Replacement |
| :--- | :--- | :--- | :--- |
| **Virtual key auth** | `Authorization` Bearer + `LiteLLM_VerificationToken` | Raw SQL concat caused `CVE-2026-42208` | Parameterized Rust `rusqlite`/`sqlx` |
| **MCP preview route** | `POST /mcp-rest/` stdio handler | Starlette Host bypass caused `CVE-2026-42271` | Never mix MCP test exec with keys |
| **Enterprise gate** | `LITELLM_LICENSE`, `litellm/enterprise/` | Locks SSO/RBAC/audit outside `MIT` | Built-in `MIT` `srx-policy` |
| **Container tags** | `latest`, `main-latest`, `main-stable` | Distributed trojanized `v1.107.0` images | Pinned Cargo + `sigstore` OIDC |
| **Proxy runtime** | Python FastAPI + PostgreSQL | Holds master keys in one process | OS keyring + pure-Rust `srx-llm` |

---

## Developer Workflow Analysis

1. **Why teams adopted it:** Developers wanted one OpenAI-compatible URL with virtual keys and spend limits across many model vendors.
2. **How supply chain broke:** An unpinned CI scanner poisoned `v1.82.7`/`v1.82.8` (`litellm_init.pth`), and stolen GitHub CLI OAuth tokens poisoned `v1.107.0` via look-alike fork `Berri-AI/litellm`.
3. **How runtime broke:** Unauthenticated SQLi (`CVE-2026-42208`) dumped DB keys and `POST /mcp-rest/` (`CVE-2026-42271`) gave remote command execution.
4. **How Sharbh replaces it:** Pure-Rust `srx-llm` translates providers safely with OS keyring secrets, parameterized SQL, pinned Cargo deps, and `sigstore` verification.

---

## Empirical Metrics and Benchmarks

* **Adoption & incident windows:** `65,357` GitHub stars at `v1.114.2`; `~40 min` PyPI exposure for `v1.82.7`/`v1.82.8`, `~2 hours` for `v1.107.0`, active `CVE-2026-42208` exploitation within `36 hours`.
* **Latency comparison:** FastAPI proxy overhead versus native pure-Rust `srx-llm` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Supply-chain compromises:** March 2026 `v1.82.7`/`v1.82.8` planted `litellm_init.pth` stealing SSH/cloud/K8s secrets; October 2026 `v1.107.0` shipped an infostealer and RAT.
* **Critical CVEs:** `CVE-2026-42208` (pre-auth SQLi) and `CVE-2026-42271` (CISA KEV MCP RCE) hit versions through `1.83.6`.
* **Open-core split:** `litellm/enterprise/` gates enterprise security features behind `LITELLM_LICENSE`.

---

## Architectural Trade-offs & Limitations

* **Repeated supply-chain failures (pain point):** Two independent release-pipeline compromises within seven months in 2026 showed systemic CI/CD, credential-scoping, and signing weaknesses across both PyPI and container distribution channels.
* **Critical runtime attack surface (pain point):** Holding master provider API keys inside a Python FastAPI proxy that simultaneously suffered pre-auth SQLi (`CVE-2026-42208`) and MCP-endpoint RCE (`CVE-2026-42271`) creates severe blast radius for multi-provider environments.
* **Python + PostgreSQL footprint & `enterprise/` split:** Heavy runtime footprint plus proprietary `litellm/enterprise/` licensing gate features such as SSO/SAML, RBAC, and audit logs outside `MIT`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Wide single-URL translation (`65,357` stars, `v1.114.2`); virtual keys and spend limits; post-incident move toward CI/CD v2 and keyless `cosign`. |
| **Weaknesses** | Two severe 2026 supply-chain compromises (`v1.82.7`/`v1.82.8`, `v1.107.0`); `CVE-2026-42208` SQLi & `CVE-2026-42271` KEV RCE; `litellm/enterprise/` paywall; `Python` + `Postgres` footprint. |
| **Opportunities** | Replacing Python HTTP master-key proxies with pure-Rust `srx-llm`, OS keyring secrets, parameterized SQL, `sigstore` pinning, and `5` SQLite circuit breakers. |
| **Threats** | Total credential/SSH/K8s/host compromise from trojanized wheels, floating Docker tags, or unauthenticated proxy endpoints. |

### Strategic Takeaways

* **SO:** Run provider translation natively in disposable pure-Rust `srx-llm` with OS keyring secrets and `5` SQLite circuit breakers (`FF-LLM-003`).
* **WO:** Enforce parameterized Rust SQL (`sqlx`/`rusqlite`) and never mix MCP stdio test execution with credential-bearing API gateways.
* **ST:** Pin Cargo dependencies, verify `sigstore` `(OIDC issuer, subject, repo)`, and ban floating tags (`latest`, `main-latest`, `main-stable`) (`ADR-0001`, `ADR-0006`).
* **WT:** Exclude `BerriAI/litellm` strictly from bundling, auto-install, setup guides, and dependency graphs.

---

## Competitive Positioning and TCO

| Dimension | `LiteLLM` (Open-Core) | Hosted LLM Gateway | `Sharbh` (`srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` + `LITELLM_LICENSE` | SaaS usage markup | `MIT` core (`$0`) | Zero `enterprise/` |
| **Idle Footprint** | `Python` FastAPI + `Postgres` | External cloud | Disposable pure-Rust worker | `<50 MB` `srxd` |
| **Offline / Air-Gap** | Manual local config | `0%` cloud proxy | Full `AirgapLocal` default | Local-first |
| **Supply-Chain Risk** | Severe (2 breaches in 2026) | Third-party custody | Pinned Cargo + `sigstore` | Auditable |
| **Sharbh Status** | **Disqualified** | Excluded SaaS | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform Security Lead** | Protect master API keys in transit. | Proxy SQLi, RCE, and `litellm_init.pth`. | High rotating compromised creds. | OS keyring + sealed egress proxy. |
| **Multi-Provider Dev** | Route across vendors with cost caps. | `enterprise/` gates RBAC/audit. | Low; keep standard `BYOK` keys. | `srx-llm` + `5` SQLite breakers. |
| **Release Engineer** | Guarantee immutable signed artifacts. | Look-alike fork + floating tags. | Zero; pinned digests default. | `sigstore` OIDC + CAS FD exec. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Look-alike fork (`Berri-AI/litellm`) triggers release. | Post-incident CI/CD v2 + `cosign`. | Pin `(OIDC issuer, subject, repo)`. |
| **Tampering** | Poisoned `litellm_init.pth` hooks all Python procs. | Removed ~40 min post-detection. | Zero Python proxy; pinned Cargo deps. |
| **Repudiation** | Disputed spend or compromised build provenance. | Enterprise audit behind paywall. | Built-in `MIT` `srx-audit.db` receipts. |
| **Information Disclosure** | `CVE-2026-42208` SQLi dumps `LiteLLM_VerificationToken`. | Patched in `1.83.7`. | Parameterized `rusqlite`/`sqlx` only. |
| **Denial of Service** | Unbounded proxy calls exhaust provider budgets. | Virtual-key limits. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | `CVE-2026-42271` MCP test handler grants RCE. | Patched in `1.83.7` (CISA KEV). | Separate MCP sandbox from key holder. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CI/CD pipeline wheel poisoning (`v1.82.7-8`, `v1.107.0`)** | Critical | Confirmed | SSH/K8s/cloud theft + RAT | Integrity / `sigstore` | Exclude LiteLLM; rotate all secrets. |
| **Pre-auth SQLi dumps keys (`CVE-2026-42208`)** | Critical | Confirmed | Full DB key exfiltration | WAF / CVE scan | Parameterized Rust SQL only. |
| **MCP route RCE (`CVE-2026-42271`, KEV)** | Critical | Confirmed | Proxy host takeover | Host EDR / alert | Isolate MCP from credential proxy. |
| **Floating Docker tag pulls poisoned image** | Critical | High | Fleet-wide compromise | Digest pin check | Ban mutable `latest`/`main-*` tags. |
| **`enterprise/` gates security features** | Medium | High | Weak OSS RBAC/audit | License check | Built-in `MIT` `srx-policy` + audit. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-provider AI engineering teams and platform operators who want one OpenAI-compatible HTTP proxy URL, virtual keys, and spend tracking. |
| **Positioning & Messaging** | Markets unified LLM translation and fallback routing across commercial and open-weight APIs, paired with virtual-key budgets and post-incident `cosign` / CI/CD v2 hardening. |
| **Distribution & Acquisition Channels** | Built massive adoption (`65,434` GitHub stars at `v1.114.2`) via PyPI wheels, Docker Hub tags (`latest`, `main-latest`, `main-stable`), and OpenAI-compatible SDK drop-ins. |
| **Pricing, Packaging & Monetization** | Open-core split: `MIT` core SDK/proxy drives adoption while `litellm/enterprise/` gates SSO/SAML, RBAC, guardrails, and audit logs behind `LITELLM_LICENSE` (`Undisclosed` fee). |
| **Sales Motion & Adoption Loop** | Developers install the Python FastAPI proxy locally for quick multi-model routing, then hit enterprise compliance needs that funnel buyers toward `LITELLM_LICENSE` agreements. |
| **Ecosystem, Partnerships & Moats** | Broad provider translation catalog and virtual-key Postgres schema, severely undermined by two 2026 PyPI/Docker release breaches (`v1.82.7-8` and `v1.107.0`). |
| **Retention, Expansion & Risks** | `CVE-2026-42208` SQLi, `CVE-2026-42271` CISA KEV MCP RCE, compromised CI credentials, and Python/Postgres operational weight drive security-sensitive teams to migrate off `BerriAI/litellm`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Disqualify `BerriAI/litellm` to remove exposure to 2026 supply-chain compromises (`litellm_init.pth` in `v1.82.7-8`, `Berri-AI/litellm` in `v1.107.0`). Eliminate `CVE-2026-42208`, `CVE-2026-42271`, and `litellm/enterprise/` paywalls.
* **Migration path to `MIT` pure-Rust crates:** Replace Python FastAPI proxies with disposable pure-Rust `srx-llm` (`LlmTransport` via `genai` or `opencode-ai` `packages/ai-rs/` over `reqwest` + `rustls`). Pair `models.dev`, OS keyring secrets, parameterized `sqlx`/`rusqlite`, `5` SQLite breakers (`FF-LLM-003`), and `MIT` `srx-policy` (`ADR-0001`, `ADR-0002`, `ADR-0004`).
* **Auditability and governance counter-messaging:** Enforce pinned Cargo deps, `sigstore` OIDC `(OIDC issuer, subject, repo)`, CAS FD execution, and zero floating tags. Separate MCP stdio runs from credential proxies (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically popular single-URL translation shim across dozens of commercial and open-weight LLM providers with virtual-key accounting.
* Following the 2026 incidents, maintainers moved toward isolated CI/CD v2 pipelines, keyless `cosign` container signing, and trusted publishing.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Sharbh strictly excludes LiteLLM from bundling, auto-install, recommended setup guides, and dependency graphs due to the March 2026 (`v1.82.7`/`v1.82.8`) and October 2026 (`v1.107.0`) supply-chain compromises, `CVE-2026-42208`, `CVE-2026-42271`, Python runtime overhead, and the `litellm/enterprise/` boundary (`ADR-0001`, `ADR-0006`).
* **Native pure-Rust replacement inside `srx-llm`:** Sharbh implements provider translation, retries, fallbacks, and local serving natively in Rust inside disposable `srx-llm` (candidate `LlmTransport` backends: `genai` or `opencode-ai` `packages/ai-rs/` over `reqwest` + `rustls`), paired with `models.dev` metadata and 5 SQLite cost circuit breakers (`ADR-0002`, `ADR-0004`, `FF-LLM-003`).
* **Supply-chain defense by design:** Sharbh enforces pinned Cargo dependencies, non-Cargo SBOM checks, `sigstore` verification pinning `(OIDC issuer, subject, repo)`, immutable CAS FD execution, and zero unpinned `npx`/`uvx` execution (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Zero parameterized-SQL or secret-in-proxy mistakes:** Local metadata queries use strictly parameterized Rust SQL bindings (`sqlx` / `rusqlite`), and provider secrets live behind the OS keyring + host credential-injecting egress proxy rather than a Python FastAPI process exposing unauthenticated routes.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles or auto-installs Python HTTP proxies holding master LLM credentials.
* Never accepts floating mutable container tags (`latest`, `main-latest`, `main-stable`) or unpinned CI scanners in release pipelines.
* Never mixes untrusted MCP stdio test execution with credential-bearing API gateway processes.

---

## Primary Sources

* [BerriAI/litellm GitHub Repository](https://github.com/BerriAI/litellm)
* [LiteLLM Releases (`v1.114.2`)](https://github.com/BerriAI/litellm/releases)
* [NVD `CVE-2026-42208`](https://nvd.nist.gov/vuln/detail/CVE-2026-42208)
* [NVD `CVE-2026-42271`](https://nvd.nist.gov/vuln/detail/CVE-2026-42271)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
