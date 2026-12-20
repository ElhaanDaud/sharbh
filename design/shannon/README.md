# Shannon (`KeygraphHQ/shannon`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [KeygraphHQ/shannon](https://github.com/KeygraphHQ/shannon)
* **Access & License:** Open-source core **`AGPL-3.0`** *(strong network copyleft)*; Keygraph Pro/Enterprise **Proprietary**
* **Language / Stack:** **TypeScript** (Node.js)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Shannon** (`KeygraphHQ/shannon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `KeygraphHQ/shannon` | SPDX `AGPL-3.0` | release `v3.7.0` | stars `54,929` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Shannon runs a white-box multi-agent web/API penetration-testing pipeline covering reconnaissance, injection analysis, dynamic verification, and structured **SARIF 2.1.0 / Markdown** reporting.

### Critical License Hazard (`AGPL-3.0`)

* Shannon's open-source core is **`AGPL-3.0`**. Copying code, prompts, or linking modules into Sharbh would contaminate Sharbh's `MIT` core and impose network-copyleft source disclosure obligations.

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` copyleft license:** Blocks source reuse, vendoring, or bundling in Sharbh release archives (Section 17.2).
* **TypeScript runtime & active attack traffic:** Requires external Node.js execution and strict network sandboxing so live probes cannot leave the intended target scope.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Focused white-box web/API multi-stage pentest workflow emitting standard SARIF 2.1.0 artifacts compatible with ADE triage views.

### How Sharbh Outperforms or Uses It
* **Strict external subprocess `Interop` only:** Runs exclusively as a user-installed external CLI inside an isolated Tier 1/2 `srx-sandbox` with allowlisted loopback target egress; Sharbh consumes only the emitted **SARIF 2.1.0** file. Zero `AGPL-3.0` code or binaries bundled.
* **Native clean-room verification:** General repo review, Tier 0 checks (`ast-grep-core`), and PoC-gated verification run purely inside MIT/Apache-2.0 `srx-verify` + `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero `AGPL-3.0` source, prompt, or binary contamination inside Sharbh's `MIT` workspace.
* Never permits active web/API pentest traffic outside explicit `srx-sandbox` egress allowlists.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
