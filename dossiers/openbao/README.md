# OpenBao

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [openbao/openbao](https://github.com/openbao/openbao) *(`openbao.org`)*
* **Access & License:** Open-source copyleft, **`MPL-2.0`** *(external CLI/server only; `LICENSE`, zero source or crate linkage in Sharbh core)*
* **Language / Stack:** **Go** (`go 1.27.0`) secrets management, dynamic credentials, and PKI/encryption server (Linux Foundation fork of HashiCorp Vault; `api/`, `sdk/`, `ui/`, `internal/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenBao** (`openbao/openbao`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openbao/openbao` | SPDX `MPL-2.0` | release `v2.7.4` | stars `9,791` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bao` single Go binary (`main.go`) compatible with Vault CLI workflows (`kv`, `pki`, `auth`, `policy`, `audit`). |
| **TUI** | None | CLI output and HTTP JSON API only. |
| **Desktop GUI** | None | Headless server daemon. |
| **IDE** | Partial | Root repo ships `AGENTS.md` and `CODEOWNERS` for AI-assisted development. |
| **Web** | Full | Built-in web UI (`ui/`) for secrets engines, policies, and auth mounts. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | Browser web UI only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `MPL-2.0` external boundary:** Sharbh never vendors, embeds, or links OpenBao source or modules; it interacts strictly out-of-process over `bao` CLI or HTTPS API (same precedent as `opentofu`).
* **Parameter & cache security fixes (`v2.7.4`):** Introduces parameter canonicalization fixing `allowed_parameters`/`denied_parameters` (`GHSA-6746-jjxj-w8mv`) and caps cached authorization request sizes (`GHSA-vpjc-grhc-rqh6`).
* **Auth alias case-sensitivity (`v2.7.3`):** New auth mounts make entity/group aliases case-sensitive by default (`GHSA-fgmw-h9wp-wc7g`), configurable via `case_sensitive_alias`.
* **Governance & module layout:** Ships `CHARTER.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `publiccode.yml`, `api/auth/{approle,kubernetes,userpass}`, and `sdk/`.

---

## Core Concepts and Technical Mechanisms

* **Community `MPL-2.0` Vault fork:** Stewarded under the Linux Foundation to preserve open-source secrets management after upstream Vault shifted to `BSL-1.1`.
* **Secrets engines & dynamic leases:** Issues short-lived database, PKI, SSH, and KV secrets with automatic TTL revocation and audit logging.
* **Pluggable auth mounts:** Separates `approle`, `kubernetes`, and `userpass` API modules (`go.mod` `replace` directives) with ACL policies enforcing path-level capabilities.
* **Parameter canonicalization (`v2.7.4`):** Hardens policy parameter validation against bypass vectors (`GHSA-6746-jjxj-w8mv`) and bounds cached auth entries (`GHSA-vpjc-grhc-rqh6`).
* **Seal / unseal & HA core:** Protects root encryption keys behind Shamir unseal shares or KMS auto-unseal with Raft integrated storage.
* **Why Sharbh uses it as Interop:** Sharbh stores local workstation secrets via OS keychains and encrypted pure-Rust vaults while invoking external OpenBao servers strictly as optional out-of-process `MPL-2.0` `Interop` for enterprise dynamic-secret workflows.

```mermaid
flowchart LR
    Task["Agent Task Needs Short-Lived Secret"] --> Gate["srx-sandbox Policy Gate"]
    Gate -.->|"Out-of-Process MPL-2.0 Interop"| Bao["OpenBao v2.7.4 (bao CLI / HTTPS)"]
    Bao --> Lease["Scoped TTL Lease + Audit Log"]
    Lease --> Redact["Redacted In-Memory Env Only"]
```

---

## Release Notes and Feature Evolution

* **`v2.7.4` (`2026-12-17`, pushed `2026-12-22`, `9,791` stars, `MPL-2.0`):** Security release adopting parameter canonicalization (`GHSA-6746-jjxj-w8mv`) and bounding cached authorization requests (`GHSA-vpjc-grhc-rqh6`).
* **`v2.7.3` (`2026-11-19`):** Security release making entity/group aliases case-sensitive by default on new auth mounts (`GHSA-fgmw-h9wp-wc7g`) and adding `case_sensitive_alias`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/openbao/openbao/v2`, `go 1.27.0`, `LICENSE` (`MPL-2.0`).
* **Sub-modules:** `./api`, `./api/auth/approle`, `./api/auth/kubernetes`, `./api/auth/userpass`, `./sdk`.
* **Runtime CLI:** `bao` binary plus HTTP JSON API, web `ui/`, and standard HCL/JSON policy files.

---

## Developer Workflow Analysis

1. **Out-of-process `Interop` only:** Call external `bao` CLI or HTTPS API with scoped short-TTL tokens; zero `MPL-2.0` source or crate linkage.
2. **Require `v2.7.4+` patch floor:** Warn operators connecting to `< v2.7.4` servers exposed to `GHSA-6746-jjxj-w8mv` and `GHSA-vpjc-grhc-rqh6`.
3. **Verify alias case-sensitivity:** Audit legacy auth mounts for `case_sensitive_alias` (`v2.7.3+`).
4. **Never log leased secrets:** Inject short-lived values strictly into sandboxed process memory and redact stdout/stderr logs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,791` stars on `openbao/openbao` (`MPL-2.0`), release `v2.7.4`.
* **API latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Recent GHSA wave (`v2.7.3`–`v2.7.4`):** Fixed policy parameter bypass (`GHSA-6746-jjxj-w8mv`), unbounded auth-request cache growth (`GHSA-vpjc-grhc-rqh6`), and case-insensitive alias collision (`GHSA-fgmw-h9wp-wc7g`).
* **`MPL-2.0` license boundary:** Copyleft file-level license prevents embedding OpenBao code directly inside Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Root token misuse risk:** Passing over-privileged root tokens into coding-agent environments exposes every mounted secrets engine.
* **User pain points:** Operational complexity of seal/unseal, Raft quorum management, and HCL policy debugging; migrating legacy Vault plugins/UI assets.

---

## SWOT Analysis

* **Strengths:** Open-source Linux Foundation governance (`CHARTER.md`, `GOVERNANCE.md`), Vault API/CLI parity, `9,791` stars, rapid GHSA security patching (`v2.7.3`–`v2.7.4`), and `AGENTS.md`.
* **Weaknesses:** `MPL-2.0` excludes direct source linkage in `MIT` core; Go + web UI operational footprint; unseal/HA maintenance burden.
* **Opportunities:** Gives enterprises a license-clean secrets-engine `Interop` target free of HashiCorp `BSL-1.1` restrictions.
* **Threats:** Competes with HashiCorp Vault (`BSL-1.1`), cloud KMS/Secrets Manager services, and simpler local dotenv tools.

---

## Competitive Positioning and TCO

| Dimension | OpenBao (`v2.7.4`) | Sharbh Local Secret Store (`MIT` Core) |
| --- | --- | --- |
| Primary license | `MPL-2.0` (external CLI/API only) | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.0`) + Web UI | OS keychain / pure-Rust local store |
| Secret lifecycle | Dynamic leases, PKI, Raft HA | Local encrypted creds + TTL guards |
| Auth isolation | `approle` / `kubernetes` / `userpass` | Scoped per-task sandbox capabilities |
| Code linkage | Strictly zero linkage | First-party Sharbh code |
| Role in Sharbh | Optional enterprise `Interop` | Zero-config workstation default |

* **Operational TCO:** Lets enterprises use OpenBao's dynamic secrets without forcing solo Sharbh developers to run a Vault-class server or violate `MIT` license purity.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an open-source drop-in replacement for Vault delivering dynamic credentials, PKI, and audit logging.
* **Security team:** Wants short-TTL scoped leases, patched `v2.7.4+` parameter canonicalization, and zero root tokens inside agent shells.
* **DevOps operator:** Wants zero-downtime upgrades across `v2.7.x` with clear `MPL-2.0` governance under the Linux Foundation.
* **Switching costs:** Low from Vault OSS; zero for Sharbh core because OpenBao remains optional out-of-process `Interop`.

---

## STRIDE Threat Model

| Category | Risk in OpenBao (`v2.7.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Case-insensitive alias collision (`v2.7.3`) | Enforce `case_sensitive_alias` + `v2.7.4+` |
| **Tampering** | Bypassed `allowed_parameters` (`v2.7.4`) | Require `v2.7.4+` canonicalization fix |
| **Repudiation** | Missing secret-access provenance | Correlate lease IDs inside `srx-audit.db` |
| **Information Disclosure** | Agent dumps leased token to stdout | Unconditional secret scrubbing + mem-only env |
| **Denial of Service** | Unbounded auth cache (`GHSA-vpjc-grhc-rqh6`) | Upgrade to `v2.7.4+` cache bounds |
| **Elevation of Privilege** | Root token passed into agent shell | Reject root tokens; enforce scoped TTL |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Server runs `< v2.7.4` | Policy/cache GHSAs | High | Version probe | Warn and block unsafe prod binds |
| Root token leaked into agent env | Full secret compromise | Critical | Token scope check | Require short-TTL scoped child tokens |
| Leased secret printed to terminal log | Credential exposure | Critical | Log scrubber | Redact secret values unconditionally |
| Direct `MPL-2.0` code copied into core | License violation | High | CI license audit | Keep strictly out-of-process `Interop` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DevOps operators, and regulated enterprises migrating off `BSL-1.1` HashiCorp Vault to open-source secrets management. |
| **Positioning & Messaging** | Markets community-governed, `MPL-2.0` open-source secrets management (`openbao.org`, `v2.7.4`) under the Linux Foundation. |
| **Distribution & Acquisition Channels** | Distributed via `openbao/openbao` (`9,791` stars), Docker/OCI images, Helm charts, Linux distros, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` server and CLI (`$0`); third-party vendors sell managed hosting and enterprise support. Vendor ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ecosystem fork adoption driven by `BSL-1.1` license avoidance, drop-in Vault API/CLI parity, and Linux Foundation stewardship. |
| **Ecosystem, Partnerships & Moats** | Drop-in Vault compatibility, multi-company governance (`CHARTER.md`), and fast security patch cadence (`v2.7.3`–`v2.7.4`). |
| **Retention, Expansion & Risks** | Deep infrastructure stickiness once PKI/auth mounts deploy; `MPL-2.0` still limits direct embedding in `MIT` apps. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external OpenBao (`MPL-2.0`) strictly out-of-process via `bao` CLI / HTTPS API so enterprise teams keep dynamic secrets with zero `MIT` contamination.
* **Zero-lock-in land-and-expand path:** Keep zero-config OS keychain defaults for solo developers while letting enterprise agents consume scoped short-TTL OpenBao leases.
* **Boundary messaging:** Enforce `v2.7.4+` patch floors, reject root tokens, scrub leased values from logs, and maintain zero `MPL-2.0` source linkage (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes OpenBao Effective Today

* Offers Linux Foundation-governed `MPL-2.0` Vault compatibility (`9,791` stars, `v2.7.4`), dynamic short-TTL secrets, PKI/auth mounts, and prompt GHSA security fixes (`v2.7.3`–`v2.7.4`).

### How Sharbh Outperforms or Uses It

* **Strict out-of-process `Interop`:** Calls external OpenBao instances over `bao` CLI or HTTPS API with zero `MPL-2.0` source or crate linkage.
* **Zero-config local default:** Keeps solo workstations simple using OS keychains instead of requiring a Vault-class daemon.
* **Agent-safe lease hygiene:** Rejects root tokens, enforces `v2.7.4+` patch floors, and scrubs leased values from all logs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `MPL-2.0` server source code into Sharbh's `Apache-2.0` core workspace.
* Passing long-lived root tokens into coding-agent subprocess environments.
* Running unpatched `< v2.7.4` auth mounts with policy/cache bypass exposures.

---

## Primary Sources

* [openbao/openbao Repository (MPL-2.0)](https://github.com/openbao/openbao)
* [OpenBao Official Website](https://openbao.org)
* [OpenBao `go.mod`](https://github.com/openbao/openbao/blob/main/go.mod)
* [OpenBao `v2.7.4` Release Notes](https://github.com/openbao/openbao/releases/tag/v2.7.4)

---

## Cross-References

* [OpenTofu Dossier](../opentofu/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
