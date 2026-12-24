# SOPS

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [getsops/sops](https://github.com/getsops/sops) *(`getsops.io`)*
* **Access & License:** Open-source copyleft, **`MPL-2.0`** *(external CLI only; `LICENSE`, zero source or crate linkage in Sharbh core)*
* **Language / Stack:** **Go** (`go 1.26.0`) encrypted YAML/JSON/ENV/INI/binary secret manager (`filippo.io/age v1.4.0`, AWS/GCP/Azure KMS, PGP)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SOPS** (`getsops/sops`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getsops/sops` | SPDX `MPL-2.0` | release `v3.13.3` | stars `24,130` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sops` single Go binary across Linux, macOS, and Windows encrypting/decrypting YAML, JSON, ENV, INI, and binary files. |
| **TUI** | None | Spawns `$EDITOR` for in-place editing of decrypted temp buffers. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Used alongside editor extensions and GitOps pipelines (Flux/Argo). |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `mozilla/sops` redirects cleanly to `getsops/sops` on GitHub.
* **Strict `MPL-2.0` external boundary:** Sharbh never vendors, embeds, or links SOPS source or Go modules; interaction stays strictly out-of-process via the `sops` CLI (same policy as `opentofu` and `openbao`).
* **Post-quantum `age` dependency (`go.mod`):** Pins `filippo.io/age v1.4.0` alongside GCP KMS (`cloud.google.com/go/kms v1.38.0`), Azure Key Vault (`azkeys v1.6.0`), and `ProtonMail/go-crypto v1.5.2`.
* **Declarative repo rules (`.sops.yaml`):** Root repo ships `.sops.yaml` plus `example.{ini,json,txt,yaml}` showing creation rules and MAC-protected file schemas.

---

## Core Concepts and Technical Mechanisms

* **Value-only structural encryption:** Encrypts leaf secret values inside YAML, JSON, ENV, INI, and binary files while keeping keys readable in Git diffs.
* **Integrity MAC verification:** Stores a SHA-512 MAC over plaintext values inside the `sops` metadata block to detect tampering or partial edits.
* **Multi-KMS envelope encryption:** Wraps one data encryption key (DEK) with multiple recipients including `filippo.io/age v1.4.0`, AWS KMS, GCP KMS (`cloud.google.com/go/kms v1.38.0`), Azure Key Vault (`azkeys v1.6.0`), Vault/OpenBao, and PGP (`ProtonMail/go-crypto v1.5.2`).
* **Declarative `.sops.yaml` policy rules:** Matches target files with `creation_rules`, `path_regex`, and `encrypted_regex` keys alongside recipient URIs (`age`, `kms`, `gcp_kms`, `azure_kv`, `hc_vault_transit_uri`, `pgp`).
* **Format examples and regression tests:** Ships `example.{ini,json,txt,yaml}` fixtures and `functional-tests/` inside `github.com/getsops/sops/v3` (`go 1.26.0`).
* **GitOps-native workflow:** Pairs cleanly with Flux and Argo repositories where encrypted secret manifests live beside application configs.
* **Decrypted-temp-file editor flow:** Standard `sops` edit spawns `$EDITOR` on a temporary decrypted file, requiring strict temp-dir permissions and cleanup after crashes.
* **Read-only pipe decryption:** Supports `sops -d` stdout decryption so callers can read secret values into memory without writing plaintext files to disk.
* **Strict `MPL-2.0` external boundary:** Keeps `getsops/sops` (`mozilla/sops` redirect) strictly out-of-process with zero source or Go-module linkage into Sharbh core (`MIT`).
* **Why Sharbh uses it as Interop:** Sharbh keeps core licensing strictly `MIT` and pure Rust, invoking external `sops` (`MPL-2.0`) out-of-process inside `srx-sandbox` when repositories commit `.sops.yaml` secrets.

```mermaid
flowchart LR
    File["Repo Secret (.sops.yaml)"] --> Gate["srx-sandbox KMS Policy Gate"]
    Gate -.->|"Out-of-Process MPL-2.0 Interop"| Sops["sops v3.13.3 CLI"]
    Sops --> Age["age v1.4.0 / Cloud KMS"]
    Age --> Mem["Redacted In-Memory Only (Zero Disk)"]
```

---

## Release Notes and Feature Evolution

* **`v3.13.3` (`2026-07-23`, pushed `2026-12-22`, `24,128` stars, `MPL-2.0`):** Latest patch release in `v3.13.x`; main branch updated through `2026-12-22` with `filippo.io/age v1.4.0`, GCP KMS `v1.38.0`, and Azure Key Vault `v1.6.0`.
* **`v3.13.2` (`2026-06-30`):** Preceding patch release in the `v3.13.x` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/getsops/sops/v3`, `go 1.26.0`, `LICENSE` (`MPL-2.0`).
* **Repo config (`.sops.yaml`):** Defines `creation_rules` matching `path_regex`, `encrypted_regex`, and recipient keys (`age`, `kms`, `gcp_kms`, `azure_kv`, `hc_vault_transit_uri`, `pgp`).
* **Companion docs:** Ships `CHANGELOG.md`, `DCO`, `CONTRIBUTING.md`, and `functional-tests/`.

---

## Developer Workflow Analysis

1. **Out-of-process `Interop` only:** Invoke external `sops -d` strictly with scoped credentials and pipe directly into memory rather than writing decrypted temp files to disk.
2. **Block ambient KMS creds:** Deny untrusted coding agents ambient cloud IAM tokens or `~/.config/sops/age/keys.txt` access.
3. **Validate `.sops.yaml` rules:** Check that `encrypted_regex` does not accidentally leave sensitive fields unencrypted before commit.
4. **Never copy `MPL-2.0` code:** Keep Sharbh's `Apache-2.0` core completely decoupled from SOPS source code.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `24,128` stars and `1,149` forks on `getsops/sops` (`MPL-2.0`), release `v3.13.3`.
* **Decrypt latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Decrypted temp-file exposure:** Interactive `sops edit` writes plaintext to temporary files before re-encrypting; abnormal termination can leave plaintext on disk.
* **`MPL-2.0` license boundary:** File-level copyleft prevents embedding SOPS Go source inside Sharbh's `Apache-2.0` core.
* **Heavy cloud SDK graph:** Pulls AWS, GCP, Azure, and PGP libraries into one binary, requiring frequent dependency hygiene updates.
* **User pain points:** Unclear GitHub release notes (install boilerplate only on `v3.13.3` release page); `.sops.yaml` regex misconfigurations can commit plaintext values silently.

---

## SWOT Analysis

* **Strengths:** Industry-standard GitOps secret tool (`24,128` stars, `MPL-2.0`), readable key-level Git diffs, SHA-512 MAC integrity, multi-KMS + `age v1.4.0` support.
* **Weaknesses:** `MPL-2.0` excludes direct source linkage in `MIT` core; temp-file editor flow risks leftover plaintext; heavy multi-cloud SDK footprint; sparse release-note summaries.
* **Opportunities:** Seamless out-of-process `Interop` for GitOps repos paired with Sharbh's secret scanner and sandboxed credential injection.
* **Threats:** Competes with External Secrets Operator and Vault/OpenBao dynamic secrets for runtime clusters.

---

## Competitive Positioning and TCO

| Dimension | SOPS (`v3.13.3`) | Sharbh Secret Guard (`MIT` Core) |
| --- | --- | --- |
| Primary license | `MPL-2.0` (external CLI only) | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.0`) + Cloud SDKs | Pure Rust (`Edition 2024`) |
| Diff format | Value-encrypted YAML/JSON/ENV | Local OS keychain / redacted env |
| Key backends | `age v1.4.0`, KMS, Vault, PGP | Scoped per-task capabilities |
| Code linkage | Strictly zero linkage | First-party Sharbh code |
| Role in Sharbh | Optional GitOps `Interop` CLI | Default secret hygiene gate |

* **Operational TCO:** Lets GitOps teams keep `.sops.yaml` workflows cleanly without adding `MPL-2.0` code or heavy cloud SDKs into Sharbh core.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **DevOps engineer:** Wants encrypted secrets stored right beside Kubernetes/Terraform manifests in Git with clean key-level diffs.
* **Security team:** Wants MAC-verified integrity, `age v1.4.0` PQ keys, zero plaintext temp files left on disk, and strict agent access gates.
* **Platform operator:** Wants one consistent `.sops.yaml` workflow across AWS, GCP, Azure, and local `age` keys.
* **Switching costs:** Medium for GitOps repos with many encrypted manifests; zero for Sharbh core because SOPS stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in SOPS (`v3.13.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stale/compromised KMS identity | Scoped short-TTL auth per invocation |
| **Tampering** | Partial edit alters secret payload | Rely on SOPS SHA-512 MAC verification |
| **Repudiation** | Silent decryption inside agent shell | Log decrypt invocation (never value) |
| **Information Disclosure** | Plaintext temp file or regex miss | Memory-only pipe + pre-commit secret scan |
| **Denial of Service** | Cloud KMS outage blocks decrypt | Cache scoped session refs + offline `age` |
| **Elevation of Privilege** | Agent abuses ambient KMS/IAM creds | Deny ambient cloud creds in untrusted runs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `.sops.yaml` `encrypted_regex` misses key | Plaintext secret in Git | Critical | Pre-commit scan | Secret-lint every staged file |
| Killed `sops` editor leaves temp file | Disk secret leak | High | Flow policy | Pipe `sops -d` to memory only |
| Direct `MPL-2.0` source copied into core | License violation | High | CI license audit | Keep strictly out-of-process `Interop` |
| Agent invokes `sops -d` with ambient IAM | Unauthorized decrypt | Critical | Sandbox policy | Gate decrypt behind explicit approval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitOps engineers, Kubernetes operators, and DevOps teams storing encrypted configuration files in Git repositories. |
| **Positioning & Messaging** | Markets a "simple and flexible tool for managing secrets" (`getsops.io`, `v3.13.3`) uniting readable Git diffs with multi-KMS envelope encryption under `MPL-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `getsops/sops` (`24,128` stars), GitHub releases, Homebrew, OS packages, Nix, and Flux/Argo docs. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` open-source CLI (`$0`); no commercial SaaS tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Dominant CNCF/GitOps bottom-up adoption paired tightly with `age`, Flux, and Terraform/OpenTofu repos. |
| **Ecosystem, Partnerships & Moats** | De facto encrypted-Git-file format, broad KMS support (AWS/GCP/Azure/OpenBao), and community transition from Mozilla to `getsops`. |
| **Retention, Expansion & Risks** | High stickiness once `.sops.yaml` rules span monorepos; dynamic cluster secret operators compete at runtime. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke external `sops` (`MPL-2.0`) strictly out-of-process for `.sops.yaml` repos while maintaining zero `MPL-2.0` linkage inside Sharbh's `Apache-2.0` core.
* **Zero-lock-in land-and-expand path:** Let GitOps teams keep encrypted manifests untouched while Sharbh adds pre-commit secret scans and memory-only decryption piping.
* **Boundary messaging:** Block ambient cloud IAM and `age` private keys from untrusted agents and log every decrypt event without printing secret values (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes SOPS Effective Today

* Combines `MPL-2.0` community stewardship (`24,128` stars, `v3.13.3`), key-level Git diffs, SHA-512 MAC integrity, multi-KMS envelopes, and `filippo.io/age v1.4.0`.

### How Sharbh Outperforms or Uses It

* **Strict out-of-process `Interop`:** Calls external `sops` CLI cleanly with zero `MPL-2.0` source linkage or cloud-SDK bloat in Sharbh core.
* **Memory-only hygiene:** Pipes decrypted values directly into sandboxed env memory instead of leaving plaintext temp files.
* **Leak prevention:** Scans staged diffs for missed `encrypted_regex` plaintext keys automatically.

### Structural Weaknesses Sharbh Refuses to Inherit

* Writing decrypted secret payloads to temporary disk files during editing.
* Embedding `MPL-2.0` code or giant cloud SDK trees inside `MIT` core crates.
* Letting agents consume ambient KMS or `age` credentials silently.

---

## Primary Sources

* [getsops/sops Repository (MPL-2.0)](https://github.com/getsops/sops)
* [SOPS Official Website](https://getsops.io)
* [SOPS `go.mod`](https://github.com/getsops/sops/blob/main/go.mod)
* [SOPS `v3.13.3` Release](https://github.com/getsops/sops/releases/tag/v3.13.3)

---

## Cross-References

* [age Dossier](../age/README.md)
* [OpenBao Dossier](../openbao/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
