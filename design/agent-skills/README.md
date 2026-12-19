# Agent Skills (AAIF)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open standard, **Apache-2.0 / Open Spec**
* **Language / Stack:** Portable dir (`SKILL.md` + `scripts/`, `references/`, `assets/`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Agent Skills (`SKILL.md`)** (AAIF)

---

## Core Concepts & Technical Mechanisms

Three-tier progressive disclosure (~50–100 token startup stub -> body -> lazy scripts/refs).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Portable dir (`SKILL.md` + `scripts/`, `references/`, `assets/`).
* Licensing & supply-chain posture: Open standard, **Apache-2.0 / Open Spec**.
* Verdict rationale: Default procedural playbook format inside `ade-agent-worker` with CAS-pinned scripts and Sigstore verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Three-tier progressive disclosure (~50–100 token startup stub -> body -> lazy scripts/refs).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default procedural playbook format inside `ade-agent-worker` with CAS-pinned scripts and Sigstore verification.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Portable dir (`SKILL.md` + `scripts/`, `references/`, `assets/`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
