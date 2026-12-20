# Google Jules

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Google Jules](https://jules.google)
* **Access & License:** **Proprietary** Google Labs cloud service *(read-only / stopped accepting new tasks **November 11, 2026**; permanent shutdown **December 31, 2026**)*
* **Language / Stack:** Google Cloud VMs powered by Gemini (2.5 Pro / 3 Pro), web app (`jules.google`), CLI (`Jules Tools`), Alpha REST API *(internal runtime stack unverified)*
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Google Jules**

---

## Core Concepts & Technical Mechanisms

Google Jules operated as an asynchronous background coding agent cloning GitHub repositories into Google Cloud VMs, generating step plans, executing tests, and opening PRs (including issue-label triggers such as `"jules"`).

---

## Architectural Trade-offs & Limitations

* **Permanent shutdown (December 31, 2026):** Entered read-only mode on November 11, 2026 as Google consolidated capabilities into Google Antigravity.
* **Cloud-only proprietary service:** Offered no local-first execution, offline parity, or open-source runtime.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* No longer viable for new adoption; serves only as a historical reference for issue-label-triggered asynchronous PR agents running inside disposable VMs.

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified`:** Rejected outright due to imminent permanent shutdown (December 31, 2026) and proprietary cloud-only architecture.
* **Local-first replacement:** Sharbh executes asynchronous background PR tasks natively inside `srx-kernel` worktree DAG waves with local Tier 1/2 sandboxes and optional `srx-cluster` K8s bursts—never vulnerable to single-vendor Labs service sunsetting.

### Structural Weaknesses Sharbh Refuses to Inherit
* Building developer workflows on experimental proprietary SaaS products subject to abrupt shutdown.
* Cloud-only PR automation disconnected from local-first editing and verification tooling.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
