# OPA

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/opa](https://github.com/open-policy-agent/opa)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go / Rego
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`OPA`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/opa` | SPDX `Apache-2.0` | release `v1.23.3` | stars `12,609` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Open Policy Agent (**OPA**) is a CNCF Graduated (`Apache-2.0`) general-purpose policy engine written in Go using the declarative **Rego** language. Enterprises widely deploy OPA for Kubernetes admission control (Gatekeeper), CI/CD compliance gates, and HTTP/API authorization.

* **External enterprise overlay:** Complements Sharbh's native in-process **`cedar-policy`** engine for organizations that already maintain audited Rego policy suites across their platform teams.
* **Monotonic deny-wins composition:** Rather than letting OPA and Cedar contradict or override each other unpredictably, Sharbh composes them monotonically:

  `effective_allow = cedar_allow AND (!cedar_forbid) AND opa_allow`

* **Signed local bundle cache & fail-closed offline mode:** Caches signed Rego decision bundles locally for low-latency evaluation; if a bundle expires, fails signature verification, or is unreachable when enterprise OPA mode is enabled, evaluation **fails closed** (deny).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Separate **Go** daemon/CLI evaluating Rego (or compiled Wasm policy targets), strictly external to `srxd` (`<50 MB` idle RSS).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Graduated).
* **Policy drift hazard:** Running uncoordinated Cedar rules locally and Rego rules remotely creates "allowed on laptop, denied in CI" surprises or accidental privilege loopholes unless monotonic deny-wins holds everywhere.
* **Rego complexity vs Z3 analyzability:** Unlike Cedar's constrained analyzable slice, arbitrary Rego programs are harder to formally verify with SMT/Z3 solvers.
* **Verdict rationale:** Optional enterprise cluster policy overlay with signed local bundle cache and fail-closed offline mode.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broad enterprise adoption and mature Kubernetes/CI/CD compliance libraries already authored in Rego.
* Signed bundle distribution integrates with existing platform-engineering governance workflows.

### How Sharbh Outperforms or Uses It
* **Native Rust `cedar-policy` primary, optional `OPA` overlay:** Solo developers and teams without Rego suites run 100% locally in pure Rust via `cedar-policy` inside `srxd` (Z3-checked, zero Go daemon, microsecond eval).
* **Strict monotonic deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`):** Guarantees an external OPA bundle can **only further restrict** actions — never weaken or override a local Cedar `forbid` rule or OS sandbox invariant.
* **Fail-closed offline integrity:** Verifies bundle signatures via `sigstore` / pinned keys and denies gated actions whenever required enterprise bundles are missing, corrupt, or expired.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No mandatory Go policy sidecar for solo coding:** Keeps zero network and daemon overhead for local defaults.
* **No silent fail-open on policy outage:** Never defaults to `allow` when an enterprise OPA overlay is unreachable or stale.
* **No policy-language override ambiguity:** Replaces ambiguous precedence hierarchies with one explicit boolean invariant.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
