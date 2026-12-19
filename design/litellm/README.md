# LiteLLM

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** MIT core + proprietary `enterprise/`
* **Language / Stack:** Python SDK & FastAPI proxy
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LiteLLM** (`BerriAI/litellm`)

---

## Core Concepts & Technical Mechanisms

**2026 compromises & CVEs:** Mar 24, 2026 `v1.82.7` (`proxy_server.py`) & `v1.82.8` (`litellm_init.pth`); Oct 21, 2026 `v1.107.0` (+ Docker `latest`/`main-latest`/`main-stable`); **`CVE-2026-42271`** (`1.74.2–1.83.6`, CISA KEV Starlette Host bypass / `POST /mcp-rest/` cmd injection); **`CVE-2026-42208`** (`1.81.16–1.83.6`, pre-auth SQLi via `Authorization`, patched `1.83.7`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python SDK & FastAPI proxy.
* Licensing & supply-chain posture: MIT core + proprietary `enterprise/`.
* Verdict rationale: Excluded from bundling and auto-install due to repeated 2026 supply-chain compromises and critical CVEs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: **2026 compromises & CVEs:** Mar 24, 2026 `v1.82.7` (`proxy_server.py`) & `v1.82.8` (`litellm_init.pth`); Oct 21, 2026 `v1.107.0` (+ Docker `latest`/`main-latest`/`main-stable`); **`CVE-2026-42271`** (`1.74.2–1.83.6`, CISA KEV Starlette Host bypass / `POST /mcp-rest/` cmd injection); **`CVE-2026-42208`** (`1.81.16–1.83.6`, pre-auth SQLi via `Authorization`, patched `1.83.7`).

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from bundling and auto-install due to repeated 2026 supply-chain compromises and critical CVEs.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (MIT core + proprietary `enterprise/`; Python SDK & FastAPI proxy).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
