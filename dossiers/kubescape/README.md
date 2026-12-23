# Kubescape

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [kubescape/kubescape](https://github.com/kubescape/kubescape) *(`kubescape.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) Kubernetes security, compliance, and misconfiguration scanner (`cmd/`, `core/`, `downloader/`, `httphandler/`, `internal/`, `pkg/`, `plugins/`, `rules/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubescape** (`kubescape/kubescape`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubescape/kubescape` | SPDX `Apache-2.0` | release `v4.0.23` | stars `12,076` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubescape` Go CLI (`cmd/`) scanning manifests, Helm charts, repos, images, and live clusters (`NSA`, `MITRE`, `CIS`). |
| **TUI** | None | Streaming CLI summaries, tables, and JSON/SARIF reports. |
| **Desktop GUI** | None | Headless CLI/operator. |
| **IDE** | Partial | External IDE plugins consume CLI scans; repo also tracks `.agents/` and `.claude-plugin/`. |
| **Web** | Partial | Companion commercial/SaaS portals exist externally; core OSS is CLI + operator. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `armosec/kubescape` redirects to `kubescape/kubescape` on GitHub.
* **Agent plugin directories in repo:** Upstream ships `.agents/` and `.claude-plugin/` directories alongside Go code.
* **Build/release packaging (`v4.0.23`):** Released with `GoReleaser` (`#6973` updates CI runner Python to `3.13`).
* **Auto-fix and HTTP API hazards:** Disable `fix` auto-writes on untrusted scan reports (`GHSA-fhcc-6356-rphg`) and never expose the unauthenticated in-cluster HTTP API (`GHSA-7rhh-3x88-rq4q`).

---

## Core Concepts and Technical Mechanisms

* **Multi-framework compliance scanner (`rules/`, `core/`):** Evaluates Kubernetes YAML, Helm charts, Kustomize overlays, and live clusters against `NSA`, `MITRE`, and `CIS` security frameworks.
* **Cloud and container analysis SDKs (`go.mod`):** Pulls `cloud.google.com/go/containeranalysis` (`v0.22.0`), `grafeas` (`v0.6.1`), and Azure SDKs (`azidentity v1.15.0`, `armresourcegraph`) on `go 1.27.5`.
* **Manifest auto-remediation (`fixhandler`):** Applies automated patches onto local YAML files from scan report findings.
* **In-cluster HTTP scanning API (`httphandler/`):** Exposes HTTP endpoints to trigger cluster scans and fetch cluster inventory.
* **SARIF and structured output:** Produces machine-readable reports consumable directly inside CI gates and `srx-verify`.
* **`fixhandler` path traversal (`GHSA-fhcc-6356-rphg`, `2026-11-11`):** Medium-severity advisory reports `sourcePath` from a scan report is joined into `localBasePath` without traversal checks, enabling arbitrary file write.
* **Unauthenticated HTTP API (`GHSA-7rhh-3x88-rq4q`, `2026-11-11`):** Medium-severity advisory reports an unauthenticated in-cluster HTTP API letting any pod trigger cluster scans and read full cluster inventory across namespaces.
* **Downloader and plugin extensibility (`downloader/`, `plugins/`):** Fetches remote rule/control definitions and extends CLI verbs.
* **Heavy cloud SDK footprint (`go.mod`):** Exceeds minimal local ADE crate budgets, reinforcing external CLI `Interop`.
* **Why Sharbh uses it as Interop:** Sharbh runs offline read-only `kubescape scan` inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), parses structured SARIF output, disables auto-`fix` writes on untrusted reports, and blocks unauthenticated HTTP API exposure.

```mermaid
flowchart LR
    YAML["K8s YAML / Helm / Kustomize Repo"] --> Sbx["Sharbh srx-sandbox (Read-Only Offline Scan)"]
    Sbx --> KS["Kubescape v4.0.23 (Apache-2.0, No fixhandler)"]
    KS --> SARIF["SARIF Findings -> Sharbh srx-verify"]
```

---

## Release Notes and Feature Evolution

* **`v4.0.23` (`2026-12-17`, pushed `2026-12-23`, `12,076` stars, `1,192` forks, `Apache-2.0`):** Updated CI release pipeline Python version to `3.13` for Ubuntu `26.04` runners (`#6973`); shipped via `GoReleaser`.
* **`v4.0.21` (`2026-11-13`) and `v4.0.20` (`2026-11-06`):** Preceding `v4.0.x` releases bracketing the `2026-11-11` security advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/kubescape/kubescape/v4`, `go 1.27.5`, `containeranalysis v0.22.0`, `grafeas v0.6.1`, `anchore/clio v0.1.1`, `xdg v0.5.3`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.claude-plugin/`, `build/`, `cmd/`, `core/`, `docs/`, `downloader/`, `examples/`, `httphandler/`, `internal/`, `pkg/`, `plugins/`, `rules/`, `smoke_testing/`.
* **Configuration surface:** Local XDG config, scan framework selectors (`nsa`, `mitre`, `cis`), exception policies, and SARIF/JSON output flags.
* **Keybindings:** None (CLI/operator workflow).

