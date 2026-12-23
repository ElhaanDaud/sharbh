# Kyverno

* **Category:** Section 6. Security, Sandboxing, Policy & Supply-Chain Integrity
* **Source / Distribution:** [kyverno/kyverno](https://github.com/kyverno/kyverno) *(`kyverno.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `NOTICE`)
* **Language / Stack:** **Go** (`go 1.27.5`) CNCF-graduated Kubernetes-native policy engine (`cmd/`, `pkg/`, `api/`, `charts/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kyverno** (`kyverno/kyverno`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kyverno/kyverno` | SPDX `Apache-2.0` | release `v1.20.0` | stars `8,469` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kyverno apply`, `test`, `jp`, and `oci` Go CLI for offline policy testing and admission checks. |
| **TUI** | None | CLI output and Kubernetes CRD status reports only. |
| **Desktop GUI** | None | Headless Kubernetes admission controller and CLI. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/`, `.devcontainer/`, and `.vscode/`. |
| **Web** | None | No built-in web UI in core repo (companion Policy Reporter is separate). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`CVE-2026-50163` patch (`v1.20.0`):** Bumped `oras.land/oras-go/v2` to `v2.6.2` resolving `CVE-2026-50163` (`#16945`).
* **JSON scan command removed (`v1.20.0`):** Removed `kyverno-json` from test API (`#16929`) and removed the `json scan` command (`#16943`).
* **Strong governance & CI hygiene:** Ships `DEPENDENCY-POLICY.md`, `ARCHITECTURE.md`, `ADOPTERS.md`, `.oss-scanner/`, and SHA-pinned GitHub Actions (`github-actions-ensure-sha-pinned-actions`).
* **Offline policy evaluation:** `kyverno apply` and `kyverno test` validate manifests locally without live cluster credentials.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes-native `YAML` policies:** Writes `validate`, `mutate`, `generate`, and `verifyImages` rules directly as `Kubernetes` CRDs without forcing teams to learn a new DSL.
* **`CEL` & JMESPath engines:** Evaluates `ValidatingAdmissionPolicy`-style `CEL` expressions and `JMESPath` (`kyverno jp`) lookups against incoming `JSON`/`YAML` manifests.
* **Supply-chain image verification:** Verifies `cosign` / `Notary` signatures and `SLSA` attestations via `oras-go/v2` (`v2.6.2`) before pods schedule.
* **Offline `apply` & `test` CLI:** Checks target manifests and `PolicyException` objects inside `CI` without requiring ambient `KUBECONFIG` access.
* **Webhook privilege boundary:** Running admission webhooks inside production clusters grants mutating/generating control across namespaces (`generate` rules).
* **Why Sharbh uses it as Interop:** Sharbh enforces local workstation and agent policy natively in pure-Rust `srx-policy` (`Cedar`) and `srx-sandbox`, invoking external `kyverno apply` / `test` (`Apache-2.0`) strictly as optional offline `Interop`.

```mermaid
flowchart LR
    YAML["Repo K8s Manifests + Policies"] --> Sbx["srx-sandbox (kyverno apply / test, No Creds)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| Kyv["Kyverno v1.20.0"]
    Kyv --> Gate["CI Policy Pass / Fail Report"]
```

---

## Release Notes and Feature Evolution

* **`v1.20.0` (`2026-11-12`, pushed `2026-12-23`, `8,469` stars, `Apache-2.0`):** Removed `kyverno-json` from test API (`#16929`), removed `json scan` (`#16943`), preserved validation warnings for `generate` rules (`#16821`), and bumped `oras-go/v2` to `v2.6.2` fixing `CVE-2026-50163` (`#16945`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/kyverno/kyverno`, `go 1.27.5`, `LICENSE` (`Apache-2.0`), `NOTICE`.
* **Repo layout:** `cmd/`, `pkg/`, `api/`, `charts/`, `DEPENDENCY-POLICY.md`, `ARCHITECTURE.md`.
* **Agent governance docs:** `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.oss-scanner/`, `.semgrepignore`.

---

## Developer Workflow Analysis

1. **Offline CLI checks first:** Run `kyverno apply` and `kyverno test` inside `srx-sandbox` with stripped `KUBECONFIG` and cloud tokens.
2. **Require `v1.20.0+`:** Flag older CLI or controller versions missing the `oras-go/v2` `CVE-2026-50163` fix.
3. **Human gate on `mutate`/`generate` rules:** Review policies that auto-create `Secret`, `RoleBinding`, or cross-namespace objects before apply.
4. **Keep agent policy on `Cedar`:** Use `srx-policy` (`Cedar`) for local ADE guardrails and reserve Kyverno strictly for Kubernetes manifests.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,469` stars and `1,856` forks on `kyverno/kyverno` (`Apache-2.0`), release `v1.20.0`.
* **Admission latency and CLI speed:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`ORAS` supply-chain CVE (`CVE-2026-50163`):** Patched in `v1.20.0` via `oras-go/v2 v2.6.2`, highlighting registry-client exposure in `verifyImages`.
* **Cross-namespace `generate` privilege:** Misconfigured `generate` or `mutate` policies can propagate Secrets or RBAC grants unexpectedly.
* **Webhook fail-open vs fail-closed:** Setting `failurePolicy: Ignore` silently skips enforcement during webhook outages; `Fail` can block cluster scheduling.
* **User pain points:** Removing `kyverno-json` / `json scan` breaks legacy non-K8s workflows; heavy Go dependency tree (`envoy` control-plane, `ecr-login`, `sprig/v3`).

---

## SWOT Analysis

* **Strengths:** CNCF-graduated Kubernetes policy leader (`8,469` stars, `Apache-2.0`), YAML-native authoring, `verifyImages`, `DEPENDENCY-POLICY.md`, and `AGENTS.md`/`GEMINI.md`.
* **Weaknesses:** Heavy admission-controller Go footprint; `generate`/`mutate` RBAC complexity; `kyverno-json` removal in `v1.20.0`.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion for offline Kubernetes manifest gating inside Sharbh's `srx-sandbox`.
* **Threats:** Competes with `opa` (`Rego`), native Kubernetes `ValidatingAdmissionPolicy` (`CEL`), and `checkov`.

---

## Competitive Positioning and TCO

| Dimension | Kyverno (`v1.20.0`) | Sharbh Policy (`srx-policy` / `Cedar`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`go 1.27.5`) controller/CLI | Pure Rust (`Edition 2024`) |
| Policy language | Kubernetes YAML / `CEL` | `Cedar` policy |
| Scope | Kubernetes admission & images | Local ADE actions & sandboxes |
| Offline check | `kyverno apply` / `test` | Runs inside `srx-sandbox` |
| Role in Sharbh | Optional K8s policy `Interop` | First-party authorization engine |

* **Operational TCO:** Lets Kubernetes teams keep YAML admission policies cleanly tested offline while avoiding Go controller bloat inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / Kubernetes engineer:** Wants YAML-native admission rules that reject privileged pods and verify signed images without writing `Rego`.
* **Security engineer:** Wants `CVE-2026-50163` patched (`v1.20.0+`), strict `PolicyException` review, and offline `kyverno test` gates in PRs.
* **Backend developer:** Wants fast local policy pass/fail feedback inside Sharbh before pushing manifests.
* **Switching costs:** Medium to high for clusters carrying large `ClusterPolicy` and `generate` rule libraries; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Kyverno (`v1.20.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Registry/ORAS flaw (`CVE-2026-50163`) | Pin `v1.20.0+` (`oras-go/v2 v2.6.2`) |
| **Tampering** | Broad `PolicyException` disables rule | Diff + human gate on exception PRs |
| **Repudiation** | Ad-hoc exception edits unlogged | Store review receipts in `srx-audit.db` |
| **Information Disclosure** | `generate` rule copies Secret broadly | Review `generate` rules + mask Secrets |
| **Denial of Service** | Webhook outage blocks scheduling | Run offline `apply`/`test` in CI first |
| **Elevation of Privilege** | Mutating webhook alters RBAC | Human gate before cluster apply |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unpatched `< v1.20.0` `oras-go/v2` | `CVE-2026-50163` exposure | High | Version probe | Pin `v1.20.0+` release floor |
| Broad `PolicyException` merged | Security policy bypassed | Critical | Diff review | Require security-owner approval |
| Webhook `failurePolicy: Ignore` | Silent enforcement skip | High | YAML lint | Flag `Ignore` in prod clusters |
| Legacy script calls `json scan` | Broken CI check (`v1.20.0`) | Medium | CLI exit code | Migrate non-K8s checks to `Cedar` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, DevSecOps teams, and enterprises replacing complex `Rego` policies with YAML-native rules. |
| **Positioning & Messaging** | Markets Kubernetes-native policy management (`kyverno.io`, `v1.20.0`) without a new programming language under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kyverno/kyverno` (`8,469` stars), Helm charts, Krew plugin, Homebrew, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CNCF project (`$0`); commercial enterprise offerings (Nirmata ecosystem) have `Undisclosed` revenue and ARR. |
| **Sales Motion & Adoption Loop** | Kubernetes UX PLG: platform teams adopt Kyverno quickly for Pod Security and `cosign` checks, then expand across fleets. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated brand, `cosign`/`SLSA` `verifyImages`, YAML ergonomics, and `DEPENDENCY-POLICY.md` governance. |
| **Retention, Expansion & Risks** | Strong CRD estate stickiness; native Kubernetes `ValidatingAdmissionPolicy` (`CEL`) narrows differentiation for pure validation. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run `kyverno apply` and `kyverno test` as optional offline `Apache-2.0` `Interop` inside `srx-sandbox` without bundling Go controllers in Sharbh core.
* **Zero-lock-in land-and-expand path:** Enforce local agent/tool authorization on pure-Rust `srx-policy` (`Cedar`) while keeping full Kubernetes YAML policy support.
* **Boundary messaging:** Require `v1.20.0+` (`CVE-2026-50163`), strip `KUBECONFIG` during offline checks, and gate `generate`/`PolicyException` changes (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Kyverno Effective Today

* Makes Kubernetes admission and image-signature policies approachable (`8,469` stars, `Apache-2.0`, `v1.20.0`) using native YAML, `CEL`, and `oras-go/v2` verification.

### How Sharbh Outperforms or Uses It

* **Unified local policy engine:** Authorizes ADE actions and MCP tools with pure-Rust `srx-policy` (`Cedar`) across all OSes.
* **Credential-free offline checks:** Runs `kyverno apply` / `test` inside `srx-sandbox` with stripped `KUBECONFIG`.
* **Supply-chain floor tracking:** Flags `< v1.20.0` binaries lacking the `CVE-2026-50163` patch.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Kubernetes CRDs and admission webhooks to enforce local workstation policies.
* Silently skipping failed policy checks via `failurePolicy: Ignore`.
* Bundling heavy Go Kubernetes and cloud-registry SDKs inside Sharbh's pure-Rust workspace.

---

## Primary Sources

* [kyverno/kyverno Repository (Apache-2.0)](https://github.com/kyverno/kyverno)
* [Kyverno Official Website](https://kyverno.io)
* [Kyverno `v1.20.0` Release Notes](https://github.com/kyverno/kyverno/releases/tag/v1.20.0)
* [Kyverno `DEPENDENCY-POLICY.md`](https://github.com/kyverno/kyverno/blob/main/DEPENDENCY-POLICY.md)

---

## Cross-References

* [OPA Dossier](../opa/README.md)
* [Grype Dossier](../grype/README.md)
* [Syft Dossier](../syft/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
