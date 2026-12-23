# Crossplane

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [crossplane/crossplane](https://github.com/crossplane/crossplane) *(`crossplane.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) CNCF-graduated Kubernetes-based control-plane framework and IaC orchestrator (`apis/`, `cmd/`, `cluster/`, `design/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Crossplane** (`crossplane/crossplane`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `crossplane/crossplane` | SPDX `Apache-2.0` | release `v2.5.0` | stars `12,329` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `crossplane` Go CLI (`render`, `beta validate`, `xpkg`) for offline `Composition` checks and packaging. |
| **TUI** | None | CLI output and Kubernetes CRD status conditions only. |
| **Desktop GUI** | None | Headless Kubernetes control-plane controllers. |
| **IDE** | Partial | Standard CRD YAML/OpenAPI schema tooling; root repo ships `AI_POLICY.md`, `buf.yaml`, and `flake.nix`. |
| **Web** | None | No built-in web UI in core OSS. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `crossplaneio/crossplane` redirects cleanly to `crossplane/crossplane` on GitHub.
* **Digest-pinned composition functions (`v2.5.0`):** Supports referencing `Composition` functions by immutable **`OCI` digest** rather than mutable tags.
* **Lifecycle & EOL milestone (`v2.5.0`):** Adds function-controlled deletion, garbage collection of unused `CompositionRevisions`, lower memory usage, and marks **`v1.20` EOL**.
* **Strong governance metadata:** Ships `ADOPTERS.md`, `AI_POLICY.md`, `CHARTER.md`, `DCO`, `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, and `install.sh`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes as control-plane `IaC`:** Turns `Kubernetes` into a continuous reconciliation engine for cloud databases, buckets, networks, and SaaS APIs (`XRD`, `Composition`, `Provider`).
* **Offline `Composition` rendering:** `crossplane render` evaluates `Composition` pipelines locally without requiring live cloud provider credentials.
* **Immutable `OCI` digest functions (`v2.5.0`):** Pins `Function` packages by cryptographic `OCI` digest, hardening supply-chain integrity inside pipelines.
* **Function-controlled deletion (`v2.5.0`):** Lets pipeline functions govern teardown sequencing safely alongside garbage collection of stale `CompositionRevisions`.
* **High cloud-credential blast radius:** Cluster `ProviderConfig` objects hold broad cloud IAM rights (`AWS`, `GCP`, `Azure`) creating or deleting real infrastructure continuously.
* **Why Sharbh uses it as Interop:** Sharbh keeps local agent orchestration pure Rust (`srxd`, `srx-sandbox`) and invokes external `crossplane render` (`Apache-2.0`) strictly as optional offline `Interop` with stripped cloud/cluster creds and human gates before applies.

```mermaid
flowchart LR
    XRD["Repo XRD / Composition YAML"] --> Sbx["srx-sandbox (crossplane render, No Creds)"]
    Sbx -.->|"Human Gate Before Apply"| XP["Crossplane v2.5.0 (Apache-2.0)"]
    XP --> Cloud["Cloud Providers (OCI Digest Functions)"]
```

---

## Release Notes and Feature Evolution

* **`v2.5.0` (`2026-11-24`, pushed `2026-12-23`, `12,329` stars, `Apache-2.0`):** Added function-controlled deletion, `OCI` digest references for functions, garbage collection of unused `CompositionRevisions`, lower memory footprint, Go toolchain security fixes (`go 1.27.3`), and marked **`v1.20` EOL**.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/crossplane/crossplane/v2`, `go 1.27.3`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `apis/`, `cluster/`, `cmd/`, `design/`, `buf.yaml`, `buf.gen.yaml`, `flake.nix`, `generate.go`.
* **Governance docs:** `AI_POLICY.md`, `CHARTER.md`, `DCO`, `GOVERNANCE.md`, `SECURITY.md`, `ADOPTERS.md`.

---

## Developer Workflow Analysis

1. **Offline `crossplane render` default:** Render and diff `Composition` outputs locally inside `srx-sandbox` with zero cloud/cluster credentials.
2. **Pin `Function` packages by `OCI` digest:** Adopt `v2.5.0` immutable digest references to block silent upstream function swaps.
3. **Human gate on destructive changes:** Require explicit operator review before applying `Composition` edits that trigger function-controlled deletion.
4. **Upgrade off `v1.20` EOL:** Flag clusters still running unsupported `v1.20` branches lacking `v2.5.0` Go security fixes.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,329` stars and `1,333` forks on `crossplane/crossplane` (`Apache-2.0`), release `v2.5.0`.
* **Reconciliation memory and latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High-value cloud IAM hub:** Crossplane `Provider` pods routinely hold broad cloud write/delete credentials; compromising a `Composition` or `ProviderConfig` exposes cloud accounts.
* **EOL `v1.20` exposure (`v2.5.0`):** Running `v1.20` leaves clusters without Go toolchain and dependency security patches.
* **Function supply-chain risk:** Mutable `Function` image tags can alter infrastructure outputs silently; `v2.5.0` digest pinning mitigates this.
* **User pain points:** Heavy CRD/provider memory consumption; steep `v1 -> v2` migration curve; debugging multi-stage `Composition` pipelines.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated control-plane standard (`12,329` stars, `Apache-2.0`), continuous drift reconciliation, offline `crossplane render`, and `v2.5.0` `OCI` digest function pinning.
* **Weaknesses:** Broad cloud IAM blast radius; heavy CRD memory footprint; `v1.20` EOL migration burden; Kubernetes prerequisite.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion with `flux`, `argocd`, and `opentofu` inside Sharbh's sandboxed `IaC` review workflows.
* **Threats:** Competes with `opentofu`, `pulumi`, and native cloud control planes.

---

## Competitive Positioning and TCO

| Dimension | Crossplane (`v2.5.0`) | Sharbh Sandbox Workflow (`MIT` Core) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.3`) K8s controllers | Pure Rust (`Edition 2024`) |
| Offline checks | `crossplane render` | Runs inside `srx-sandbox` |
| Function pinning | `OCI` digest (`v2.5.0`) | Verified in `srx-audit.db` |
| Cloud creds | Live `ProviderConfig` IAM | Stripped on offline render |
| Role in Sharbh | Optional control-plane `Interop` | First-party review & gate |

