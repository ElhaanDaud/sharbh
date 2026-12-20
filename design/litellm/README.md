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

---

## Architectural Trade-offs & Limitations

* **Repeated supply-chain failures:** Two independent release-pipeline compromises within seven months in 2026 demonstrated systemic CI/CD, credential-scoping, and signing weaknesses across both PyPI and container distribution channels.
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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
