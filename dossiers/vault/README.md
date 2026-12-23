# Vault

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [hashicorp/vault](https://github.com/hashicorp/vault) *(`developer.hashicorp.com/vault`)*
* **Access & License:** Source-available, **`BSL-1.1`** *(IBM Corp. Business Source License with competitive-offering restriction; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Go** (`go 1.27.4`) secrets management, encryption-as-a-service, and privileged access engine (`api/`, `audit/`, `builtin/`, `command/`, `http/`, `physical/`, `plugins/`, `sdk/`, `shamir/`, `ui/`, `vault/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Vault** (`hashicorp/vault`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/vault` | SPDX `NOASSERTION` | release `v2.2.3` | stars `36,705` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vault` Go CLI (`command/`) for secrets, leases, auth methods, PKI, transit, and operator unseal. |
| **TUI** | None | Streaming text and JSON CLI output only. |
| **Desktop GUI** | None | Headless server/CLI paired with browser UI or HCP Vault Dedicated. |
| **IDE** | None | No bundled IDE; community HCL/policy plugins exist externally. |
| **Web** | Full | Built-in web management interface under `ui/` served by the Vault HTTP listener (`http/`). |
| **Mobile** | None | No official mobile client. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `BSL-1.1` disqualification (`LICENSE`):** Licensor is **International Business Machines Corporation (IBM)**; `Vault 1.15.0+` prohibits offering hosted or embedded products that compete with IBM paid Vault versions (`AGENTS.md` Section 1).
* **Open alternatives recommended:** Use [OpenBao](../openbao/README.md) (`MPL-2.0` external CLI/API `Interop`) or [SOPS](../sops/README.md) (`MPL-2.0` external CLI `Interop`).
* **Go toolchain alignment (`go.mod`):** Targets `go 1.27.4` with an inline directive noting `sdk/go.mod` must track the same Go major version.
* **No source, schema, or runtime linkage:** Sharbh excludes Vault source code, plugin RPC libraries, UI assets, and binary bundling from its `Apache-2.0` core.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Vault:** Source-available **`BSL-1.1`** (IBM Corp.) violates the Sharbh `Apache-2.0` clean-room allowlist (`AGENTS.md` Section 1).
* **Shamir seal and unseal barrier:** Splits the root encryption key via `shamir/` shares so storage backends (`physical/`) keep ciphertext only while sealed.
* **Secret engines architecture (`builtin/`):** Modular backends serve KV versions, dynamic database credentials (`database/redis`, `database/snowflake`, `database/couchbase`), PKI, and Transit encryption.
* **Auth and plugin isolation (`plugins/`, `sdk/`):** External authentication plugins (`auth/jwt`, `auth/kerberos`, `auth/oci`, `auth/alicloud`, `auth/cf`) and secret plugins run across versioned plugin boundaries.
* **Namespace ACL policy engine (`vault/`):** Evaluates path-based capabilities (`create`, `read`, `update`, `delete`, `list`, `deny`) with explicit deny precedence.
* **Case-insensitive deny hardening (`v2.2.2`):** Matches explicit `deny` rules case-insensitively on requested paths, blocking variants such as `secret/data/EXAMPLE` against a deny on `secret/data/example`.
* **Agent and proxy browser hardening (`v2.2.2`):** Stops custom plugins or integrations returning interactive HTML through Agent or Proxy from rendering interactively in a browser.
* **Audit sink chunking (`audit/`):** Splits oversized audit payloads for Unix datagram syslog sockets (`EMSGSIZE` / `ENOBUFS`) and retries transiently full socket buffers instead of returning HTTP `500`.
* **Cryptographic dependency hygiene (`v2.2.2`):** Upgraded `github.com/go-jose/go-jose/v4` to `v4.1.6` and `golang.org/x/net` to `v0.62.0`.
* **Clean-room `Apache-2.0` pattern in Sharbh:** Keep credentials out of agent context via `srx-policy`, `srx-sandbox`, and `srxd` (`ADR-0008`), delegating enterprise secret stores to external `OpenBao` or `SOPS`.

```mermaid
flowchart LR
    Agent["Agent or Developer Session"] --> Block["Sharbh Policy: Vault BSL-1.1 Disqualified"]
    Block -.->|"Recommended External Interop"| Alt["OpenBao (MPL-2.0 CLI/API) / SOPS (MPL-2.0 CLI)"]
    Alt --> Sbx["srx-sandbox (Scoped Lease + Zero Root Token)"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.3` (`2026-12-21`, pushed `2026-12-21`, `36,705` stars, `4,863` forks, `NOASSERTION` / `BSL-1.1`):** Latest release tag published on GitHub (empty GitHub release body).
* **`v2.2.2` (`2026-11-12`, `CHANGELOG.md`):** Bumped core Go to `1.27.4`; enforced case-insensitive matching on explicit ACL `deny` rules; disabled interactive HTML rendering through Agent/Proxy; added syslog audit chunk splitting for `EMSGSIZE`/`ENOBUFS`; fixed an audit broker teardown panic; bumped `go-jose/v4` to `v4.1.6` and `golang.org/x/net` to `v0.62.0`; updated auth/database/secrets plugins (`auth/jwt v0.27.2`, `secrets/terraform v0.15.1`, plus Enterprise Transit and PKI fixes).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/hashicorp/vault`, `go 1.27.4`, `replace github.com/hashicorp/vault/api => ./api`, `LICENSE` (`BSL-1.1`, IBM Corp.).
* **Repository layout:** `api/`, `audit/`, `builtin/`, `command/`, `http/`, `internal/`, `internalshared/`, `limits/`, `physical/`, `plugins/`, `sdk/`, `serviceregistration/`, `shamir/`, `terraform/`, `tools/`, `ui/`, `vault/`.
* **Server configuration patterns:** HCL/JSON listener, storage backend (`physical/`), seal stanza, audit device, and namespace settings (excluded from Sharbh core).
* **Keybindings:** No terminal TUI keybindings; web UI under `ui/` uses standard browser input.

---

## Developer Workflow Analysis

1. **Block `BSL-1.1` artifacts:** Exclude Vault source code, SDKs, plugin schemas, and binaries from the Sharbh `Apache-2.0` repository.
2. **Route secret-store users to OpenBao:** Recommend [OpenBao](../openbao/README.md) (`MPL-2.0` out-of-process CLI/API `Interop`) or [SOPS](../sops/README.md) for encrypted GitOps files.
3. **Never inject root tokens:** Require short-lived, scoped TTL leases rather than static root or broad admin tokens inside local coding sessions.
4. **Mirror fail-closed deny semantics:** Apply case-normalized explicit-deny precedence inside `srx-policy` (`Cedar`) across all secret paths.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `36,705` stars and `4,863` forks on `hashicorp/vault` (`BSL-1.1` / `NOASSERTION`), release `v2.2.3`.
* **Seal/unseal latency, lease throughput, and idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` commercial/legal risk:** IBM `Additional Use Grant` restricts hosted or embedded offerings that compete with paid Vault products (`Vault 1.15.0+`).
* **ACL case-variant bypass lesson (`v2.2.2`):** Before the fix in `v2.2.2`, explicit `deny` rules did not block case variants of denied secret paths.
* **Agent/Proxy HTML rendering risk (`v2.2.2`):** Custom plugins returning interactive HTML through Agent/Proxy previously created browser script execution surface.
* **Audit datagram failure mode (`v2.2.2`):** Large responses (for example PKI `?help=1`) failed Unix datagram syslog writes with `EMSGSIZE` / `ENOBUFS` and returned HTTP `500`.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned by the public API query on `2026-12-24`; consult vendor advisories and `CHANGELOG.md` for full history.
* **User pain points:** Post-`1.15.0` `BSL-1.1` relicensing; IBM acquisition uncertainty; operational weight of HA unseal, PKI rotation, and plugin upgrades.

---

## Architectural Trade-offs and Limitations

* **Centralized secret broker vs. local ADE runtime:** Vault excels as an enterprise multi-tenant secrets server, but adds heavy operational state (seal keys, Raft/storage, HA failover) that does not belong inside a local developer daemon.
* **Source-available license barrier:** `BSL-1.1` prevents permissive OSS embedding, redistribution, or derived pure-Rust schema copying inside `Apache-2.0` Sharbh.
* **Plugin explosion:** Independent versioned plugin binaries (`auth/*`, `database/*`, `secrets/*`) increase upgrade matrix complexity across releases.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature secrets brand (`36,705` stars, `4,863` forks) and wide auth/database/PKI plugin catalog. | **`BSL-1.1` restriction** (IBM Corp.) excludes Vault from `Apache-2.0` Sharbh core and competitive hosting. |
| Strong cryptographic barrier design (`shamir/`, dynamic leases, audit sinks, namespace ACLs). | Operational complexity across HA storage, unsealing, plugin matrices, and Enterprise-only fixes. |

| Opportunities | Threats |
| :--- | :--- |
| [OpenBao](../openbao/README.md) (`MPL-2.0`) and [SOPS](../sops/README.md) cover open-source secrets workflows via external `Interop`. | Ongoing enterprise and OSS migration from `BSL-1.1` Vault to Linux Foundation `OpenBao`. |
| Cloud-native workload identity (`OIDC`, `SPIFFE`) reduces static secret sprawl. | Managed cloud KMS/Secrets Manager products erode self-hosted Vault share. |

* **Strategic takeaway:** Keep Sharbh free of `BSL-1.1` Vault linkage and apply its ACL explicit-deny and zero-root-token lessons inside `srx-policy`.

---

## Competitive Positioning and TCO

| Dimension | Vault (`v2.2.3`) | OpenBao (`MPL-2.0` Alternative) | Sharbh Local Secret Hygiene (`Apache-2.0`) |
| --- | --- | --- | --- |
| Primary license | **`BSL-1.1` (Disqualified)** | `MPL-2.0` (external `Interop`) | Clean-room `Apache-2.0` core |
| Licensor / governance | IBM Corp. (HashiCorp) | Linux Foundation / OpenBao | Open `Apache-2.0` / DCO |
| Pricing / cost | Source-available CLI + paid HCP/Enterprise (`Undisclosed` ARR) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted binary possible | Self-hosted binary | Fail-closed local-first default |
| Extensibility | External Go plugins (`plugins/`) | Vault-compatible plugins | `Cedar` policies (`srx-policy`) + `WASI` |

* **Operational TCO:** Eliminates `BSL-1.1` legal exposure inside Sharbh while routing Vault-style estates to `OpenBao` or `SOPS`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / security engineer:** Wants dynamic short-lived credentials, PKI automation, and audit trails without `BSL-1.1` licensing risk.
* **Legal / compliance officer:** Wants strict exclusion of IBM `BSL-1.1` code, UI assets, and plugin SDKs from Sharbh deliverables.
* **Application developer:** Wants local CLI/agent workflows that never expose raw secret values in prompts or logs.
* **Switching costs:** Low-to-moderate when migrating compatible KV/auth workloads to `OpenBao`; high when migrating Enterprise-only managed-key, Transit, or PKI external-CA extensions.

---

## STRIDE Threat Model

| Category | Risk in Vault (`v2.2.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Replayed or long-lived static client token | Require short-lived scoped TTL leases only |
| **Tampering** | `BSL-1.1` code enters `Apache-2.0` repo | Enforce CI license exclusion gate |
| **Repudiation** | Dropped oversized syslog audit event (`EMSGSIZE`) | Append-only WAL audit receipts in `srxd` |
| **Information Disclosure** | Case-variant path bypasses ACL `deny` rule | Normalize paths before `srx-policy` checks |
| **Denial of Service** | Unseal quorum loss or audit socket saturation | Keep local session keys decoupled from external HA |
| **Elevation of Privilege** | Root token passed into agent environment | Block root tokens and redact env vars in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` Vault code/SDK bundled in Sharbh | Critical | Low | Legal compliance of repo | CI license scanner | Remove artifact; stay `Disqualified` |
| Root token leaked into agent prompt | Critical | Medium | Full secret store compromise | Secret redactor in `srx-sandbox` | Revoke token and rotate leases |
| Case-variant path bypasses explicit ACL deny | High | Low | Unauthorized secret read | Upgrade check (`v2.2.2+`) | Patch target or migrate to `OpenBao` |
| Interactive HTML plugin response in proxy | High | Low | Operator browser session | Agent/Proxy policy review | Upgrade past `v2.2.2` |
| Audit syslog buffer overflow drops event | Medium | Medium | Audit gap during HTTP `500` | Audit sink monitoring | Chunk payloads / fail closed |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise security teams, CISOs, and platform engineering orgs managing regulated secrets, PKI, and dynamic credentials. |
| **Positioning & Messaging** | Markets unified secrets management, encryption-as-a-service, and privileged access (`developer.hashicorp.com/vault`, `v2.2.3`) under IBM/HashiCorp. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/vault` (`36,705` stars), HashiCorp package taps, container images, and HCP Vault Dedicated. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` CLI/server paired with paid HCP Vault and Vault Enterprise. Post-IBM-acquisition standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption converted into enterprise governance sales (namespaces, HSM auto-unseal, replication, disaster recovery). |
| **Ecosystem, Partnerships & Moats** | Deep plugin catalog (`auth/*`, `database/*`, `secrets/*`), `36,705`-star brand, and IBM enterprise sales reach. |
| **Retention, Expansion & Risks** | High migration inertia across PKI and Transit keys; `BSL-1.1` relicensing created permanent split toward `OpenBao`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Exclude `BSL-1.1` Vault completely from Sharbh while offering safe out-of-process `Interop` guidance for [OpenBao](../openbao/README.md) and [SOPS](../sops/README.md).
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Pair `srx-sandbox` environment redaction and `srx-policy` (`Cedar`) with external `MPL-2.0` secret providers without embedding Go servers.
* **Auditability & governance counter-messaging:** Guarantee zero `BSL-1.1` competitive-use restrictions, case-normalized explicit deny checks, and append-only receipts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Vault Effective Today

* Defined modern dynamic secrets, Shamir unseal barriers, and pluginized PKI/Transit workflows (`36,705` stars, `4,863` forks).

### 2. How Sharbh Outperforms or Replaces It

* **Zero `BSL-1.1` legal exposure:** Excludes Vault source, SDKs, UI, and binaries from the Sharbh `Apache-2.0` codebase (`AGENTS.md`).
* **Open secrets `Interop`:** Points Vault-style estates to [OpenBao](../openbao/README.md) (`MPL-2.0` external CLI/API) and [SOPS](../sops/README.md) (`MPL-2.0` external CLI).
* **Local fail-closed secret hygiene:** Uses `srx-policy` (`Cedar`), `srx-sandbox`, and `srxd` (`ADR-0008`) to block root tokens and redact secrets from agent prompts.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Source-available `BSL-1.1` competitive-offering restrictions from IBM Corp.
* Passing static root tokens or raw secret files into autonomous agent sessions.
* Case-sensitive ACL deny gaps or unchunked audit-sink failures returning HTTP `500`.

---

## Primary Sources

* [hashicorp/vault Repository (BSL-1.1)](https://github.com/hashicorp/vault)
* [Vault `LICENSE` (BSL-1.1, IBM Corp.)](https://github.com/hashicorp/vault/blob/main/LICENSE)
* [Vault `v2.2.3` Release Tag](https://github.com/hashicorp/vault/releases/tag/v2.2.3)
* [Vault `CHANGELOG.md` (`v2.2.2` entries)](https://github.com/hashicorp/vault/blob/main/CHANGELOG.md)
* [Vault Official Documentation](https://developer.hashicorp.com/vault)

---

## Cross-References

* [OpenBao Dossier](../openbao/README.md)
* [SOPS Dossier](../sops/README.md)
* [Terraform Dossier](../terraform/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
