# Checkov

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [bridgecrewio/checkov](https://github.com/bridgecrewio/checkov)
* **Access & License:** **`Apache-2.0`** (Bridgecrew / Palo Alto Networks open-source project)
* **Language / Stack:** **Python** CLI + graph policy engine + YAML/Python checks
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Checkov** (`bridgecrewio/checkov`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bridgecrewio/checkov` | SPDX `Apache-2.0` | release `3.4.15` | stars `9,234` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Checkov evaluates Infrastructure-as-Code (IaC) files for cloud misconfigurations and compliance policy violations before deployment. It supports Terraform, OpenTofu, Kubernetes manifests, Dockerfiles, CloudFormation, Helm, ARM, Bicep, and CI workflow files.

* **Dual policy engines:** Checkov runs attribute checks against single resource blocks and graph checks across module links and variable references.
* **Wide framework coverage:** Its built-in catalog contains over one thousand YAML and Python policies mapped to CIS, SOC 2, PCI-DSS, and HIPAA controls.
* **Standard report output:** Checkov outputs **`SARIF 2.1.0`**, JSON, JUnit XML, CycloneDX, and CLI tables.
* **Inline suppressions:** Authors suppress checks with `# checkov:skip=CKV_ID:reason` comments or `.checkov.yaml` skip lists.
* **Plan and state inspection:** Checkov parses `terraform show -json` outputs and OpenTofu plans to check resolved runtime values.
* **Optional cloud tie-in:** Flags like `--bc-api-key` upload scan metadata to Prisma Cloud / Bridgecrew web dashboards. Offline mode omits API keys.

```mermaid
flowchart LR
  IaC["Terraform, OpenTofu, K8s, Dockerfile"] --> Native["Sharbh ast-grep-core (10-20 IaC Rules)"]
  IaC --> External["Optional Python Checkov CLI (srx-sandbox)"]
  External -->|"SARIF 2.1.0"| Verify["srx-verify Triage"]
  Skip["# checkov:skip Annotations"] -->|"TrustRank::RepoUnverified"| Verify
  Native --> Verify
  Verify --> Gate["Policy Gate and Diff View"]
```

---

## Surface Audit

| Surface | Upstream Support Status | Notes |
| --- | --- | --- |
| `CLI` | Primary | Python CLI (`checkov -d .`, `--framework`, `--output sarif`, `--skip-check`, `--compact`, `--quiet`, `--config-file`). Also distributed as container images and `pre-commit` hooks. |
| `TUI` | None | No interactive terminal UI ships upstream. Output uses static ANSI tables or JSON. |
| `Desktop GUI` | None | No standalone desktop application exists. |
| `IDE` | Plugin (via Prisma Cloud / Bridgecrew) | Official VS Code and JetBrains extensions call Checkov locally or fetch cloud policies when linked to Prisma Cloud. |
| `Web` | Commercial cloud / CI view | GitHub Actions and GitLab templates push `SARIF 2.1.0` to repository security tabs. Full trend dashboards require Prisma Cloud (Palo Alto Networks). |
| `Mobile` | None | No native iOS or Android client exists. |
| `Tablet` | None | No native tablet client exists. |
| `TV` | None | No TV dashboard client exists. |

---

## Architectural Trade-offs & Limitations

* **Python runtime weight:** Checkov requires Python, virtual environments, and dozens of third-party packages. Startup latency and idle memory exceed native Rust tools by orders of magnitude.
* **Untrusted skip annotations:** Inline `# checkov:skip` comments and repository `.checkov.yaml` files sit inside the scanned code. An untrusted PR or agent patch can add skips to hide policy violations.
* **Cloud upsell boundary:** Deep SCA, secrets correlation, and central policy dashboards shift users toward proprietary Prisma Cloud accounts.
* **Maintenance breadth vs core size:** Cloud provider schemas change each week. Sharbh avoids a duplicate thousand-rule Python policy catalog inside the ADE core.
* **Air-gap considerations:** Certain metadata flags and update checks attempt outbound HTTPS calls. Sandboxed invocations must block egress under `AirgapLocal`.
* **Verdict rationale:** The `Apache-2.0` license permits external invocation, and Checkov covers IaC compliance rules. Python runtime cost keeps it external `Interop`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Broad framework coverage spans Terraform, OpenTofu, Kubernetes, Dockerfiles, and CloudFormation under one CLI.
* Graph-based evaluation resolves cross-resource references that single-file regex checks miss.
* `SARIF 2.1.0` output feeds pull-request reviews and policy gates.

### How Sharbh Outperforms or Uses It

* **Zero-Python fast path:** Sharbh ships roughly 10 to 20 high-signal IaC rules in pure Rust with `ast-grep-core` (`MIT`). Common defects (root containers, public buckets, wildcard IAM roles, unpinned images) trigger in milliseconds with zero Python startup tax.
* **Optional external `Interop`:** When teams need full CIS or SOC 2 coverage, `srx doctor` detects a host-installed `checkov` binary. `srx-verify` executes it out-of-process inside `srx-sandbox` with `--no-guide` and network egress disabled under `AirgapLocal`.
* **Untrusted suppression policy:** Sharbh parses `# checkov:skip` comments and `.checkov.yaml` overrides with `TrustRank::RepoUnverified`. Skipped rules appear as explicit audit rows until an operator signs a scoped receipt.
* **Unified diff display:** `SARIF 2.1.0` findings render beside native `ast-grep-core` diagnostics in `srx-tui`, `srx-ui`, and `srx-web`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles a Python interpreter, pip lockfile, or Checkov wheel inside Sharbh release binaries.
* Never allows `# checkov:skip` comments or repo `.checkov.yaml` files to suppress `UserGlobal` policy rules without operator review.
* Never requires a Prisma Cloud or Bridgecrew API key for local IaC verification.
* Never duplicates a thousand-rule cloud compliance catalog inside Sharbh core crates.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
