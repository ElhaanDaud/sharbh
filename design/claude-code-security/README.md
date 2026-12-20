# Claude Code Security

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anthropics/claude-code-security-review](https://github.com/anthropics/claude-code-security-review)
* **Access & License:** **Proprietary** commercial cloud/plugin (local `/claude-security` plugin & GitHub Action wrapper + managed enterprise cloud)
* **Language / Stack:** Proprietary cloud backend + **Python 3.9+** / Claude Code hooks
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Security** (`anthropics/claude-code-security-review`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-code-security-review` | SPDX `MIT` | stars `7,410` | pushed `2026-02-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Claude Code Security applies frontier-model semantic reasoning across files to uncover dataflow and business-logic vulnerabilities:

* **Multi-stage false-positive filtering:** Screens initial candidate hits through secondary review passes before presenting human-gated patch suggestions.
* **Threat-model-aware review:** Integrates directly as a Claude Code plugin command and GitHub Action for PR/repository scans.

---

## Architectural Trade-offs & Limitations

* **Closed-source & Anthropic vendor lock-in:** Requires paid Anthropic plans/API keys and transmits source context to Anthropic cloud infrastructure.
* **Incompatible with offline/air-gapped core:** Unavailable under `Airgap-Local` egress policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* High-recall semantic reasoning across multi-file business logic paired with explicit false-positive triage and human-gated patches.

### How Sharbh Outperforms or Uses It
* **Optional user-invoked external `Interop` hook only:** Users with paid Anthropic seats can run the external CLI/plugin explicitly through `MCP`/CLI bridges without Sharbh bundling proprietary binaries or becoming dependent on Anthropic cloud.
* **Local-first default inside `srx-verify`:** Provides cross-file symbol graph extraction (`srx-index`), `ast-grep-core` Tier 0 rules, fresh-context EGM Goldfish adversarial triage, and `srx-oracle` verification entirely vendor-neutral and offline-capable.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never makes proprietary vendor cloud security scans mandatory for solo local development.
* Never sends source repositories to external vendor clouds without explicit egress policy approval.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
