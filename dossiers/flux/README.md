# Flux

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluxcd/flux2](https://github.com/fluxcd/flux2) *(`fluxcd.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) CNCF-graduated Kubernetes GitOps continuous delivery toolkit (`source-controller`, `kustomize-controller`, `helm-controller`, `notification-controller`, `flux` CLI)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flux** (`fluxcd/flux2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluxcd/flux2` | SPDX `Apache-2.0` | release `v2.10.2` | stars `8,860` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `flux` Go binary (`cmd/`) supporting `bootstrap`, `check`, `diff`, `reconcile`, `suspend`, `resume`, and `build`. |
| **TUI** | None | CLI output and Kubernetes events/status conditions only. |
| **Desktop GUI** | None | Headless Kubernetes controllers and CLI. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `rfcs/`, and `.scorecard.yml`; paired with VS Code GitOps extensions. |
| **Web** | None | No built-in web UI in `flux2` core (separate UIs exist outside core). |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **OCI layer digest hardening (`v2.10.2`):** `source-controller` verifies the digest of **every** extracted OCI artifact layer so truncated or corrupted layers fail the fetch rather than publishing partial contents.
* **ServiceAccount credential cache fix (`v2.10.1`):** Makes updates to `credential.auth.fluxcd.io/username` and `gcp.auth.fluxcd.io/workload-identity-provider` annotations take effect on the next reconcile instead of reusing stale cached credentials.
* **Supply-chain hygiene:** Ships `.scorecard.yml`, `DCO`, `MAINTAINERS`, `AGENTS.md`, and `gopkg.in/yaml.v3` replace pin referencing `CVE-2022-28948`.
* **Native SOPS & Helm pairing:** Reconciles `helm` charts and `sops`-encrypted manifests declaratively from Git or OCI sources.

---

## Core Concepts and Technical Mechanisms

* **Pull-based GitOps reconciliation:** Continuously reconciles desired cluster state from `Git` repos, `OCI` registries, and `Helm` charts without exposing cluster-admin credentials to external CI runners.
* **Composable controller architecture:** Splits duties across `source-controller`, `kustomize-controller`, `helm-controller`, and `notification-controller` rather than one monolith.
* **Strict `OCI` layer integrity (`v2.10.2`):** Validates per-layer digests after extraction, closing partial-artifact tampering and truncation gaps.
* **Offline dry-run & diff (`flux build` / `flux diff`):** Renders `Kustomizations` and compares proposed changes before pushing commits.
* **YAML & crypto baseline (`go.mod`):** Targets `go 1.27.0` with `ProtonMail/go-crypto v1.5.2`, `semver/v3 v3.5.0`, and pinned `yaml.v3`.
* **Why Sharbh uses it as Interop:** Sharbh runs local agent workflows in pure Rust (`srxd`) and invokes external `flux` (`Apache-2.0`) strictly as optional `Interop` for GitOps manifest validation, dry-runs, and diffs.

```mermaid
flowchart LR
    Repo["GitOps Repo (Helm + SOPS)"] --> Sbx["srx-sandbox (flux build / diff)"]
    Sbx -.->|"Human-Reviewed Push Only"| Flux["Flux v2.10.2 (Apache-2.0)"]
    Flux --> Src["source-controller (Layer Digest Check)"]
    Src --> K8s["Reconciled Kubernetes Cluster"]
```

---

## Release Notes and Feature Evolution

* **`v2.10.2` (`2026-12-10`, pushed `2026-12-21`, `8,860` stars, `Apache-2.0`):** Hardens artifact fetching by verifying the digest of every extracted OCI artifact layer in `source-controller` and fixes controller regressions.
* **`v2.10.1` (`2026-11-20`):** Fixes credential caching so ServiceAccount annotation updates (`credential.auth.fluxcd.io/username`, `gcp.auth.fluxcd.io/workload-identity-provider`) take effect on the next reconcile.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/fluxcd/flux2/v2`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **CRDs & manifests:** `manifests/`, `pkg/`, `internal/`, `rfcs/`, `action/` (GitHub Action).
* **Governance docs:** `.scorecard.yml`, `DCO`, `AGENTS.md`, `CONTRIBUTING.md`, `MAINTAINERS`.

---

## Developer Workflow Analysis

1. **Offline build & check default:** Run `flux build` and manifest validation inside `srx-sandbox` without ambient cluster credentials.
2. **Enforce `v2.10.2+` patch floor:** Alert operators running older `source-controller` versions lacking per-layer OCI digest verification.
3. **Human gate on GitOps pushes:** Require explicit approval before pushing commits to watched production GitOps branches (push = deploy!).
4. **Never copy `KUBECONFIG` into agents:** Let Flux's pull model keep cluster credentials off developer/agent machines.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,860` stars and `859` forks on `fluxcd/flux2` (`Apache-2.0`), release `v2.10.2`.
* **Reconcile latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **OCI truncation/tampering (`< v2.10.2`):** Prior versions did not verify every extracted OCI layer digest, risking partial artifact publication.
* **Stale credential cache (`< v2.10.1`):** Changed ServiceAccount workload-identity annotations could silently reuse outdated cached credentials across reconciles.
* **Git push = cluster apply:** Because Flux pulls automatically, any unreviewed agent push to a watched branch triggers immediate production changes.
* **User pain points:** No built-in web UI in `flux2` core; debugging multi-controller reconciliation status relies on CLI/events.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated GitOps standard (`8,860` stars, `Apache-2.0`), strong pull-based security model, `v2.10.2` OCI digest hardening, `.scorecard.yml`, native `sops`/`helm` integration, and `AGENTS.md`.
* **Weaknesses:** No built-in web UI; steeper CRD mental model; credential-cache regression fixed in `v2.10.1`.
* **Opportunities:** Natural `Apache-2.0` `Interop` companion to `helm` and `sops` for safe GitOps PR preparation inside Sharbh.
* **Threats:** Competes directly with Argo CD (`Apache-2.0`) on web-UI-driven GitOps adoption.

---

## Competitive Positioning and TCO

| Dimension | Flux (`v2.10.2`) | Sharbh GitOps Prep (`srx-sandbox` / `MIT`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.0`) K8s controllers | Pure Rust (`Edition 2024`) |
| Delivery model | Pull-based cluster reconcile | Local build, diff, and PR review |
| OCI integrity | Per-layer digest (`v2.10.2`) | Pinned SHA + `srx-audit.db` |
| Cluster creds | Kept inside cluster | Never mounted in agent sandbox |
| Role in Sharbh | Optional GitOps `Interop` | Pre-merge validation & approval |

* **Operational TCO:** Pairs cleanly with Sharbh because pull-based GitOps already keeps cluster-admin credentials out of local coding-agent environments.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / GitOps engineer:** Wants declarative Kubernetes delivery from Git/OCI using Helm, Kustomize, and SOPS without exposing CI cluster keys.
* **SRE operator:** Wants reliable `v2.10.2+` OCI digest checks, instant `flux diff` previews, and fast credential rotation (`v2.10.1+`).
* **Security team:** Wants pull-based least privilege and mandatory human review before pushes reach watched production branches.
* **Switching costs:** Medium to high for multi-cluster GitOps repos; zero for Sharbh core because Flux stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Flux (`v2.10.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Tampered OCI layer (`< v2.10.2`) | Require `v2.10.2+` + `cosign` verification |
| **Tampering** | Agent pushes straight to prod branch | Branch protection + human push gate |
| **Repudiation** | Silent reconcile drift | Signed Git commits (`%G?=G`) + `srx-audit.db` |
| **Information Disclosure** | Stale cached creds (`< v2.10.1`) | Enforce `v2.10.1+` + SOPS memory hygiene |
| **Denial of Service** | Corrupted OCI artifact loops controller | Per-layer digest failure (`v2.10.2`) |
| **Elevation of Privilege** | Over-broad `Kustomization` RBAC | Scope tenant `serviceAccountName` strictly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent pushes to watched prod branch | Unreviewed prod deploy | Critical | Push gate | Require human PR review + SSH signing |
| Cluster runs `< v2.10.2` `source-controller` | Unverified OCI layers | High | Version probe | Alert and pin `v2.10.2+` |
| `< v2.10.1` reuses stale auth annotation | Wrong cloud identity | High | Version probe | Enforce `v2.10.1+` |
| Broken Kustomize patch silently merged | Failed reconcile | Medium | `flux build` | Run offline manifest build in CI |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, SRE teams, and security-conscious Kubernetes operators practicing pull-based GitOps. |
| **Positioning & Messaging** | Markets an "open and extensible continuous delivery solution for Kubernetes" (`fluxcd.io`, `v2.10.2`) powered by GitOps Toolkit under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `fluxcd/flux2` (`8,860` stars), GitHub releases, Homebrew, OCI images, GitHub Action (`action/`), and CNCF ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI and controllers (`$0`); third-party vendors sell enterprise GitOps GUIs/support. Vendor ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up CNCF adoption driven by CLI minimalism, native SOPS/Helm support, and strong OpenSSF Scorecard posture (`.scorecard.yml`). |
| **Ecosystem, Partnerships & Moats** | CNCF graduated status, composable toolkit CRDs, native `sops`/`age` decryption, and tight OCI artifact alignment (`v2.10.2`). |
| **Retention, Expansion & Risks** | Moderate-to-high repo stickiness; lacks a bundled web UI, leaving room for Argo CD in dashboard-oriented orgs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run offline `flux build`/`diff` inside `srx-sandbox` as `Apache-2.0` `Interop` alongside `helm` and `sops`, with zero cluster keys inside Sharbh.
* **Zero-lock-in land-and-expand path:** Let GitOps teams review signed PRs and manifest diffs inside Sharbh while Flux reconciles clusters securely via pull.
* **Boundary messaging:** Require `v2.10.2+` OCI digest checks, `v2.10.1+` credential-cache fixes, SSH-signed commits, and human approval before pushing to production branches (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Flux Effective Today

* Offers CNCF-graduated `Apache-2.0` GitOps (`8,860` stars, `v2.10.2`), pull-based least privilege, `.scorecard.yml` hygiene, native `helm`/`sops` support, and `v2.10.2` per-layer OCI digest checks.

### How Sharbh Outperforms or Uses It

* **Optional GitOps `Interop`:** Executes offline `flux build` and `flux diff` inside `srx-sandbox` before PR review.
* **Signed commit provenance:** Pairs Flux's pull model with Sharbh's SSH-signed commits (`%G?=G`) and `srx-audit.db` receipts.
* **Zero ambient cluster creds:** Keeps `KUBECONFIG` off coding-agent hosts entirely.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing autonomous agents to push directly to production-reconciled Git branches.
* Publishing extracted OCI layers without verifying per-layer cryptographic digests (`< v2.10.2`).
* Bundling Go Kubernetes controllers into local developer workstations.

---

## Primary Sources

* [fluxcd/flux2 Repository (Apache-2.0)](https://github.com/fluxcd/flux2)
* [Flux Official Website](https://fluxcd.io)
* [Flux `v2.10.2` Release Notes](https://github.com/fluxcd/flux2/releases/tag/v2.10.2)
* [Flux `v2.10.1` Release Notes](https://github.com/fluxcd/flux2/releases/tag/v2.10.1)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [SOPS Dossier](../sops/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
