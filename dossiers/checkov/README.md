# Checkov

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [bridgecrewio/checkov](https://github.com/bridgecrewio/checkov)
* **Access & License:** **`Apache-2.0`** (Bridgecrew / Palo Alto Networks open-source project)
* **Language / Stack:** **Python** CLI + graph policy engine + YAML/Python checks
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Checkov** (`bridgecrewio/checkov`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bridgecrewio/checkov` | SPDX `Apache-2.0` | release `3.4.15` | stars `9,236` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Python CLI (`checkov -d .`, `--framework`, `--output sarif`, `--skip-check`, `--compact`, `--quiet`, `--config-file`), container image, and `pre-commit` hook. |
| **TUI** | None | No interactive terminal UI ships upstream; prints static ANSI tables or JSON. |
| **Desktop GUI** | None | No standalone desktop application exists. |
| **IDE** | Partial | Official VS Code and JetBrains extensions call Checkov locally or connect to Prisma Cloud. |
| **Web** | Commercial | CI templates push `SARIF 2.1.0` to Git hosts; full trend dashboards require Prisma Cloud (Palo Alto Networks). |
| **Mobile** | None | No native iOS or Android client ships. |
| **Tablet** | None | No native tablet client ships. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Graph-check threshold (`RENDER_EDGES_DUPLICATE_ITER_COUNT`):** Tunes internal edge-duplication caps when large Terraform monorepos trigger graph-engine warnings.
* **Auto-load hazard (`.checkov.yaml`):** Directory scanning auto-loads repo config files unless pinned via explicit `--config-file` (`CVE-2026-0303`).
* **Offline hygiene (`--no-guide`):** Suppresses outbound metadata/guidance banners; still block egress under `AirgapLocal`.
* **Inline skips (`# checkov:skip=CKV_ID:reason`):** Suppresses policy failures inside IaC comments without central approval.

---

## Core Concepts & Technical Mechanisms

Checkov scans Infrastructure-as-Code (IaC) files for cloud misconfigurations across Terraform, OpenTofu, Kubernetes, Dockerfiles, CloudFormation, Helm, ARM, Bicep, and CI workflows.

* **Dual policy engines:** Runs fast single-resource attribute checks alongside cross-resource graph checks (`CKV2_` IDs) built in memory.
* **1,000+ policy catalog:** Ships extensive YAML and Python checks mapped to CIS, SOC 2, PCI-DSS, and HIPAA controls, including newer AI cloud services (Bedrock, Vertex AI, Azure OpenAI).
* **Custom YAML vs Python split:** Simple composite checks use YAML while complex multi-hop logic drops into Python scripts tied to internal parser APIs.
* **Resolved plan scanning:** Evaluates `terraform show -json` and OpenTofu plan outputs to inspect runtime-resolved variable values.
* **Standard report output:** Emits `SARIF 2.1.0`, JSON, JUnit XML, CycloneDX, and CLI tables.
* **Inline suppression model:** Uses `# checkov:skip=CKV_ID:reason` comments and repo `.checkov.yaml` files to ignore checks.
* **Optional cloud tie-in:** `--bc-api-key` links scans to Prisma Cloud / Bridgecrew web dashboards and central policy sync.
* **Python dependency tree weight:** Bundles heavy parser and HTTP libraries (`urllib3`, `asteval`, `ply`, HCL/YAML parsers), driving container CVE noise.
* **Untrusted config auto-load risk:** Scanning untrusted IaC directories with auto-loaded `.checkov.yaml` created local execution hazards (`CVE-2026-0303`).
* **Dual-path Sharbh model:** Native pure-Rust `ast-grep-core` rules catch top `10–20` IaC defects in milliseconds; host-installed `checkov` stays optional out-of-process `Interop`.

```mermaid
flowchart LR
    IaC["Terraform / OpenTofu / K8s / Dockerfile"] --> Fast["Native ast-grep-core (MIT, 10-20 IaC Rules)"]
    IaC --> Ext["Optional Checkov CLI (srx-sandbox, --no-guide, no-egress)"]
    Ext -->|"SARIF 2.1.0"| Verify["srx-verify Triage"]
    Skip["# checkov:skip / .checkov.yaml"] -->|"TrustRank::RepoUnverified"| Verify
    Fast --> Verify
    Verify --> Gate["Policy Gate + Diff View"]
```

---

## Release Notes and Feature Evolution

* **`3.4.15` (verified `2026-12-20`, `9,234` stars):** Continues active `Apache-2.0` policy and parser updates spanning modern cloud and AI-infrastructure resources.
* **`CKV2_` graph engine expansion:** Added cross-resource relational checks across VPCs, IAM roles, subnets, and gateways.
* **Security patch (`CVE-2026-0303`):** Highlighted risk of auto-loading configuration files when scanning untrusted IaC directories, prompting explicit config-file discipline.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--framework` | CLI flag | Limits scan to selected IaC types | Reduces Python scan latency in Lane 2 |
| `--output sarif` | CLI flag | Emits `SARIF 2.1.0` | Ingested beside `ast-grep-core` in `srx-verify` |
| `--config-file` | CLI flag | Pins trusted config path | Avoids untrusted repo `.checkov.yaml` auto-load |
| `--no-guide` | CLI flag | Suppresses interactive cloud prompts | Always set inside `srx-sandbox` |
| `RENDER_EDGES_DUPLICATE_ITER_COUNT` | Env var | Tunes graph edge-duplication cap | Documented workaround for large monorepos |
| `--bc-api-key` | CLI flag | Connects to Prisma Cloud SaaS | Forbidden in `AirgapLocal` mode |

---

## Developer Workflow Analysis

1. **Fast Rust IaC check:** `srx-verify` runs `10–20` high-signal pure-Rust `ast-grep-core` rules (root containers, public buckets, wildcard IAM, unpinned images) in milliseconds.
2. **Optional compliance pass:** When CIS/SOC 2 breadth is required, `srx doctor` finds user-installed `checkov` and launches it inside `srx-sandbox` with `--no-guide`, explicit config path, and egress blocked.
3. **Suppression triage:** Inline `# checkov:skip` comments and `.checkov.yaml` entries surface as `TrustRank::RepoUnverified` audit rows until signed off.
4. **Unified view:** `SARIF 2.1.0` results render beside native diagnostics across `srx-tui`, `srx-ui`, and `srx-web`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,234` GitHub stars on `bridgecrewio/checkov`, release `3.4.15`, pushed `2026-12-17`, SPDX `Apache-2.0`.
* **Policy catalog:** `1,000+` built-in YAML/Python policies across Terraform, OpenTofu, Kubernetes, Dockerfiles, CloudFormation, Helm, ARM, and Bicep.
* **Monorepo graph RAM/time:** Exact `CKV2_` memory spikes and cold-start latency versus pure-Rust `ast-grep-core` rules remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Disclosed advisory (`CVE-2026-0303`):** Auto-loading configuration when running Checkov against untrusted IaC directories creates local code-execution exposure unless explicit trusted config paths are enforced.
* **Transitive dependency CVEs (pain point):** Enterprise image scanners frequently flag High/Critical CVEs inside Checkov's Python stack (`urllib3`, parsers), breaking CI runner gates.
* **Graph memory & debugging lag (pain point):** `CKV2_` in-memory graphs slow pre-commit hooks on large Terraform estates and trigger edge-duplication caps with opaque `LOG_LEVEL=debug` dumps.
* **Custom Python rule fragility (pain point):** Minor upgrades silently break custom Python checks dependent on internal parser APIs.
* **Untrusted skip noise (pain point):** `# checkov:skip` comments accumulate debt and hide real misconfigurations unless audited.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Apache-2.0` license; `1,000+` CIS/SOC 2/PCI-DSS/HIPAA policies; broad IaC format support including Terraform plans; cross-resource `CKV2_` graph engine; `SARIF 2.1.0` output. |
| **Weaknesses** | Heavy Python runtime and dependency CVE footprint; slow/memory-hungry `CKV2_` graphs on monorepos; opaque graph debugging; `CVE-2026-0303` auto-load hazard; cloud upsell boundary. |
| **Opportunities** | Keeping Checkov strictly optional `Interop` gives regulated enterprises deep compliance breadth while solo devs stay zero-Python with pure-Rust `ast-grep-core`. |
| **Threats** | Breaking parser changes on rapid cloud schema churn; CI runners banning Python-heavy images due to transitive dependency CVEs. |

### Strategic Takeaways

* **SO:** Ship `10–20` high-signal pure-Rust `ast-grep-core` IaC rules by default and detect host-installed `checkov` for optional `VerifyLane 2` compliance scans.
* **WO:** Always pass explicit trusted `--config-file` and `--no-guide` inside an egress-blocked `srx-sandbox` to neutralize `CVE-2026-0303` and outbound calls.
* **ST:** Treat every `# checkov:skip` and repo `.checkov.yaml` override as `TrustRank::RepoUnverified` requiring operator sign-off.
* **WT:** Never bundle Python, pip wheels, or Checkov inside Sharbh release artifacts.

---

## Competitive Positioning and TCO

| Dimension | `Checkov` (`3.4.15`) | `ast-grep-core` (Native) | Commercial Prisma Cloud | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | Commercial SaaS | `MIT` core + optional `Interop` |
| **Idle Footprint** | Heavy Python venv + graph RAM | In-process Rust library | Cloud backend | Zero Python in core builds |
| **Offline / Air-Gap** | Local rules (block egress) | Fully offline | Cloud-required | `AirgapLocal` default |
| **Extensibility** | YAML + Python `CKV2_` checks | Tree-sitter YAML/Rust | Proprietary UI | Unified `SARIF 2.1.0` triage |
| **Governance / Risk** | Python CVEs + auto-load risk | Minimal static deps | Vendor lock-in | Trusted config + `RepoUnverified` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cloud Platform Engineer** | Catch Terraform/K8s misconfigs before apply. | Slow `CKV2_` graphs bog down local pre-commit hooks. | Low; keep Checkov in async CI / Lane 2. | Instant `ast-grep-core` rules locally + optional Checkov. |
| **Compliance Officer** | Map IaC scans to CIS, SOC 2, and HIPAA controls. | Alert fatigue and undocumented `# checkov:skip` debt. | Low; standard `SARIF 2.1.0` exports. | Explicit audit rows for every skipped policy ID. |
| **Security Engineer** | Scan untrusted PRs without executing attacker configs. | Auto-loaded `.checkov.yaml` risk (`CVE-2026-0303`). | Low; explicit config flag in runner wrapper. | `srx-sandbox` isolation + explicit trusted `--config-file`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo provides `.checkov.yaml` masquerading as org policy. | Pin explicit `--config-file` outside repo. | Default CLI auto-loads local config (`CVE-2026-0303`). |
| **Tampering** | Untrusted PR inserts `# checkov:skip=CKV_...` to hide public bucket. | Inline reason comment logged in output. | Needs `TrustRank::RepoUnverified` policy review. |
| **Repudiation** | Compliance check bypassed locally with `--skip-check`. | `SARIF` lists executed rules only. | Needs `srx-audit.db` receipt recording skipped IDs. |
| **Information Disclosure** | `--bc-api-key` or metadata flags upload IaC structure externally. | Offline mode omits API key; `--no-guide`. | Block network egress inside `srx-sandbox`. |
| **Denial of Service** | Massive Terraform graph hits memory limit or edge duplication loop. | `RENDER_EDGES_DUPLICATE_ITER_COUNT` cap. | Needs hard wall-clock/memory limits per Lane 2 run. |
| **Elevation of Privilege** | Auto-loaded Python custom check executes arbitrary code (`CVE-2026-0303`). | Never load untrusted repo custom check dirs. | Run strictly inside `srx-sandbox` with no secrets. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted `.checkov.yaml` auto-load (`CVE-2026-0303`)** | Critical | Medium | Code execution on untrusted repo scan | Sandbox / flag audit | Enforce explicit trusted `--config-file` + sandbox. |
| **Transitive Python dependency CVE** | High | High | CI container gate blocked | `osv-scanner` / image scan | Keep Checkov external; isolate in disposable image. |
| **`CKV2_` graph edge duplication stall** | Medium | Medium | Hung or slow CI IaC scan | Timeout / warning log | Limit `--framework`, raise cap cautiously, record gap. |
| **Silent `# checkov:skip` abuse in PR** | High | Medium | Public S3 / wildcard IAM merged | `srx-verify` diff audit | Require operator-signed receipt for skips. |
| **Breaking custom Python check on upgrade** | Medium | Medium | Missing custom org policy checks | CI test run | Pin Checkov version; prefer declarative YAML checks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud platform engineers, DevSecOps teams, and compliance officers mapping Terraform, OpenTofu, Kubernetes, and Dockerfile IaC to CIS, SOC 2, PCI-DSS, and HIPAA. |
| **Positioning & Messaging** | Palo Alto Networks positions `Checkov` as a comprehensive `Apache-2.0` IaC scanner (`1,000+` policies plus `CKV2_` cross-resource graphs) bridging CLI runs to Prisma Cloud. |
| **Distribution & Acquisition Channels** | PyPI (`checkov`), Docker images, `pre-commit` hooks, VS Code and JetBrains plugins, GitHub Actions, and `bridgecrewio/checkov` (`3.4.15`, `9,236` stars). |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` CLI (`$0`). Central dashboards, drift tracking, and enterprise governance upsell into commercial Prisma Cloud (`Undisclosed` quotes here). |
| **Sales Motion & Adoption Loop** | Developers run `checkov -d .` in `pre-commit` or CI (`--output sarif`), accumulate `# checkov:skip` exceptions, and upgrade to Prisma Cloud (`--bc-api-key`). |
| **Ecosystem, Partnerships & Moats** | Broadest `1,000+` compliance policy catalog, Terraform plan JSON evaluation, and Palo Alto Networks Prisma Cloud enterprise reach create strong retention. |
| **Retention, Expansion & Risks** | `CVE-2026-0303` untrusted `.checkov.yaml` auto-loading, Python CVE noise, slow `CKV2_` monorepo graphs, and breaking custom Python checks frustrate CI teams. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run instant pure-Rust `ast-grep-core` IaC rules (`10–20` high-signal checks) natively in `srx-verify`. Invoke host-installed `checkov` optionally in `VerifyLane 2` via `srx doctor` without bundling Python.
* **Zero-lock-in land-and-expand path:** Launch `checkov` inside egress-blocked `srx-sandbox` with `--no-guide` and an explicit trusted `--config-file` (neutralizing `CVE-2026-0303`). Triage `SARIF 2.1.0` reports alongside native diagnostics.
* **Boundary messaging:** Keep `checkov` optional for deep CIS or SOC 2 breadth while Sharbh flags `# checkov:skip` and `.checkov.yaml` bypasses as `TrustRank::RepoUnverified` until an operator signs an `srx-audit.db` receipt.

---

## How Sharbh Surpasses or Uses This

### What Makes Checkov Effective Today

* Broad `Apache-2.0` IaC coverage (`1,000+` policies) spanning Terraform, OpenTofu, Kubernetes, Dockerfiles, and CloudFormation with cross-resource `CKV2_` graphs and `SARIF 2.1.0` output.

### How Sharbh Outperforms or Uses It

* **Zero-Python fast path:** Ships `10–20` high-signal pure-Rust `ast-grep-core` (`MIT`) IaC rules catching root containers, public buckets, wildcard IAM, and unpinned images in milliseconds.
* **Optional external `Interop`:** `srx doctor` detects host-installed `checkov`; `srx-verify` executes it inside `srx-sandbox` with `--no-guide`, explicit trusted `--config-file`, and egress disabled under `AirgapLocal`.
* **Untrusted suppression policy:** Parses `# checkov:skip` comments and `.checkov.yaml` overrides as `TrustRank::RepoUnverified`, displaying explicit audit rows until an operator signs a scoped receipt.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles a Python interpreter, pip lockfile, or Checkov wheel inside Sharbh release binaries.
* Never allows repo `.checkov.yaml` or `# checkov:skip` comments to silence `UserGlobal` policy rules.
* Never requires a Prisma Cloud or Bridgecrew API key for local IaC verification.

---

## Primary Sources

* [bridgecrewio/checkov GitHub repository](https://github.com/bridgecrewio/checkov)
* [Checkov Official Documentation](https://www.checkov.io/)
* [Palo Alto Networks Security Advisory — CVE-2026-0303](https://security.paloaltonetworks.com/)
* [Checkov Releases (`3.4.15`)](https://github.com/bridgecrewio/checkov/releases)

---

## Cross-References

* [ast-grep-core Dossier](../ast-grep-core/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
