# Terraform

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [hashicorp/terraform](https://github.com/hashicorp/terraform) *(`developer.hashicorp.com/terraform`)*
* **Access & License:** Source-available, **`BSL-1.1`** *(IBM Corp. Business Source License with competitive-offering restriction; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Go** (`go 1.27.4`, built with `Go 1.26.11` in `v1.17.3`) declarative `HCL` infrastructure-as-code engine (`internal/`, `commands.go`, `provider_source.go`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Terraform** (`hashicorp/terraform`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/terraform` | SPDX `NOASSERTION` | release `v1.17.3` | stars `50,607` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `terraform init`, `plan`, `apply`, `destroy`, `state`, and `test` Go CLI (`commands.go`). |
| **TUI** | None | Streaming stdout plan/apply diffs only. |
| **Desktop GUI** | None | Headless CLI paired commercially with HCP Terraform cloud console. |
| **IDE** | Partial | External language server (`terraform-ls`) and VS Code extensions (separate repos). |
| **Web** | Partial | Commercial HCP Terraform SaaS web UI; not part of core OSS/source-available CLI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `BSL-1.1` disqualification (`LICENSE`):** Licensor is **International Business Machines Corporation (IBM)**; `Terraform 1.6.0+` prohibits offering hosted or embedded products competing with IBM's paid Terraform offerings (`AGENTS.md` Section 1).
* **Open alternatives recommended:** Use [OpenTofu](../opentofu/README.md) (`MPL-2.0` external CLI `Interop`), [Pulumi](../pulumi/README.md) (`Apache-2.0`), or [Crossplane](../crossplane/README.md) (`Apache-2.0`).
* **Go toolchain note (`v1.17.3`):** Release `v1.17.3` (`2026-12-02`) contains dependency bumps (`#39564`) and builds with `Go 1.26.11` (`#39540`) while `go.mod` specifies `go 1.27.4` with `godebug winsymlink=0`.
* **No source, schema, or runtime linkage:** Sharbh excludes Terraform source code, `HCL` AST libraries, provider schemas, and binary bundling completely.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Terraform:** Source-available **`BSL-1.1`** (IBM Corp.) violates Sharbh's strict open-source `Apache-2.0` clean-room allowlist (`AGENTS.md` Section 1).
* **Declarative `HCL` graph engine:** Parses `HCL` blocks into a directed acyclic resource graph supporting parallel `plan` diffs and `apply` mutations.
* **Provider `gRPC` plugin protocol:** Decouples core state execution from cloud API calls (`AWS`, `GCP`, `Azure`, `Kubernetes`) via external provider plugins.
* **Remote state locking:** Persists resource mappings and sensitive outputs inside state files (`S3`, `GCS`, `HCP`), requiring encryption and locking.
* **Plan/apply review discipline:** Clean-room lesson — separate read-only `plan` diff generation (stripped creds where possible) from human-gated `apply` writes.
* **Clean-room `Apache-2.0` path in Sharbh:** Keep Sharbh's core orchestrator pure Rust (`srxd`, `srx-sandbox`, `srx-policy`) and direct `HCL` estates to external **`OpenTofu`** (`MPL-2.0` out-of-process `Interop`) or **`Crossplane`** (`Apache-2.0`).

```mermaid
flowchart LR
    Repo["User HCL IaC Repository"] --> Block["Sharbh Policy: Terraform BSL-1.1 Disqualified"]
    Block -.->|"Recommended External Interop"| Alt["OpenTofu (MPL-2.0 CLI) / Crossplane (Apache-2.0)"]
    Alt --> Sbx["srx-sandbox (Plan Diff + Human Gate)"]
```

---

## Release Notes and Feature Evolution

* **`v1.17.3` (`2026-12-02`, pushed `2026-12-23`, `50,606` stars, `NOASSERTION` / `BSL-1.1`):** Patch release containing dependency bumps (`#39564`) and Go builder upgrade to `Go 1.26.11` (`#39540`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/hashicorp/terraform`, `go 1.27.4`, `godebug winsymlink=0`, `LICENSE` (`BSL-1.1`, IBM Corp.).
* **Repo layout:** `internal/`, `docs/`, `commands.go`, `provider_source.go`, `BUGPROCESS.md`, `BUILDING.md`.
* **Telemetry:** Root includes `telemetry.go` and `checkpoint.go` (version-check ping patterns Sharbh avoids).

---

## Developer Workflow Analysis

1. **Enforce `BSL-1.1` exclusion:** Block all Terraform source, provider schemas, and runtime embedding inside Sharbh's `Apache-2.0` core.
2. **Route HCL users to OpenTofu:** Recommend Linux Foundation's `OpenTofu` (`MPL-2.0` external CLI `Interop`) for teams migrating off `BSL-1.1` Terraform.
3. **Never inspect plaintext state:** Remind external users that `terraform.tfstate` frequently stores raw cloud passwords and keys.
4. **Separate `plan` from `apply`:** Mirror the clean-room diff-then-gate pattern across Sharbh's `srx-sandbox` and `srx-policy` workflows.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `50,606` stars and `10,602` forks on `hashicorp/terraform` (`BSL-1.1` / `NOASSERTION`), release `v1.17.3`.
* **Graph plan/apply timings:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` commercial/legal risk:** IBM's `Additional Use Grant` prohibits hosted or embedded "competitive offerings," creating legal ambiguity for ADEs, CI platforms, and SaaS tools.
* **Plaintext secrets in `.tfstate`:** State files routinely embed database passwords, private keys, and tokens in clear JSON.
* **Ambient cloud credentials & `checkpoint.go`:** Running `apply` with broad IAM creds risks irreversible cloud deletions; default checkpoint calls send version-check telemetry.
* **User pain points:** Post-`1.5.x` `BSL-1.1` relicensing backlash; IBM acquisition uncertainty; state-drift debugging and locking errors.

---

## SWOT Analysis

* **Strengths:** Massive historical brand (`50,606` stars, `10,602` forks), universal provider ecosystem, and proven `plan`/`apply` UX.
* **Weaknesses:** **`BSL-1.1` source-available restriction** (IBM Corp.) disqualifies inclusion or embedding in Sharbh's `Apache-2.0` core; plaintext `.tfstate` secrets; `checkpoint.go` telemetry.
* **Opportunities:** Open-source **`OpenTofu`** (`MPL-2.0` external CLI), **`Pulumi`** (`Apache-2.0`), and **`Crossplane`** (`Apache-2.0`) capture Sharbh's `IaC` `Interop` lane cleanly.
* **Threats:** Ongoing enterprise migration from `BSL-1.1` Terraform to OpenTofu and Kubernetes-native control planes (`Crossplane`).

---

## Competitive Positioning and TCO

| Dimension | Terraform (`v1.17.3`) | Sharbh IaC Routing (`Apache-2.0` Core) |
| --- | --- | --- |
| Primary license | **`BSL-1.1` (Disqualified)** | Clean-room `Apache-2.0` core |
| Licensor / governance | IBM Corp. (HashiCorp) | Open `Apache-2.0` / DCO |
| Code reuse in Sharbh | Zero (excluded) | First-party `srx-sandbox` |
| Open alternative | OpenTofu / Crossplane / Pulumi | Clean external `Interop` |
| State secret hygiene | Plaintext `.tfstate` JSON | Masked diffs + state encryption note |
| Telemetry default | `checkpoint.go` version ping | Opt-in only (zero phone-home) |

* **Operational TCO:** Eliminates `BSL-1.1` legal exposure and competitive-offering ambiguity completely inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / cloud engineer:** Wants predictable declarative `plan` diffs and state-tracked cloud provisioning without vendor licensing lock-in.
* **Legal / compliance team:** Wants strict zero-linkage exclusion of IBM `BSL-1.1` source code, schemas, and binaries from Sharbh's `Apache-2.0` codebase.
* **Security engineer:** Wants encrypted state hygiene, zero phone-home telemetry, and human gates before destructive cloud applies.
* **Switching costs:** Low when migrating to `OpenTofu` (`MPL-2.0` drop-in `HCL` fork); high when rewriting to `Crossplane` or `Pulumi`.

---

## STRIDE Threat Model

| Category | Risk in Terraform (`v1.17.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised provider binary | Require GPG/checksum pins in `OpenTofu` |
| **Tampering** | `BSL-1.1` code enters `Apache-2.0` repo | Enforce CI license exclusion gate |
| **Repudiation** | Ad-hoc local `apply` unlogged | Log approvals in `srx-audit.db` |
| **Information Disclosure** | Secrets inside `.tfstate` JSON | Never commit/expose state to agents |
| **Denial of Service** | Stale state lock blocks team | Isolate sandboxes; human gate writes |
| **Elevation of Privilege** | Broad IAM creds in local `apply` | Strip cloud creds during offline checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `BSL-1.1` code/binary bundled in Sharbh | Legal / license violation | Critical | CI license audit | Hard-exclude Terraform (`Disqualified`) |
| `.tfstate` pasted into agent prompt | Cloud secret exposure | Critical | Secret redactor | Block state files from AI context |
| Unapproved `apply` destroys prod DB | Production outage | Critical | Action policy | Gate mutating IaC via human review |
| IBM `Additional Use Grant` dispute | Commercial restriction | High | Legal policy | Direct users to `OpenTofu` / `Crossplane` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise cloud teams, SREs, and Fortune 500 IT orgs managing multi-cloud infrastructure on HCP Terraform / Enterprise. |
| **Positioning & Messaging** | Markets multi-cloud infrastructure as code (`developer.hashicorp.com/terraform`, `v1.17.3`) backed by IBM/HashiCorp. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/terraform` (`50,606` stars), HashiCorp APT/RPM/Homebrew taps, Terraform Registry, and HCP Terraform. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` CLI paired with paid HCP Terraform and Enterprise tiers. Post-IBM-acquisition standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Enterprise top-down expansion from historical open-source adoption into paid HCP remote state, Sentinel policy, and private registries. |
| **Ecosystem, Partnerships & Moats** | Largest historical `HCL` provider/module catalog, `50,606`-star mindshare, and IBM enterprise sales distribution. |
| **Retention, Expansion & Risks** | Deep `HCL` estate inertia; `BSL-1.1` relicensing drove permanent ecosystem split with `OpenTofu` (Linux Foundation). |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Keep Sharbh 100% free of `BSL-1.1` code or bundling while supporting open `IaC` workflows (`OpenTofu`, `Crossplane`, `Pulumi`).
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Pair Sharbh's `srx-sandbox` diff-and-gate UX cleanly with `OpenTofu` (`MPL-2.0` external CLI) for drop-in `HCL` compatibility.
* **Auditability & governance counter-messaging:** Guarantee zero IBM `BSL-1.1` competitive-use restrictions, zero `checkpoint.go` phone-home, and strict `.tfstate` secret blocking (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Terraform Effective Today

* Established the modern `plan`/`apply` `IaC` workflow (`50,606` stars, `10,602` forks) and built the largest historical multi-cloud provider catalog.

### How Sharbh Outperforms or Uses It

* **Zero `BSL-1.1` legal exposure:** Excludes Terraform completely from Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Open `IaC` `Interop`:** Directs `HCL` teams to `OpenTofu` (`MPL-2.0` external CLI), `Pulumi` (`Apache-2.0`), or `Crossplane` (`Apache-2.0`).
* **Zero phone-home & state guards:** Avoids `checkpoint.go`-style telemetry and blocks plaintext `.tfstate` files from agent prompts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Source-available `BSL-1.1` licensing restricting competitive hosting or embedding.
* Plaintext secrets stored inside local JSON state files.
* Default outbound version-check telemetry inside CLI execution.

---

## Primary Sources

* [hashicorp/terraform Repository (BSL-1.1)](https://github.com/hashicorp/terraform)
* [Terraform `LICENSE` (BSL-1.1, IBM Corp.)](https://github.com/hashicorp/terraform/blob/main/LICENSE)
* [Terraform `v1.17.3` Release Notes](https://github.com/hashicorp/terraform/releases/tag/v1.17.3)
* [Terraform Official Documentation](https://developer.hashicorp.com/terraform)

---

## Cross-References

* [OpenTofu Dossier](../opentofu/README.md)
* [Pulumi Dossier](../pulumi/README.md)
* [Crossplane Dossier](../crossplane/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
