# Ansible

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ansible/ansible](https://github.com/ansible/ansible) *(`ansible.com`)*
* **Access & License:** Strong copyleft, **`GPL-3.0-or-later`** *(excluded from source, template, schema, and runtime linkage; `COPYING`, `pyproject.toml`)*
* **Language / Stack:** **Python** (`>=3.13`, `9.8 MB`) + **PowerShell** (`850 KB`) + **Jinja2** agentless configuration management and IT automation engine (`lib/`, `bin/`, `changelogs/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Ansible** (`ansible/ansible`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ansible/ansible` | SPDX `GPL-3.0` | release `v2.22.1` | stars `71,966` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ansible`, `ansible-playbook`, `ansible-galaxy`, `ansible-vault`, and `ansible-lint` Python CLIs. |
| **TUI** | None | Streaming stdout task logs only. |
| **Desktop GUI** | None | Commercial/upstream AWX/AAP provides separate web console. |
| **IDE** | Partial | Root repo ships `.claude/`, `AGENTS.md`, and `CLAUDE.md`; separate VS Code extension exists. |
| **Web** | None | Not included in `ansible-core` (separate AWX/AAP server). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `GPL-3.0-or-later` exclusion (`pyproject.toml`):** Core package `ansible-core` declares `license = "GPL-3.0-or-later"`, prohibiting source, module, playbook-template, or runtime linkage inside Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Python `3.13+` baseline (`v2.22.1`):** `pyproject.toml` sets `requires-python = ">=3.13"` with `setuptools` (`>=77.0.3,<=80.3.1`) PEP 639 license metadata.
* **Signed wheel/sdist provenance (`v2.22.1`):** Publishes `SHA256` digests for `ansible_core-2.22.1-py3-none-any.whl` and tarball artifacts.
* **Multi-OS automation surface:** Repo includes `9.8 MB` Python, `850 KB` PowerShell, `360 KB` Shell, `298 KB` C#, and `46 KB` Jinja.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Ansible:** Strong copyleft **`GPL-3.0-or-later`** forbids copying source, module code, templates, or runtime linkage inside Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Agentless `SSH`/`WinRM` push model:** Executes remote configuration changes by shipping temporary `Python` or `PowerShell` module payloads over `SSH` or `WinRM` without installing persistent host daemons.
* **Declarative `YAML` playbooks & `Jinja2`:** Combines task lists, `inventory`, `roles`, `handlers`, and `Jinja2` expressions with `--check` / `--diff` dry-run modes.
* **Encrypted secrets (`ansible-vault`):** Encrypts variable files inside `Git` repositories using symmetric vault passwords.
* **Remote execution & template risk:** Untrusted `Jinja2` filters, `lookup()` plugins, and `ansible-galaxy` roles execute arbitrary host code directly on the controller node.
* **Clean-room `Apache-2.0` alternative in Sharbh:** Execute reproducible remote/local automation through pure-Rust `srxd`, `srx-sandbox`, and `srx-policy` (`Cedar`) — zero `GPL-3.0` Python runtime inside Sharbh core.

```mermaid
flowchart LR
    Core["Sharbh Pure-Rust Core (Apache-2.0)"] --> Deny["GPL-3.0 Ansible Source / Runtime Excluded"]
    Core --> Native["srxd / srx-sandbox / srx-policy (Clean-Room)"]
    Core -.->|"Immutable Infra Alternative"| Alt["OpenTofu / Crossplane / K8s"]
```

---

## Release Notes and Feature Evolution

* **`v2.22.1` (`2026-11-30`, pushed `2026-12-23`, `71,966` stars, `GPL-3.0`):** `ansible-core` `2.22.1` maintenance release requiring Python `>=3.13` with `SHA256`-verified wheel and sdist artifacts.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`pyproject.toml`):** `name = "ansible-core"`, `requires-python = ">=3.13"`, `license = "GPL-3.0-or-later"`, `COPYING`.
* **Repo layout:** `lib/`, `bin/`, `changelogs/`, `licenses/`, `packaging/`, `test/`.
* **Agent governance docs:** `.claude/`, `AGENTS.md`, `CLAUDE.md`.

---

## Developer Workflow Analysis

1. **Enforce `GPL-3.0` exclusion:** Block all Ansible source, Python modules, Jinja templates, and runtime bundling from entering Sharbh core repositories.
2. **Adopt immutable infra where possible:** Prefer declarative `OCI` images, `Kubernetes` (`Crossplane`/`Helm`), and `OpenTofu` over mutable SSH fleet mutation.
3. **Warn on controller-side `lookup()` exec:** Note that Ansible `lookup()` plugins execute locally on the controller even during `--check` mode.
4. **Never pass raw SSH keys to agents:** Keep production SSH keys and vault passwords out of coding-agent context.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `71,966` stars and `24,352` forks on `ansible/ansible` (`GPL-3.0`), release `v2.22.1`.
* **Playbook execution latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GPL-3.0-or-later` copyleft:** Linking, bundling, or adapting Ansible modules inside an `Apache-2.0` codebase violates Sharbh's license policy.
* **Controller-side arbitrary code execution:** `Jinja2` SSTI, `local_action`, and `lookup()` plugins execute code directly on the operator's machine — even inside `--check` dry runs.
* **Mutable fleet drift & SSH key blast radius:** Agentless push requires broad SSH/WinRM root credentials on the controller host.
* **User pain points:** Slow Python SSH execution on large fleets; cryptic `Jinja2` YAML escaping; breaking `ansible-core` / collection splits; Python `>=3.13` upgrade churn.

---

## SWOT Analysis

* **Strengths:** Massive IT automation footprint (`71,966` stars, `24,352` forks), agentless SSH/WinRM reach, `ansible-vault`, and broad ecosystem collections.
* **Weaknesses:** **`GPL-3.0-or-later` copyleft** disqualifies reuse in `Apache-2.0` core; controller-side `lookup()`/`Jinja2` exec risks; slow mutable Python execution.
* **Opportunities:** Sharbh promotes fast, pure-Rust, immutable-infrastructure workflows with zero `GPL-3.0` or broad SSH-key controller exposure.
* **Threats:** Immutable containers, Kubernetes (`Crossplane`/`Flux`), and `OpenTofu` continue eroding mutable SSH configuration-management share.

---

## Competitive Positioning and TCO

| Dimension | Ansible (`v2.22.1`) | Sharbh Automation (`srxd` / `Apache-2.0`) |
| --- | --- | --- |
| Primary license | **`GPL-3.0-or-later` (Disqualified)** | Clean-room `Apache-2.0` core |
| Runtime | Python (`>=3.13`) + `Jinja2` | Pure Rust (`Edition 2024`) |
| Code reuse in Sharbh | Zero (excluded) | First-party `Apache-2.0` code |
| Execution model | Agentless SSH push (mutable) | Sandboxed local / immutable K8s |
| Secret handling | `ansible-vault` files | OS keyring / masked diffs |
| Controller risk | `lookup()` runs locally | `srx-policy` (`Cedar`) gates |

* **Operational TCO:** Avoids `GPL-3.0` legal exposure, Python `3.13+` runtime sprawl, and mutable SSH fleet drift inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Sysadmin / infrastructure operator:** Wants agentless SSH/WinRM configuration across legacy VMs and bare-metal servers.
* **Legal / compliance team:** Wants strict zero-linkage exclusion of `GPL-3.0` Python code, modules, and templates from Sharbh's `Apache-2.0` repo.
* **Security engineer:** Wants broad SSH/WinRM keys and `ansible-vault` passwords kept strictly out of autonomous agent sessions.
* **Switching costs:** High for large legacy bare-metal `role` estates; zero for Sharbh core (disqualified).

---

## STRIDE Threat Model

| Category | Risk in Ansible (`v2.22.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised `ansible-galaxy` role | Zero Ansible runtime in Sharbh core |
| **Tampering** | `GPL-3.0` code enters `Apache-2.0` repo | Enforce CI license allowlist gate |
| **Repudiation** | Ad-hoc SSH playbook unlogged | Keep signed receipts in `srx-audit.db` |
| **Information Disclosure** | Vault password or SSH key exposed | Block raw keys/vaults from AI context |
| **Denial of Service** | Slow fleet-wide Python fan-out | Prefer immutable container deploys |
| **Elevation of Privilege** | `lookup()` runs on controller host | Exclude untrusted `Jinja2` execution |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `GPL-3.0` module copied into Sharbh | License breach | Critical | CI license scan | Hard-block Ansible source and code |
| Agent runs `--check` on untrusted playbook | `lookup()` RCE on host | Critical | Policy ban | Never execute untrusted playbooks |
| SSH key / vault secret leaked | Fleet takeover | Critical | Secret redactor | Keep keys outside agent workspace |
| Python `<3.13` breaks `v2.22.1` | Broken CI automation | Low | Version note | Prefer zero-Python pure-Rust tooling |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise IT ops, sysadmins, network engineers, and Red Hat accounts automating mixed bare-metal, VM, and network gear. |
| **Positioning & Messaging** | Markets radically simple agentless IT automation (`ansible.com`, `v2.22.1`) backed by Red Hat/IBM. |
| **Distribution & Acquisition Channels** | Distributed via `ansible/ansible` (`71,966` stars), PyPI (`ansible-core`), OS packages, and Red Hat Ansible Automation Platform. |
| **Pricing, Packaging & Monetization** | `GPL-3.0` OSS CLI (`$0`) paired with commercial Red Hat Ansible Automation Platform subscriptions. Standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Classic Red Hat enterprise expansion: ubiquitous free CLI drives grassroots scripts that upgrade into paid AAP governance/UI. |
| **Ecosystem, Partnerships & Moats** | Massive `71,966`-star brand, `24,352` forks, vast Galaxy collection catalog, and unmatched legacy network-device coverage. |
| **Retention, Expansion & Risks** | Deep legacy ops inertia; `GPL-3.0` blocks permissive embedding while immutable cloud-native stacks shrink greenfield demand. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship fast zero-Python pure-Rust `Apache-2.0` automation inside `srxd`/`srx-sandbox` with zero `GPL-3.0` code or mutable SSH push fragility.
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Guide greenfield teams toward immutable `OCI` builds, `OpenTofu` (`MPL-2.0` external CLI), and `Crossplane` (`Apache-2.0`).
* **Auditability & governance counter-messaging:** Guarantee zero `GPL-3.0` linkage, warn against `lookup()` controller execution, and keep SSH/vault secrets off agent loops (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Ansible Effective Today

* Remains the dominant agentless SSH/WinRM IT automation tool (`71,966` stars, `24,352` forks, `v2.22.1`) for heterogeneous legacy servers and network appliances.

### How Sharbh Outperforms or Uses It

* **Zero `GPL-3.0` linkage:** Excludes Ansible code, modules, and runtime completely from Sharbh's `Apache-2.0` core.
* **Zero-Python pure-Rust engine:** Avoids `Python >=3.13` runtime dependencies and `Jinja2` SSTI hazards inside local automation.
* **Immutable-first direction:** Pairs naturally with `OCI`, `Crossplane`, `Flux`, and `OpenTofu` workflows inside `srx-sandbox`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0-or-later` copyleft licensing inside a permissive `Apache-2.0` ADE core.
* Controller-side arbitrary code execution via `Jinja2` `lookup()` plugins during dry runs.
* Storing broad SSH/WinRM root keys directly inside coding-agent environments.

---

## Primary Sources

* [ansible/ansible Repository (GPL-3.0)](https://github.com/ansible/ansible)
* [Ansible Official Website](https://www.ansible.com/)
* [Ansible `v2.22.1` Release Notes](https://github.com/ansible/ansible/releases/tag/v2.22.1)
* [Ansible `pyproject.toml`](https://github.com/ansible/ansible/blob/devel/pyproject.toml)

---

## Cross-References

* [Terraform Dossier](../terraform/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [Crossplane Dossier](../crossplane/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
