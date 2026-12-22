# OPA

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/opa](https://github.com/open-policy-agent/opa)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go policy engine/CLI evaluating declarative **Rego** (`Rego v1`) policies, with optional WebAssembly compilation (`opa build -t wasm`), signed bundles (`.signatures.json`), and Kubernetes **Gatekeeper**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`OPA`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/opa` | SPDX `Apache-2.0` | release `v1.23.3` | stars `12,609` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `opa eval`, `opa test`, `opa check`, `opa fmt`, `opa build -t wasm`, `opa sign`, and `opa run --server`. |
| **TUI** | Partial | Interactive `opa run` REPL for ad-hoc `Rego` evaluation; no full-screen TUI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Partial | Community VS Code `Rego` extension with `LSP` diagnostics and test runner. |
| **Web** | Partial | Commercial control planes externally; core `OPA` serves HTTP decision APIs only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Wasm compilation flag:** `opa build -t wasm -e <entrypoint>` emits compact `policy.wasm` bundles executable inside `wasmtime` hosts without a Go daemon.
* **`Rego v1` enforcement:** `--v1-compatible` (and manifest `"rego_version": 1`) enforces modern syntax during `opa check` and `opa test`.
* **Bundle signing:** `opa sign --signing-key <key>` writes `.signatures.json` manifests verified on load against pinned public keys.
* **Decision log hook:** Decision API servers emit structured audit logs recording input, policy revision, and allow/deny verdicts per call.

---

## Core Concepts and Technical Mechanisms

Open Policy Agent (`OPA`, `v1.23.3`) is a CNCF Graduated (`Apache-2.0`) policy-as-code engine written in `Go` around declarative `Rego` for Kubernetes admission control (`Gatekeeper`), CI gates, and API authorization.

* **Standardized `Rego v1` syntax:** Requires explicit `import rego.v1`, `if`/`contains` keywords, and `"rego_version": 1` manifests instead of legacy `v0` rules.
* **WebAssembly target (`opa build -t wasm`):** Compiles `Rego` into portable `policy.wasm` modules packaged with data and `.manifest` inside `bundle.tar.gz`.
* **Signed bundles (`opa sign`):** Embeds `.signatures.json` cryptographic manifests to stop tampering during transit or offline caching.
* **Kubernetes `Gatekeeper` integration:** Powers `ConstraintTemplate` and `Constraint` CRDs for cluster admission control (paired with `Ratify` for image checks).
* **Decision `HTTP` server:** Exposes REST evaluation endpoints and structured decision logs for microservices and Envoy sidecars.
* **CLI validation suite:** Ships `opa eval`, `opa test`, `opa check`, and `opa fmt` for CI policy linting.
* **External enterprise overlay:** Complements Sharbh's native `cedar-policy` engine for teams maintaining audited corporate `Rego` libraries.
* **Monotonic deny-wins math:** Combines `Cedar` and `OPA` strictly via `cedar_allow AND (!cedar_forbid) AND opa_allow`.
* **Fail-closed offline cache:** Evaluates signed bundles locally; expired, tampered, or missing enterprise bundles fail closed (deny).
* **SMT analyzability gap:** Arbitrary `Rego` recursion resists formal `Z3`/SMT proof checks compared to `Cedar`'s restricted slice.

```mermaid
flowchart LR
  Req["Action Request (srx-agent / srx-cluster)"] --> Cedar["Local cedar-policy (Z3-Analyzable, Pure Rust)"]
  Req --> Opt["Optional Enterprise OPA Overlay (Signed Bundle)"]
  Opt --> Sig["Signature + Expiry Check (Fail-Closed)"]
  Sig --> Eval["OPA Daemon or Wasm Policy Module"]
  Cedar --> Gate["Monotonic Deny-Wins: cedar_allow AND NOT cedar_forbid AND opa_allow"]
  Eval --> Gate
```

---

## Release Notes and Feature Evolution

* **`Rego v1` standardization (`v1.x`):** Made modern `import rego.v1` syntax mandatory across `OPA` and `Gatekeeper` releases.
* **`v1.23.3` (`12,609` stars, pushed `2026-12-18`):** Mature CNCF Graduated `Apache-2.0` release with `policy.wasm` builds, `.signatures.json`, and decision logging.
* **Sharbh intake status (verified `2026-12-20`):** Optional monotonic deny-wins enterprise **`Interop`** overlay atop native `cedar-policy`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `import rego.v1` | Policy | Enables strict `Rego v1` syntax | Checked via `opa check` |
| `opa build -t wasm` | Build flag | Emits `policy.wasm` bundle | Optional `srx-wasm` target |
| `.signatures.json` | Security | Verifies bundle integrity | Checked with pinned keys |
| `"rego_version": 1` | `.manifest` | Pins bundle grammar version | Required on enterprise overlay |
| Deny-wins composition | Sharbh | `cedar_allow AND (!forbid) AND opa_allow` | Enforced in `AgentPolicyGate` |

---

## Developer Workflow Analysis

1. **Keep `Cedar` primary:** Solo developers write and check local policies with pure-Rust `cedar-policy` (`Z3`-analyzable, zero Go daemon).
2. **Author corporate `Rego v1`:** Platform teams compile audited `Rego v1` libraries with `opa test` and `opa build -t wasm`.
3. **Sign policy bundles:** CI runs `opa sign` to emit `.signatures.json` manifests verified against pinned keys.
4. **Apply deny-wins overlay:** `AgentPolicyGate` intersects local `Cedar` verdicts with enterprise `OPA` decisions monotonically.
5. **Fail closed on staleness:** Expired or missing required bundles deny gated actions with explicit diagnostic messages.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `12,609` GitHub stars, release `v1.23.3`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`open-policy-agent/opa`).
* **Maturity tier:** CNCF Graduated project with broad Kubernetes (`Gatekeeper`), Envoy, and CI/CD adoption.
* **Benchmark note:** Sharbh holds no measured evaluation-latency comparison between native `cedar-policy` and `opa` Wasm modules inside `srx-wasm` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Go sidecar weight:** `opa run --server` adds a separate Go daemon outside Sharbh's `<50 MB` idle pure-Rust `srxd`.
* **Limited SMT analyzability:** Arbitrary `Rego` recursion and comprehensions resist formal `Z3`/SMT checks unlike `Cedar`.
* **Policy drift hazard:** Uncoordinated laptop `Cedar` and cluster `Rego` rules trigger surprising CI denials unless composed monotonically.
* **Stale bundle outage risk:** Network splits leave cached bundles expired; fail-open weakens security, while fail-closed needs clear diagnostics.
* **`v0`-to-`v1` migration churn:** Legacy corporate `Rego v0` rules require upgrades to `import rego.v1` on modern `OPA v1.x` releases.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.23.3` as of `2026-12-20`; unsigned bundle injection and fail-open drift stay primary risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Graduated `Apache-2.0` (`12,609` stars, `v1.23.3`); broad `Gatekeeper` library; `policy.wasm` target; `.signatures.json` bundle signing. |
| **Weaknesses** | Go daemon overhead; weaker SMT analyzability than `Cedar`; `v0`-to-`v1` syntax churn; stale bundle failure UX. |
| **Opportunities** | Let regulated enterprises attach signed `Rego v1` bundles via `srx-wasm` under monotonic deny-wins rules (`FF-POL-002`). |
| **Threats** | Unsigned or stale bundles failing open and silent drift between local `Cedar` and cluster `Rego` policies. |

### Strategic Takeaways

* **SO:** Load signed `policy.wasm` enterprise overlays inside `srx-wasm` without running a Go sidecar (`FF-POL-002`).
* **WO:** Keep default solo and team policy logic in pure-Rust `cedar-policy` (`ADR-0001`, `ADR-0002`, `ADR-0004`).
* **ST:** Enforce monotonic `cedar_allow AND (!cedar_forbid) AND opa_allow` and fail-closed signature verification (`ADR-0005`, `ADR-0006`, `ADR-0007`).
* **WT:** Never allow external `Rego` rules to override a local `Cedar` `forbid` or fail open when bundles expire.

---

## Competitive Positioning and TCO

| Dimension | `OPA` (`Apache-2.0` `Interop`) | `Gatekeeper` (K8s Only) | `Sharbh cedar-policy` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `Apache-2.0` (`$0` OSS) | `MIT` / `Apache-2.0` (`$0`) | Permissive OSS |
| **Idle Footprint** | Go daemon or `policy.wasm` | Cluster controller pod | In-process pure Rust | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Cached signed bundles | Cluster-only | Full `AirgapLocal` default | Local-first |
| **Formal Proofs** | Harder (`Rego` recursion) | Same `Rego` engine | `Z3`-analyzable `Cedar` | Verifiable policy |
| **Sharbh Status** | Optional overlay `Interop` | Cluster-side only | Built-in primary engine | Monotonic deny-wins |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Compliance Lead** | Reuse audited corporate `Rego`. | Rewriting rules into `Cedar` takes time. | Zero; attach signed bundle. | `policy.wasm` overlay. |
| **Solo Developer** | Fast local tool policy checks. | Go sidecar adds weight. | Zero; built-in `cedar-policy`. | Microsecond Rust eval. |
| **Security Architect** | Prevent policy weakening drift. | Override order gets messy. | Low; deny-wins math. | Local `forbid` always wins. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue bundle server serves fake rules. | TLS + `.signatures.json`. | Pin public keys in `AgentPolicyGate`. |
| **Tampering** | Modified cached bundle relaxes deny. | Cryptographic signature check. | Fail closed on hash mismatch. |
| **Repudiation** | Disputed allow/deny decision in CI. | Structured decision logs. | Record bundle hash in `VerificationEnvelope`. |
| **Information Disclosure** | Policy input logs leak secret tokens. | Input field filtering. | Redact secrets before decision logs. |
| **Denial of Service** | Heavy `Rego` loop stalls evaluation. | `wasmtime` `fuel` cap. | Bound execution time in `srx-wasm`. |
| **Elevation of Privilege** | External `Rego` cancels local `forbid`. | Monotonic deny-wins rule. | Assert `!cedar_forbid` unconditionally. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Expired bundle fails open** | Critical | Low | Policy bypass | Expiry check | Fail closed with clear CLI error. |
| **Unsigned bundle accepted** | Critical | Low | Tampered policy rules | `.signatures.json` verify | Reject load immediately. |
| **Local vs. CI policy drift** | Medium | High | Unexpected CI failure | Monotonic dry-run | Surface diff in `srx doctor`. |
| **`Rego v0` syntax failure** | Low | High | Failed policy load | `opa check --v1-compatible` | Migrate to `import rego.v1`. |
| **Unbounded `Rego` eval stall** | Medium | Low | Blocked agent action | `fuel` timeout | Abort and deny action. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, DevSecOps architects, and enterprise compliance leads that standardize admission control (`Gatekeeper`), Envoy auth, and CI gates around `Rego v1`. |
| **Positioning & Messaging** | Leads as the CNCF Graduated (`Apache-2.0`, `v1.23.3`, `12,609` stars) general-purpose policy-as-code standard with `Rego v1`, `opa build -t wasm`, and `.signatures.json` signed bundles. |
| **Distribution & Acquisition Channels** | Distributed via `open-policy-agent/opa` GitHub (`12,609` stars), CNCF ecosystem channels, Kubernetes `Gatekeeper` and `Ratify` integrations, `opa` CLI, and VS Code `Rego` extensions. |
| **Pricing, Packaging & Monetization** | Core engine, CLI, and `policy.wasm` toolchain ship under `Apache-2.0` at `$0`; external commercial control planes exist outside core OSS (third-party SaaS pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Platform teams adopt `opa test`, `opa check`, and `Gatekeeper` CRDs in CI/CD and clusters, then distribute signed `bundle.tar.gz` policies across services and developer workstations. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated status, massive audited `Gatekeeper` policy libraries, and `policy.wasm` portability form an entrenched enterprise compliance moat. |
| **Retention, Expansion & Risks** | Go sidecar overhead on solo laptops, weaker `Z3`/SMT formal analyzability than `Cedar`, `v0`-to-`v1` syntax migration churn, and stale-bundle fail-open risks create local ADE friction. |

### Sharbh Counter-GTM Playbook

* **Signed `Wasm` enterprise bridge:** Position `OPA` as an optional monotonic deny-wins `Interop` overlay (`FF-POL-002`) inside `srx-wasm`. Evaluate signed `policy.wasm` bundles via `cedar_allow AND (!cedar_forbid) AND opa_allow` with zero Go sidecar (`ADR-0006`, `ADR-0007`).
* **Zero-lock-in path to native policies:** Regulated Kubernetes teams reuse audited `Gatekeeper` and `Rego v1` rules immediately. Local workstation policy stays in `Z3`-analyzable `cedar-policy` inside `srx-sandbox` (`ADR-0001`, `ADR-0002`, `ADR-0004`, `ADR-0005`).
* **Clear boundary messaging:** Keep external `Rego` strictly additive with fail-closed `.signatures.json` or `sigstore` verification (`srx doctor` surfaces drift). External bundles never cancel a local `Cedar` `forbid` or force a Go daemon solo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Ubiquitous CNCF Graduated `Apache-2.0` policy engine with audited Kubernetes (`Gatekeeper`) and CI/CD `Rego` libraries.
* Portable `policy.wasm` build targets and built-in `.signatures.json` bundle signing.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `cedar-policy` primary:** Solo developers and teams without `Rego` suites stay local in pure Rust (`Z3`-checked, microsecond evaluation, zero Go daemon) inside `srx-sandbox` (`ADR-0001`, `ADR-0002`, `FF-POL-002`).
* **Monotonic deny-wins overlay:** Composes optional enterprise `OPA` bundles via `cedar_allow AND (!cedar_forbid) AND opa_allow` so external `Rego` rules can only add restrictions (`ADR-0004`, `ADR-0005`).
* **Fail-closed cryptographic cache:** Verifies bundle signatures via `sigstore` / pinned keys and denies gated actions whenever required bundles are missing, corrupt, or expired (`ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No mandatory Go policy sidecar for solo offline coding.
* No fail-open fallback when an enterprise `OPA` overlay is unreachable or stale.
* No ambiguous override precedence between local `Cedar` and external `Rego` engines.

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
