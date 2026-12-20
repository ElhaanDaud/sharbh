# LiteLLM

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [BerriAI/litellm](https://github.com/BerriAI/litellm)
* **Access & License:** Open-core: **MIT** core SDK/proxy + proprietary `litellm/enterprise/` *(requires `LITELLM_LICENSE` for SSO/SAML, audit logs, advanced guardrails, and granular RBAC/budgets)*
* **Language / Stack:** Python SDK & FastAPI-style HTTP proxy gateway (OpenAI-compatible endpoints, virtual keys, PostgreSQL backend)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LiteLLM** (`BerriAI/litellm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BerriAI/litellm` | SPDX `NOASSERTION` | release `v1.114.2` | stars `65,357` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

* **Repeated supply-chain failures:** Two independent release-pipeline compromises within seven months in 2026 showed systemic CI/CD, credential-scoping, and signing weaknesses across both PyPI and container distribution channels.
* **Critical runtime attack surface:** Holding master provider API keys inside a Python FastAPI proxy that simultaneously suffered pre-auth SQLi (`CVE-2026-42208`) and MCP-endpoint RCE (`CVE-2026-42271`) creates severe blast radius for multi-provider environments.
* **Python + PostgreSQL footprint & `enterprise/` split:** Heavy runtime footprint plus proprietary `litellm/enterprise/` licensing gate features such as SSO/SAML, RBAC, and audit logs outside `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically popular single-URL translation shim across dozens of commercial and open-weight LLM providers with virtual-key accounting.
* Following the 2026 incidents, maintainers moved toward isolated CI/CD v2 pipelines, keyless `cosign` container signing, and trusted publishing.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Sharbh strictly excludes LiteLLM from bundling, auto-install, recommended setup guides, and dependency graphs due to the March 2026 (`v1.82.7`/`v1.82.8`) and October 2026 (`v1.107.0`) supply-chain compromises, `CVE-2026-42208`, `CVE-2026-42271`, Python runtime overhead, and the `litellm/enterprise/` boundary.
* **Native pure-Rust replacement inside `srx-llm`:** Sharbh implements provider translation, retries, fallbacks, and local serving natively in Rust inside disposable `srx-llm` (candidate `LlmTransport` backends: `genai` or `opencode-ai` `packages/ai-rs/` over `reqwest` + `rustls`), paired with `models.dev` metadata and 5 SQLite cost circuit breakers.
* **Supply-chain defense by design:** Sharbh enforces pinned Cargo dependencies, non-Cargo SBOM checks, `sigstore` verification pinning `(OIDC issuer, subject, repo)`, immutable CAS FD execution, and zero unpinned `npx`/`uvx` execution.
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
