# OpenTofu

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [opentofu/opentofu](https://github.com/opentofu/opentofu) *(`opentofu.org`)*
* **Access & License:** Open-source copyleft, **MPL-2.0** *(file-level copyleft; external out-of-process CLI `Interop` only — zero source or crate linkage)*
* **Language / Stack:** **Go** declarative IaC engine (`cmd/`, `internal/states`, `internal/plans`, `internal/encryption`, `internal/plugin6`, `internal/oci`, `.licensei.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenTofu** (`opentofu/opentofu`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `opentofu/opentofu` | SPDX `MPL-2.0` | release `v1.13.13` | stars `31,321` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tofu` Go binary (`cmd/`, `internal/command`, `internal/repl`, `internal/tfdiags`). |
| **TUI** | None | Rich terminal plan/diff output (`internal/terminal`); no full-screen TUI. |
| **Desktop GUI** | None | Headless IaC CLI. |
| **IDE** | Partial | Community HCL/OpenTofu LSP extensions exist outside the core repo. |
| **Web** | Partial | Docs website (`website/`) plus external backend/cloud state integrations (`internal/cloud`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `MPL-2.0` boundary:** Under `AGENTS.md` Section 1–2, `MPL-2.0` excludes OpenTofu from Sharbh source copying or library linkage; Sharbh permits out-of-process `tofu` CLI invocation strictly as optional `Interop`.
* **Built-in state encryption:** `internal/encryption/` implements native client-side encryption for state and plan files.
* **OCI and plugin v6 internals:** `internal/` includes `oci/`, `plugin6/`, `providercache/`, `flock/`, `moduletest/`, `refactoring/`, `genconfig/`, and `didyoumean/`.
* **License governance:** Root repo ships `.licensei.toml`, `CHARTER.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`, and OpenSSF Best Practices badge (`10508`).

---

## Core Concepts and Technical Mechanisms

* **Declarative infrastructure DAG:** Parses HCL configs (`internal/configs`, `internal/lang`) into dependency graphs (`internal/dag`) driving plans (`internal/plans`) and state transitions (`internal/states`).
* **Encrypted state files:** `internal/encryption/` protects sensitive cloud outputs inside remote backends (`internal/backend`) and local state snapshots.
* **Rapid security-patch response:** Releases `v1.13.13` and `v1.12.15` (`2026-12-22`) resolve `GHSA-3mc8-9hxh-qf8w`, five days after `v1.13.12` (`2026-12-17`) resolved `GHSA-6v8p-grxf-g7q5`, `CVE-2026-88922`, `CVE-2026-19585`, and `CVE-2026-97053`.
* **Cross-version backport discipline:** Maintains parallel patched minor branches (`v1.12.15` and `v1.13.13`) on the same day for security advisories.
* **OCI module and provider caching:** `internal/oci`, `internal/getmodules`, `internal/getproviders`, and `internal/providercache` streamline offline/enterprise mirroring.
* **Why Sharbh uses it as Interop:** Sharbh never builds a cloud IaC engine or links `MPL-2.0` Go code; instead it invokes an operator-installed `tofu` binary out-of-process inside `srx-sandbox` (defaulting to read-only `plan` previews, gating `apply` behind explicit human approval).

```mermaid
flowchart LR
    HCL["Target Repo (.tf / .tofu)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Out-of-Process MPL-2.0 Interop"| Tofu["tofu v1.13.13 (Go CLI)"]
    Tofu --> Plan["internal/dag + plans + encryption"]
    Plan --> Gate["Human Approval Gate (before apply)"]
```

---

## Release Notes and Feature Evolution

* **`v1.13.13` (`2026-12-22`, pushed `2026-12-22`, `31,321` stars, `1,482` forks, `MPL-2.0`):** Resolves security advisory `GHSA-3mc8-9hxh-qf8w`.
* **`v1.12.15` (`2026-12-22`):** Backports the fix for `GHSA-3mc8-9hxh-qf8w` to the `1.12` series.
* **`v1.13.12` (`2026-12-17`):** Resolves `GHSA-6v8p-grxf-g7q5`, `CVE-2026-88922`, `CVE-2026-19585` (`#4920`), and `CVE-2026-97053` (`#4960`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Core internals (`internal/`):** `addrs`, `backend`, `builtin`, `checks`, `cloud`, `command`, `communicator`, `configs`, `dag`, `depsfile`, `encryption`, `engine`, `experiments`, `flock`, `genconfig`, `getmodules`, `getproviders`, `grpcwrap`, `lang`, `linting`, `moduletest`, `oci`, `plans`, `plugin`, `plugin6`, `providercache`, `providers`, `provisioners`, `refactoring`, `registry`, `repl`, `states`, and `tfdiags`.
* **Governance and tooling:** `CHARTER.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`, `.licensei.toml`, `.golangci.yml`, `AGENTS.md`, `rfc/`, and `e2e/`.

---

## Developer Workflow Analysis

1. **Install `tofu` externally:** Operator installs a patched `tofu` release (`v1.13.13+` / `v1.12.15+`) outside Sharbh core.
2. **Validate and plan:** Sharbh agent executes read-only `validate`, `linting`, and `plan` steps inside `srx-sandbox` with scoped cloud credentials.
3. **Require human approval:** Operator reviews diff plans, encrypted state config, and provider lockfiles before any destructive `apply`.
4. **Record receipts:** Sharbh logs the `tofu` version, plan checksum, and approval outcome in `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `31,321` stars, `1,482` forks, and `384` open issues on `opentofu/opentofu` (`MPL-2.0`), release `v1.13.13`.
* **Security velocity:** Five tracked advisories/CVEs patched across `v1.13.12`–`v1.13.13` within five days (`2026-12-17` to `2026-12-22`). `Unmeasured` runtime latency inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High advisory cadence:** Frequent severe advisories (`GHSA-3mc8-9hxh-qf8w`, `GHSA-6v8p-grxf-g7q5`, `CVE-2026-88922`, `CVE-2026-19585`, `CVE-2026-97053`) require keeping external `tofu` binaries patched immediately.
* **Provider plugin execution:** `plugin/` and `plugin6/` execute third-party Go provider binaries with full access to cloud credentials unless sandboxed.
* **`MPL-2.0` boundary:** Source code is excluded from Sharbh's `Apache-2.0` core; only out-of-process CLI invocation is allowed.
* **User pain points:** `384` open issues; state-file secret handling requires explicit `internal/encryption/` setup; provider drift across clouds.

---

## SWOT Analysis

* **Strengths:** Active Linux Foundation/CNCF-aligned governance (`31,321` stars), native state encryption (`internal/encryption/`), fast security backports (`v1.13.13` / `v1.12.15`), OCI modules, and OpenSSF Best Practices badge.
* **Weaknesses:** `MPL-2.0` copyleft prohibits source/crate reuse; high frequency of security advisories requiring vigilant patching; external provider plugin attack surface.
* **Opportunities:** Clean `Interop` IaC target letting Sharbh orchestrate policy-gated `plan` reviews while refusing unapproved `apply` runs.
* **Threats:** Competes with `pulumi` (`Apache-2.0`) and commercial IaC suites for cloud engineering teams.

---

## Competitive Positioning and TCO

| Dimension | OpenTofu (`v1.13.13`) | Sharbh IaC Policy Layer (`srx`) |
| --- | --- | --- |
| Primary license | `MPL-2.0` (out-of-process only) | Clean-room `MIT` core |
| Runtime | External Go binary + `plugin6/` | Pure-Rust host + `srx-sandbox` |
| State encryption | Native `internal/encryption/` | Secret-scrubbed plan receipts |
| Advisory cadence | `5` fixes in Dec `2026` alone | Advisory version floor in `srx doctor` |
| Destructive safety | CLI flags / operator discipline | Fail-closed human gate before `apply` |
| Role in Sharbh | Optional external IaC `Interop` | Policy, sandbox, and audit broker |

* **Operational TCO:** Avoids maintaining a custom IaC engine while keeping `MPL-2.0` cleanly isolated outside Sharbh's `MIT` binary boundary.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants declarative HCL graphs, `internal/encryption/`, and OCI provider caching without proprietary IaC licensing.
* **Security operator:** Wants same-day patched `v1.13.13` / `v1.12.15` releases and zero unapproved `apply` commands from coding agents.
* **Compliance team:** Wants strict separation between `MPL-2.0` external CLI binaries and `MIT` Sharbh core crates.
* **Switching costs:** Low from HCL/Terraform setups; high if rewriting large HCL estates into typed general-purpose languages.

---

## STRIDE Threat Model

| Category | Risk in OpenTofu (`v1.13.13`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Malicious provider binary substituted in cache | Verify provider lockfile hashes + `getproviders` |
| **Tampering** | Agent runs `tofu apply` without review | Block `apply`/`destroy` behind human approval |
| **Repudiation** | Remote state change lacks local receipt | Log `tofu` version + plan hash in `srx-audit.db` |
| **Information Disclosure** | Unencrypted state leaks cloud secrets | Require `internal/encryption/` + scrub stdout |
| **Denial of Service** | Unpatched advisory or runaway plan loop | Enforce `v1.13.13+` floor + sandbox timeout |
| **Elevation of Privilege** | Vulnerable `tofu` / `plugin6` accesses host | Isolate CLI and plugins inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unpatched `tofu` (< `v1.13.13`) invoked | Exposure to `GHSA-3mc8-9hxh-qf8w` | Critical | Version check | Warn/block outdated CLI in `srx doctor` |
| Autonomous agent executes `tofu destroy` | Production outage | Critical | Command allowlist | Permit `plan`/`validate` only without approval |
| State file committed unencrypted | Cloud secret leak | High | Secret scan | Enforce `.gitignore` + `internal/encryption/` |
| `MPL-2.0` file copied into Sharbh core | License violation | High | CI license audit | Keep strictly out-of-process `Interop` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Infrastructure engineers, SRE teams, and enterprises managing declarative HCL cloud infrastructure who prefer open-source governance over proprietary IaC licenses. |
| **Positioning & Messaging** | Markets open-source declarative IaC (`opentofu.org`, `v1.13.13`) with native state encryption (`internal/encryption/`), OCI modules, and OpenSSF Best Practices (`10508`) under `MPL-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `opentofu/opentofu` (`31,321` stars, `1,482` forks, `v1.13.13` / `v1.12.15`), CNCF/Linux Foundation channels, Slack, and native CLI installers. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` open-source CLI (`$0`); no proprietary core binary. Ecosystem vendor revenue and commercial services are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Community-driven drop-in replacement for legacy HCL workflows reinforced by fast security backports (`v1.12.15` and `v1.13.13` on the same day). |
| **Ecosystem, Partnerships & Moats** | Linux Foundation governance (`CHARTER.md`, `GOVERNANCE.md`), HCL provider ecosystem (`plugin6/`), `internal/oci` caching, and `internal/encryption/`. |
| **Retention, Expansion & Risks** | `MPL-2.0` file-level copyleft blocks core library reuse; five security advisories/CVEs in Dec `2026` demand disciplined CLI patching and sandboxed execution. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke operator-installed `tofu` strictly out-of-process as `MPL-2.0` CLI `Interop`, never copying or linking OpenTofu Go source into Sharbh core.
* **Zero-lock-in land-and-expand path:** Default autonomous agent runs to read-only `validate` and `plan` previews inside `srx-sandbox`, gating `apply`/`destroy` behind human approval and `srx-audit.db` receipts.
* **Boundary messaging:** Surface version-floor checks (`v1.13.13+` / `v1.12.15+`) in `srx doctor` and enforce `internal/encryption/` hygiene on state files (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes OpenTofu Effective Today

* Sustains a widely adopted open-source HCL infrastructure engine (`31,321` stars, `v1.13.13`) with native state encryption, OCI modules, strong governance, and same-day security backports (`v1.12.15` / `v1.13.13`).

### How Sharbh Outperforms or Uses It

* **Strict `MPL-2.0` CLI `Interop`:** Never links or copies OpenTofu source; invokes the operator's `tofu` binary out-of-process only.
* **Fail-closed IaC guardrails:** Allows read-only `validate` and `plan` previews by default while gating `apply` and `destroy` behind explicit human approval.
* **Advisory awareness:** Encourages checking `v1.13.13+` / `v1.12.15+` floors inside `srx doctor`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `MPL-2.0` copyleft code into Sharbh's `Apache-2.0` core workspace.
* Allowing autonomous agents to run unapproved `apply` or `destroy` mutations against cloud accounts.
* Storing unencrypted IaC state snapshots inside repository working trees.

---

## Primary Sources

* [opentofu/opentofu Repository (MPL-2.0)](https://github.com/opentofu/opentofu)
* [OpenTofu Official Website](https://opentofu.org)
* [OpenTofu `v1.13.13` Release Notes](https://github.com/opentofu/opentofu/releases/tag/v1.13.13)
* [OpenTofu `v1.13.12` Release Notes](https://github.com/opentofu/opentofu/releases/tag/v1.13.12)

---

## Cross-References

* [Pulumi Dossier](../pulumi/README.md)
* [OPA Dossier](../opa/README.md)
* [SPIFFE / SPIRE Dossier](../spiffe-spire/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
