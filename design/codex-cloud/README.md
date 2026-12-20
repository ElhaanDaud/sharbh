# Codex Cloud

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [OpenAI Codex](https://openai.com/codex/)
* **Access & License:** **Proprietary** OpenAI SaaS *(distinct from open-source `openai/codex` CLI)*
* **Language / Stack:** Managed OpenAI containers/microVMs + Agents SDK partner providers (Modal, E2B, Cloudflare, Daytona) *(internal backend languages unverified)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Codex Cloud**

---

## Core Concepts & Technical Mechanisms

Codex Cloud separates a trusted OpenAI control plane from untrusted cloud compute environments running parallel background coding tasks.

* **Default-Off Outbound Network & Vault Injection:** Sandboxes (`/workspace`) run with restricted/isolated outbound internet access by default, optional domain allowlists, and vault-injected credentials injected outside the untrusted prompt loop.
* **Persistent Multi-Day Workspaces & PR Handoffs:** Supports pre-warmed dynamic container sizing, multi-day state persistence (e.g., 7-day retention), and GitHub/GitLab PR handoffs.

---

## Architectural Trade-offs & Limitations

* **Proprietary SaaS & billing:** Closed control plane and remote Linux compute tie workflows to OpenAI accounts with no local macOS/Linux execution parity.
* **Shared-context caveat:** OpenAI security disclosures note sandboxes bound process execution rather than acting as absolute guarantees against broad reads of files already placed inside the task workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean default-off network posture with opt-in domain allowlists and vault-managed secret injection.
* Parallel pre-warmed background tasks handing off clean PR diffs to GitHub/GitLab.

### How Sharbh Outperforms or Uses It
* **Optional remote PR bridge (`Interop`):** Sharbh treats Codex Cloud strictly as an optional async PR target for BYO-subscription users—never as the local execution engine.
* **Local-first default-off egress:** Sharbh enforces `Airgap-Local` as the explicit default egress tier across `srx-sandbox` with host credential-injecting proxies and `TrustRank × ActionRisk` taint checks preventing untrusted file reads from escalating to outbound network calls without human approval.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary cloud-only control planes tied to one model vendor.
* Allowing untrusted task-container reads to silently trigger outbound exfiltration over unrestricted network routes.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
