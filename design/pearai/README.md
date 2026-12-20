# PearAI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [trypear/pearai-master](https://github.com/trypear/pearai-master)
* **Access & License:** Mixed OSS + commercial *(reverted Sept 2024 "Pear Enterprise License" violation; `pearai-submodule` `Apache-2.0`; `pearai-app` `Apache-2.0`/`MIT` inheritance with occasional README/LICENSE inconsistencies; hosted `PearAI Server` commercial/credit-billed)*
* **Language / Stack:** TypeScript, Electron VS Code fork (`pearai-app`) embedding a forked Continue layer (`pearai-submodule`) plus agent extension integrations
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **PearAI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trypear/pearai-master` | release `v1.8.9` | stars `771` | pushed `2026-06-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

PearAI packaged existing open-source AI editor components—VS Code (`Code - OSS`), a forked Continue submodule, and bundled chat/inline-edit extensions—behind an optional commercial multi-model router (`PearAI Server`).

---

## Architectural Trade-offs & Limitations

* **Licensing-governance risk:** In September 2024, PearAI briefly wrapped `MIT` VS Code and `Apache-2.0` Continue code inside a proprietary "Pear Enterprise License" before reverting after community scrutiny. Auditors also noted occasional README vs. root `LICENSE` inconsistencies.
* **Derivative architecture:** Heavy Electron fork offering minimal original architecture over upstream VS Code plus Continue/Cline.
* **Commercial router coupling:** Credit-billed hosted `PearAI Server` adds an intermediary SaaS dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Illustrates developer demand for zero-setup bundled chat, inline edit, and BYOK/routed model ergonomics inside a single desktop installer.

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified`:** Sharbh refuses to reuse PearAI code, submodules, or hosted router services due to past licensing-compliance violations, mixed OSS/commercial boundaries, and heavy derivative Electron overhead.
* **Clean-room `MIT OR Apache-2.0` single binary:** Sharbh delivers integrated editing, agents, local/BYOK routing, and review natively in pure Rust with strict `cargo-deny` and non-Cargo SBOM gates verifying every dependency license.

### Structural Weaknesses Sharbh Refuses to Inherit
* Prior licensing-compliance controversies and ambiguous root `LICENSE` metadata.
* Derivative Electron wrappers bundling archived upstream forks (`Continue`) behind commercial credit routers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
