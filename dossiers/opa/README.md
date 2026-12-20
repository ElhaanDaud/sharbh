# OPA

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/opa](https://github.com/open-policy-agent/opa)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go policy engine/CLI evaluating declarative **Rego** (`Rego v1`) policies, with optional WebAssembly compilation (`opa build -t wasm`), signed bundles (`.signatures.json`), and Kubernetes **Gatekeeper**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`OPA`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/opa` | SPDX `Apache-2.0` | release `v1.23.3` | stars `12,609` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Open Policy Agent (**OPA**, `v1.23.3`) is a CNCF Graduated (`Apache-2.0`) policy-as-code engine written in Go around the declarative `Rego` language, widely deployed for Kubernetes admission control (`Gatekeeper`), CI gates, and API authorization.

* **Standardized `Rego v1` syntax:** Enforces modern keyword rules (`import rego.v1`, explicit `if`/`contains`, `"rego_version": 1` manifests) replacing legacy `Rego v0` ambiguities.
* **WebAssembly target (`opa build -t wasm`):** Compiles Rego policies into portable `policy.wasm` modules packaged with data and `.manifest` inside `bundle.tar.gz` for fast sidecar-less execution.
* **Signed bundle distribution (`opa sign`):** Embeds cryptographic `.signatures.json` files inside policy bundles to prevent tampering during transit or offline caching.
* **Kubernetes `Gatekeeper` integration:** Drives `ConstraintTemplate` and `Constraint` CRDs for cluster admission policies (including image verification paired with `Ratify`).
* **External enterprise overlay:** Complements Sharbh's native in-process `cedar-policy` engine for organizations maintaining audited corporate Rego libraries.
* **Monotonic deny-wins composition:** Combines local `Cedar` and optional enterprise `OPA` strictly via `effective_allow = cedar_allow AND (!cedar_forbid) AND opa_allow`.
* **Fail-closed offline cache:** Evaluates cached signed bundles locally; expired, tampered, or missing enterprise bundles fail closed (deny).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `opa eval`, `opa test`, `opa check`, `opa fmt`, `opa build -t wasm`, `opa sign`, and `opa run --server`. |
| TUI | Partial | Interactive `opa run` REPL for ad-hoc Rego evaluation; no full-screen TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | Partial | Community VS Code Rego extension with LSP diagnostics and test runner. |
| Web | Partial | Commercial control planes (external); core OPA exposes HTTP decision APIs only. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Wasm compilation flag:** `opa build -t wasm -e <entrypoint>` emits compact `policy.wasm` bundles executable inside `wasmtime` hosts without a Go daemon.
* **Rego v1 enforcement:** `--v1-compatible` (and manifest `"rego_version": 1`) enforces modern syntax during `opa check` and `opa test`.
* **Bundle signing:** `opa sign --signing-key <key>` produces `.signatures.json` manifests verified on load against pinned public keys.
* **Decision log hook:** Decision API servers emit structured audit logs recording input, policy revision, and allow/deny result per request.

---

## Architecture

```mermaid
flowchart LR
  Req["Action Request (srx-agent / srx-cluster)"] --> Cedar["Local cedar-policy (Z3-Analyzable, Pure Rust)"]
  Req --> Opt["Optional Enterprise OPA Overlay (Signed Bundle)"]
  Opt --> Sig["Signature + Expiry Check (Fail-Closed)"]
  Sig --> Eval["OPA Daemon or Wasm Policy Module"]
  Cedar --> Gate["Monotonic Deny-Wins: cedar_allow AND NOT cedar_forbid AND opa_allow"]
  Eval --> Gate
```

* Monotonic deny-wins composition proves an external Rego bundle can only tighten local `Cedar` rules — never weaken a local `forbid` decision.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `12,609` GitHub stars, release `v1.23.3`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`open-policy-agent/opa`).
* **Maturity tier:** CNCF Graduated project with broad Kubernetes (`Gatekeeper`), Envoy, and CI/CD adoption.
* **Benchmark note:** Sharbh contains no measured evaluation-latency comparison between native `cedar-policy` and `opa` Wasm modules inside `srx-wasm`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Go sidecar weight:** Running `opa run --server` adds a separate Go daemon outside Sharbh's `<50 MB` idle pure-Rust `srxd`.
* **Limited SMT analyzability:** Arbitrary Rego recursion and comprehension patterns are harder to analyze formally with Z3/SMT solvers than Cedar's restricted slice.
* **Policy drift hazard:** Uncoordinated laptop Cedar policies and cluster Rego rules trigger surprising "allowed locally, denied in CI" failures unless composed monotonically.
* **Stale bundle outage risk:** Network partitions can leave cached enterprise bundles expired; failing open breaks security, while failing closed requires clear diagnostic messages.
* **v0-to-v1 migration churn:** Legacy corporate `Rego v0` rules require syntax upgrades (`import rego.v1`) for modern `OPA v1.x` and `Gatekeeper` releases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Ubiquitous CNCF Graduated `Apache-2.0` policy engine with extensive audited Kubernetes (`Gatekeeper`) and CI/CD Rego libraries.
* Portable `policy.wasm` build targets and built-in `.signatures.json` bundle signing.

### How Sharbh Outperforms or Uses It
* **Pure-Rust `cedar-policy` primary:** Solo developers and teams without Rego suites stay 100% local in pure Rust (Z3-checked, microsecond evaluation, zero Go daemon).
* **Monotonic deny-wins overlay:** Composes optional enterprise OPA bundles via `cedar_allow AND (!cedar_forbid) AND opa_allow` so external Rego rules can only add restrictions.
* **Fail-closed cryptographic cache:** Verifies bundle signatures via `sigstore` / pinned keys and denies gated actions whenever required bundles are missing, corrupt, or expired.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory Go policy sidecar for solo offline coding.
* No fail-open fallback when an enterprise OPA overlay is unreachable or stale.
* No ambiguous override precedence between local `Cedar` and external Rego engines.

---

## Primary Sources

* [open-policy-agent/opa GitHub repository](https://github.com/open-policy-agent/opa)
* [OPA official documentation (Rego v1 and bundles)](https://www.openpolicyagent.org/docs/latest/)
* [OPA Wasm compilation guide](https://www.openpolicyagent.org/docs/latest/wasm/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
