# Google Big Sleep / XBOW

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Google Big Sleep](https://googleprojectzero.blogspot.com)
* **Access & License:** **Proprietary / Closed** (Google Big Sleep fka Project Naptime: closed internal research agent; XBOW: proprietary managed enterprise SaaS)
* **Language / Stack:** Closed cloud offensive vulnerability-discovery swarms
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Big Sleep / XBOW**

---

## Core Concepts & Technical Mechanisms

* **Google Big Sleep (fka Project Naptime):** Internal Project Zero + DeepMind research agent equipped with debugger and code-browser tools that discovered real-world zero-days (e.g., SQLite, WebKit).
* **XBOW:** Managed cloud SaaS orchestrating thousands of ephemeral offensive agents to discover non-destructive, verified web/API exploits.

---

## Architectural Trade-offs & Limitations

* **Zero public source or local CLI:** Neither system can be run locally, audited, packaged, or used offline under `Airgap-Local` egress policies.
* **Cloud-only SaaS dependency (XBOW):** Usage-based managed offensive swarms fall entirely outside a local-first open-source Rust ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Public Big Sleep writeups reinforce a concrete engineering lesson: giving vulnerability agents interactive debugger/crash-repro and code-browser tools beats static single-pass prompting.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Closed internal/SaaS systems with no runtime integration.
* Sharbh applies the public insight—equipping agents with structured debugger (`DAP`), symbol-graph (`SCIP`/`LSP`), and sandboxed crash-repro tools—natively inside `MIT OR Apache-2.0` `srx-verify` + `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero dependency on closed cloud offensive SaaS platforms or unavailable internal research systems.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