* **Operational TCO:** Lets platform teams keep self-service Kubernetes control planes while preventing unreviewed cloud deletions during AI-assisted edits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants internal developer platforms exposing simple `XRD` APIs that continuously reconcile cloud infrastructure.
* **SRE operator:** Wants immutable `OCI` digest function pins, lower memory footprint, and GC of stale `CompositionRevisions` (`v2.5.0`).
* **Security engineer:** Wants stripped cloud credentials during local `render`, `v2.5.0+` security fixes, and human approval before deletions.
* **Switching costs:** High for orgs with custom `XRD`/`Composition` APIs and live cloud resources; zero for Sharbh core because Crossplane stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Crossplane (`v2.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Floating `Function` image tag | Require `OCI` digest pins (`v2.5.0`) |
| **Tampering** | Malicious `Composition` deletes DB | Diff + human gate before apply |
| **Repudiation** | Ad-hoc CRD patch unlogged | Record receipts in `srx-audit.db` |
| **Information Disclosure** | `ProviderConfig` secret leaks | Redact Secrets + strip offline creds |
| **Denial of Service** | Stale revisions exhaust memory | Enable `v2.5.0` revision GC |
| **Elevation of Privilege** | Broad cloud IAM on `Provider` | Least-priv IAM + human apply gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Bad `Composition` triggers deletion | Live cloud resource loss | Critical | `render` diff + gate | Require human approval on deletes |
| Cluster stays on EOL `v1.20` | Unpatched security bugs | High | Version check | Flag `< v2.5.0` / EOL `v1.20` |
| Unpinned `Function` tag mutated | Silent infra tampering | High | Digest check | Pin immutable `OCI` digests |
| `Secret` rendered in local output | Cloud key exposure | Critical | Output redactor | Mask connection Secrets in panes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering teams, enterprises, and cloud architects building internal developer platforms on Kubernetes. |
| **Positioning & Messaging** | Markets the CNCF-graduated cloud-native control-plane framework (`crossplane.io`, `v2.5.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `crossplane/crossplane` (`12,329` stars), Helm charts, `xpkg` packages, Upbound Marketplace, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial Upbound enterprise platform revenue and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Platform-team top-down and OSS bottom-up adoption: teams build internal `XRD` catalogs and expand into managed control planes. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated governance, rich `Provider`/`Function` ecosystem, `OCI` digest pinning, and `GitOps` (`argocd`/`flux`) synergy. |
| **Retention, Expansion & Risks** | Very high platform API lock-in; operational weight competes with `opentofu` and `pulumi` for simpler estates. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `crossplane render` strictly as optional offline `Apache-2.0` `Interop` inside `srx-sandbox` without bundling Go controllers in Sharbh core.
* **Zero-lock-in land-and-expand path:** Let platform teams author, render, and diff `XRD`/`Composition` manifests locally with zero cloud creds before human-gated applies.
* **Boundary messaging:** Flag EOL `v1.20`, enforce `OCI` digest pinning for functions, and gate deletion-capable `Composition` updates (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Crossplane Effective Today

* Leads Kubernetes-native control-plane `IaC` (`12,329` stars, `Apache-2.0`, `v2.5.0`) with `OCI` digest function pinning, offline `render`, revision GC, and CNCF graduated governance.

### How Sharbh Outperforms or Uses It

* **Credential-free offline render:** Runs `crossplane render` inside `srx-sandbox` with zero live cloud or cluster tokens.
* **Supply-chain checks:** Encourages immutable `OCI` digest function references and flags EOL `v1.20` deployments.
* **Human-gated infra mutations:** Blocks unapproved pushes or applies that could trigger function-controlled deletions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Granting autonomous coding agents live cloud-admin `ProviderConfig` credentials.
* Referencing mutable container tags for infrastructure-mutating pipeline functions.
* Bundling Go Kubernetes control-plane dependencies inside Sharbh's pure-Rust workspace.

---

## Primary Sources

* [crossplane/crossplane Repository (Apache-2.0)](https://github.com/crossplane/crossplane)
* [Crossplane Official Website](https://crossplane.io)
* [Crossplane `v2.5.0` Release Notes](https://github.com/crossplane/crossplane/releases/tag/v2.5.0)

---

## Cross-References

* [OpenTofu Dossier](../opentofu/README.md)
* [Pulumi Dossier](../pulumi/README.md)
* [Flux Dossier](../flux/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