---

## Developer Workflow Analysis

1. **Run offline read-only scans:** Execute `kubescape scan` on local manifests inside `srx-sandbox` with network disabled unless pulling pinned rule bundles.
2. **Disable `fix` on untrusted reports:** Never invoke automated `fixhandler` writes against externally produced scan JSON (`GHSA-fhcc-6356-rphg`).
3. **Consume SARIF in `srx-verify`:** Route findings into Sharbh's native review UI as structured annotations rather than raw text dumps.
4. **Restrict in-cluster `httphandler`:** Keep operator HTTP APIs unexposed and authenticated via network policy (`GHSA-7rhh-3x88-rq4q`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,076` stars and `1,192` forks on `kubescape/kubescape` (`Apache-2.0`), release `v4.0.23`.
* **Scan duration and memory footprint:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-fhcc-6356-rphg` (Medium, `2026-11-11`):** `fixhandler` joins `sourcePath` from scan report into `localBasePath` without traversal checking, allowing arbitrary file write.
* **`GHSA-7rhh-3x88-rq4q` (Medium, `2026-11-11`):** Unauthenticated in-cluster HTTP API lets any pod trigger cluster scans and read full cross-namespace cluster inventory.
* **Heavy cloud SDK graph:** Bundles GCP/Azure SDKs inside the CLI binary, expanding transitive CVE surface.
* **User pain points:** Noisy default compliance findings needing curated exception files; keeping remote rule bundles pinned in air-gapped CI; auto-fix safety caveats.

---

## Architectural Trade-offs and Limitations

* **All-in-one security suite vs. lean local linters:** Kubescape covers RBAC, manifests, compliance frameworks, and image metadata in one Go binary, at the cost of large cloud SDK dependencies and HTTP/auto-fix attack surface.
* **Static scan vs. runtime enforcement:** Manifest compliance checks pair well with `srx-verify`, yet do not replace runtime isolation (`srx-sandbox`, `Tetragon`, `Cilium`).
* **External CLI scope:** Sharbh never embeds Go compliance scanners inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular CNCF-aligned `Apache-2.0` K8s security scanner (`12,076` stars, `1,192` forks) supporting `NSA`, `MITRE`, `CIS`, and SARIF. | November `2026` advisories in `fixhandler` arbitrary file write (`GHSA-fhcc-6356-rphg`) and unauthenticated HTTP API (`GHSA-7rhh-3x88-rq4q`). |
| Works offline on YAML/Helm/Kustomize before cluster apply and ships `.agents/`/`.claude-plugin/`. | Large GCP/Azure SDK dependency graph and noisy default rule tuning. |

| Opportunities | Threats |
| :--- | :--- |
| Clean SARIF feed into Sharbh's `srx-verify` review pane for Kubernetes repositories. | [Trivy](../trivy/README.md) (`Apache-2.0`) and [Kyverno](../kyverno/README.md) (`Apache-2.0`) overlap heavily on misconfiguration and policy scanning. |
| Offline pinned rule bundles strengthen regulated air-gapped CI gates. | Security scanners that auto-modify files risk trust loss unless tightly sandboxed. |

* **Strategic takeaway:** Use Kubescape strictly as read-only offline `Apache-2.0` `Interop` emitting SARIF to `srx-verify`, with `fixhandler` disabled on untrusted reports and `httphandler` unexposed.

---

## Competitive Positioning and TCO

| Dimension | Kubescape (`v4.0.23`) | Trivy (`Apache-2.0`) | Sharbh Review (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` (DB separate) | Clean-room `Apache-2.0` core |
| Focus | K8s compliance (`NSA`/`MITRE`/`CIS`) | CVEs, IaC, SBOM, secrets | Unified SARIF & policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local rule bundle | DB bundle required | Fail-closed local-first default |
| Extensibility | Custom rules & plugins | Rego checks | `Cedar` policies + `WASI` |

* **Operational TCO:** Complements `Trivy` and `Kyverno` with deep Kubernetes RBAC/compliance scoring at `$0` license cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security / AppSec engineer:** Wants repeatable `NSA`/`MITRE`/`CIS` Kubernetes posture checks emitted as SARIF into PR reviews.
* **Platform engineer:** Wants pre-apply Helm/Kustomize scanning without standing up an unauthenticated cluster HTTP API.
* **Developer:** Wants concise, low-noise remediation hints without risking arbitrary auto-fix file writes (`GHSA-fhcc-6356-rphg`).
* **Switching costs:** Low when running CLI scans outputting SARIF; moderate for enterprises maintaining custom Kubescape exception policies.

---

## STRIDE Threat Model

| Category | Risk in Kubescape (`v4.0.23`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated HTTP API (`GHSA-7rhh-3x88-rq4q`) | Never expose `httphandler` without auth/netpol |
| **Tampering** | `fixhandler` path traversal write (`GHSA-fhcc-6356-rphg`) | Disable auto-`fix`; confine inside `srx-sandbox` |
| **Repudiation** | Scan exceptions modified silently | Review exception YAML via Git PR + `srxd` |
| **Information Disclosure** | Any pod reads full cluster inventory (`GHSA-7rhh-3x88-rq4q`) | Require `v4.0.23+` + network policy |
| **Denial of Service** | Unauthenticated pod triggers scan storms | Disable open HTTP triggers |
| **Elevation of Privilege** | Broad cluster-read RBAC on scanner pod | Run read-only offline scans locally first |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `fixhandler` arbitrary file write (`GHSA-fhcc-6356-rphg`) | High | Medium | Host filesystem overwrite | Version + mode check | Run read-only; forbid untrusted reports |
| Open HTTP API leaks cluster inventory (`GHSA-7rhh-3x88-rq4q`) | High | Medium | Cross-NS topology disclosure | NetworkPolicy audit | Require auth / disable HTTP API |
| Unpinned remote rule download in CI | Medium | Low | Altered scan results | Air-gap check | Pin rule bundles offline |
| High false-positive noise stalls PRs | Low | High | Ignored security checks | Finding triage | Tune exception files carefully |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes security teams, CISOs, and platform engineers enforcing `NSA`, `MITRE`, and `CIS` compliance across CI/CD and clusters. |
| **Positioning & Messaging** | Markets open-source Kubernetes security across IDE, CI/CD, and clusters (`kubescape.io`, `v4.0.23`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kubescape/kubescape` (`12,076` stars), Homebrew, `GoReleaser` binaries, Helm operator, and `.claude-plugin/`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial SaaS offerings report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Compliance-checklist bottom-up pull: engineers scan clusters for `NSA`/`CIS` posture in minutes and expand into operator monitoring. |
| **Ecosystem, Partnerships & Moats** | CNCF-aligned `12,076`-star mindshare, SARIF integration, and broad framework coverage (`NSA`/`MITRE`/`CIS`). |
| **Retention, Expansion & Risks** | Exception policies anchor usage; competes directly with `Trivy` (`Apache-2.0`) and `Kyverno` (`Apache-2.0`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Consume `kubescape scan` strictly as read-only offline `Apache-2.0` `Interop` emitting SARIF into `srx-verify`.
* **Zero-lock-in land-and-expand path:** Run scans inside `srx-sandbox` without bundling Go/GCP/Azure SDKs inside Sharbh.
* **Boundary messaging:** Disable `fixhandler` on untrusted reports (`GHSA-fhcc-6356-rphg`), block unauthenticated in-cluster HTTP APIs (`GHSA-7rhh-3x88-rq4q`), and pin offline rules (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubescape Effective Today

* Leads Kubernetes compliance scanning (`12,076` stars, `Apache-2.0`, `v4.0.23`) across `NSA`, `MITRE`, and `CIS` frameworks with SARIF reporting.

### 2. How Sharbh Outperforms or Uses It

* **Read-only SARIF pipeline:** Runs offline `kubescape scan` inside `srx-sandbox` and surfaces findings cleanly inside `srx-verify` (`srx-policy`, `srxd`).
* **Traversal-safe remediation:** Never applies auto-`fix` writes from untrusted scan reports (`GHSA-fhcc-6356-rphg`) — edits go through reviewed diffs (`ADR-0008`).
* **Zero cloud-SDK bloat:** Keeps GCP/Azure compliance SDKs strictly external to Sharbh core.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Joining report-supplied `sourcePath` fields into local directories without canonical path checks (`GHSA-fhcc-6356-rphg`).
* Exposing unauthenticated in-cluster HTTP APIs disclosing cross-namespace inventory (`GHSA-7rhh-3x88-rq4q`).
* Bundling cloud-vendor SDK trees inside the local ADE daemon.

---

## Primary Sources

* [kubescape/kubescape Repository (Apache-2.0)](https://github.com/kubescape/kubescape)
* [Kubescape Official Website](https://kubescape.io)
* [Kubescape `v4.0.23` Release Notes](https://github.com/kubescape/kubescape/releases/tag/v4.0.23)
* [GHSA-fhcc-6356-rphg (`fixhandler` Path Traversal)](https://github.com/kubescape/kubescape/security/advisories/GHSA-fhcc-6356-rphg)
* [GHSA-7rhh-3x88-rq4q (Unauth HTTP Inventory API)](https://github.com/kubescape/kubescape/security/advisories/GHSA-7rhh-3x88-rq4q)

---

## Cross-References

* [Trivy Dossier](../trivy/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [Grype Dossier](../grype/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
