# Nomad

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [hashicorp/nomad](https://github.com/hashicorp/nomad) *(`www.nomadproject.io`)*
* **Access & License:** Source-available, **`BSL-1.1`** *(IBM Corp. Business Source License with competitive-offering restriction; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Go** (`go 1.26.10`) workload orchestrator and cluster scheduler (`acl/`, `api/`, `client/`, `command/`, `drivers/`, `jobspec2/`, `nomad/`, `plugins/`, `scheduler/`, `ui/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Nomad** (`hashicorp/nomad`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/nomad` | SPDX `NOASSERTION` | release `v2.1.1` | stars `17,184` | pushed `2026-12-16` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nomad` Go CLI (`command/`) for job submission, allocations, logs, exec, ACLs, and nodes. |
| **TUI** | None | Streaming stdout logs and status tables only. |
| **Desktop GUI** | None | Headless server/client binary paired with built-in web UI. |
| **IDE** | None | No bundled IDE; HCL2 jobspec tooling lives externally. |
| **Web** | Full | Built-in web UI under `ui/` served by Nomad servers. |
| **Mobile** | None | No official mobile client. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `BSL-1.1` disqualification (`LICENSE`):** Licensor is **International Business Machines Corporation (IBM)**; `Nomad 1.7.0+` prohibits hosted or embedded offerings that compete with paid IBM Nomad versions (`AGENTS.md` Section 1).
* **Open alternatives recommended:** Use [K3s](../k3s/README.md), [kind](../kind/README.md), or [Podman](../podman/README.md) (`Apache-2.0` external `Interop`).
* **Go module pins (`go.mod`):** Targets `go 1.26.10` and retains pinned replaces for `go-winio` and a forked `hashicorp/hcl v1.0.1-nomad-1`, plus local `./api` and `./jobspec2`.
* **No source, jobspec, or runtime linkage:** Sharbh excludes Nomad source code, `jobspec2` parsers, task drivers, and binaries from its `Apache-2.0` core.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Nomad:** Source-available **`BSL-1.1`** (IBM Corp.) violates the Sharbh `Apache-2.0` clean-room allowlist (`AGENTS.md` Section 1).
* **Single-binary server and client (`nomad/`, `client/`):** Combines Raft-backed server state and task-running client agents inside one Go binary.
* **HCL2 job specification (`jobspec2/`):** Declares `service`, `batch`, and `system` jobs across task groups, constraints, volumes, and scaling policies.
* **Pluggable task drivers (`drivers/`, `plugins/`):** Schedules containerized and non-containerized workloads (`docker`, `exec`, `raw_exec`, `java`) on shared hosts.
* **Optimistic concurrency scheduler (`scheduler/`):** Runs parallel evaluation workers against immutable plan queues to reduce head-of-line scheduling contention.
* **Namespace and ACL isolation (`acl/`):** Enforces namespace-scoped policies across jobs, deployments, allocations, evaluations, scaling policies, and host volumes.
* **Log and dispatch file hardening (`v2.1.1`, `GH-28605`):** Hardened file creation for task log files and dispatch payloads on Nomad clients.
* **Symlink migration guard (`v2.1.1`, `GH-28605`):** Refuses to migrate task directories that contain symlinks, preventing host path traversal during allocation migration.
* **Namespace enumeration fixes (`v2.1.1`, `GH-28597`):** Closed cross-namespace ID and metadata leaks in Prefix Search, Read Dynamic Host Volume, and Read Scaling Policy APIs.
* **Clean-room `Apache-2.0` pattern in Sharbh:** Keep local worker scheduling and confinement inside pure-Rust `srxd`, `srx-sandbox`, and `srx-policy` (`ADR-0008`), routing cluster orchestration to `K3s`, `kind`, or `Podman`.

```mermaid
flowchart LR
    Job["Workload Job Spec (HCL2)"] --> Block["Sharbh Policy: Nomad BSL-1.1 Disqualified"]
    Block -.->|"Recommended External Interop"| Alt["K3s / kind / Podman (Apache-2.0)"]
    Alt --> Local["Sharbh srxd + srx-sandbox (Pure-Rust Worker Control)"]
```

---

## Release Notes and Feature Evolution

* **`v2.1.1` (`2026-10-29`, pushed `2026-12-16`, `17,184` stars, `2,189` forks, `NOASSERTION` / `BSL-1.1`):** Hardened file creation for log files and dispatch payloads plus symlink migration refusal (`GH-28605`); fixed cross-namespace ID/metadata enumeration across Prefix Search, Read Dynamic Host Volume, and Read Scaling Policy APIs (`GH-28597`); fixed immediate batch queue constraint timeout (`GH-28687`).
* **Enterprise changelog tags (`2026-10-28`):** Parallel maintenance branches remain active (`ent-changelog-1.11.12`, `ent-changelog-1.10.18`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/hashicorp/nomad`, `go 1.26.10`, local `replace` for `api` and `jobspec2`, forked `hashicorp/hcl v1.0.1-nomad-1`, `LICENSE` (`BSL-1.1`, IBM Corp.).
* **Repository layout:** `acl/`, `api/`, `ci/`, `client/`, `command/`, `drivers/`, `e2e/`, `jobspec2/`, `lib/`, `nomad/`, `plugins/`, `scheduler/`, `scripts/`, `terraform/`, `ui/`.
* **Configuration surface:** HCL server/client blocks covering datacenter, Raft bootstrap, driver allowlists (for example `raw_exec`), TLS, and ACLs (excluded from Sharbh core).
* **Keybindings:** No TUI keybindings; web dashboard under `ui/` uses browser input.

---

## Developer Workflow Analysis

1. **Block `BSL-1.1` artifacts:** Exclude Nomad source code, `jobspec2` parsers, client drivers, and binaries from Sharbh.
2. **Route lightweight clusters to `K3s`/`kind`/`Podman`:** Recommend `Apache-2.0` external `Interop` targets for teams needing simple container or batch scheduling.
3. **Apply symlink and namespace lessons:** Enforce symlink refusal (`O_NOFOLLOW`) and namespace-scoped search filters inside `srx-sandbox` and `srx-policy`.
4. **Never enable `raw_exec` casually:** Remind operators that unsandboxed host drivers bypass container isolation completely.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,184` stars and `2,189` forks on `hashicorp/nomad` (`BSL-1.1` / `NOASSERTION`), release `v2.1.1`.
* **Scheduling latency, allocation throughput, and idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` commercial/legal risk:** IBM `Additional Use Grant` prohibits hosted or embedded competitive offerings for `Nomad 1.7.0+`.
* **File and symlink client hardening (`v2.1.1`, `GH-28605`):** Previously exposed risk during log/dispatch file creation and symlinked task directory migration.
* **Cross-namespace API leaks (`v2.1.1`, `GH-28597`):** Prefix Search, Read Dynamic Host Volume, and Read Scaling Policy APIs leaked IDs or metadata across disallowed namespaces.
* **Unsandboxed driver risk:** Enabling `raw_exec` executes arbitrary host commands directly as the Nomad client user.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; track fixes via release notes.
* **User pain points:** `BSL-1.1` relicensing; smaller third-party operator ecosystem than Kubernetes; deep coupling with Vault and Consul for secrets and discovery.

---

## Architectural Trade-offs and Limitations

* **Simplicity vs. ecosystem breadth:** Nomad offers a simpler single-binary scheduler than full Kubernetes, but loses ecosystem tooling, CRDs, and CNCF governance.
* **License barrier:** `BSL-1.1` bars Sharbh from reusing Nomad scheduler concepts via code or embedding Nomad binaries.
* **Host-level driver trust:** Supporting non-containerized `exec`/`raw_exec` jobs enlarges client privilege risk compared to pure `Landlock`/`seccomp`/microVM confinement in `srx-sandbox`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean single-binary Raft scheduler (`17,184` stars, `2,189` forks) supporting batch, service, and non-container workloads. | **`BSL-1.1` restriction** (IBM Corp.) excludes Nomad from `Apache-2.0` Sharbh core and competitive hosting. |
| Optimistic concurrent scheduling and straightforward HCL2 `jobspec2` ergonomics. | Tight coupling to Consul/Vault (`BSL-1.1`) and smaller ecosystem than Kubernetes (`K3s`/`kind`). |

| Opportunities | Threats |
| :--- | :--- |
| [K3s](../k3s/README.md) (`Apache-2.0`) delivers lightweight single-binary Kubernetes with full CNCF compatibility. | `BSL-1.1` licensing stalls new greenfield adoption in favor of open orchestrators. |
| Rootless [Podman](../podman/README.md) and microVMs isolate local workloads without Raft daemons. | Cloud serverless batch/container services replace self-hosted Nomad clusters. |

* **Strategic takeaway:** Keep Nomad `Disqualified` under `BSL-1.1` and adopt its symlink-refusal and namespace-isolation hardening patterns inside `srx-sandbox` and `srx-policy`.

---

## Competitive Positioning and TCO

| Dimension | Nomad (`v2.1.1`) | K3s (`Apache-2.0` Alternative) | Sharbh Local Worker Plane (`srxd`) |
| --- | --- | --- | --- |
| Primary license | **`BSL-1.1` (Disqualified)** | `Apache-2.0` (external `Interop`) | Clean-room `Apache-2.0` core |
| Licensor / governance | IBM Corp. (HashiCorp) | CNCF Sandbox | Open `Apache-2.0` / DCO |
| Pricing / cost | Source-available + paid Enterprise (`Undisclosed` ARR) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted binary | Self-hosted binary | Local-first zero-cluster daemon |
| Extensibility | Task driver plugins (`plugins/`) | Kubernetes CRDs | `srx-sandbox` traits + `WASI` |

* **Operational TCO:** Eliminates `BSL-1.1` compliance risk and avoids operating a separate HashiCorp cluster stack for developer orchestration.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / infrastructure engineer:** Wants lightweight multi-workload scheduling without full Kubernetes operational overhead or `BSL-1.1` risk.
* **Legal / compliance officer:** Wants zero `BSL-1.1` scheduler code, `jobspec2` parsers, or binaries inside Sharbh.
* **Systems developer:** Wants safe local task isolation that blocks symlink traversal and cross-namespace reads.
* **Switching costs:** Moderate for standalone container/batch jobs moving to `K3s` or `Podman`; high for fleets tightly integrated with Consul, Vault, and legacy `raw_exec` drivers.

---

## STRIDE Threat Model

| Category | Risk in Nomad (`v2.1.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Reused or overbroad ACL token | Capability-scoped session tokens in `srxd` |
| **Tampering** | Symlinked task directory migration (`GH-28605`) | Enforce `O_NOFOLLOW` and path confinement in `srx-sandbox` |
| **Repudiation** | Unaudited dispatch payload execution | Append-only audit logs in `srxd` |
| **Information Disclosure** | Cross-namespace API enumeration (`GH-28597`) | Default-deny tenant filtering in `srx-policy` |
| **Denial of Service** | Batch queue timeout stall (`GH-28687`) | Bounded worker queues with explicit timeouts |
| **Elevation of Privilege** | Unsafe `raw_exec` host driver enabled | Disallow unsandboxed host execution by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` Nomad code/SDK bundled in Sharbh | Critical | Low | Legal compliance of repo | CI license scanner | Remove artifact; keep `Disqualified` |
| Symlinked task directory migrated on client | High | Low | Host filesystem escape | Upgrade check (`v2.1.1+`) | Refuse symlinks (`O_NOFOLLOW`) |
| Cross-namespace metadata enumeration | Medium | Low | Multi-tenant info leak | ACL API audit | Upgrade past `v2.1.1` |
| `raw_exec` driver exposed to untrusted jobs | Critical | Medium | Full host compromise | Config policy check | Disable `raw_exec`; use `srx-sandbox` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Mid-market and enterprise ops teams running mixed batch, legacy binary, and container fleets outside full Kubernetes. |
| **Positioning & Messaging** | Markets simple, flexible single-binary workload orchestration (`www.nomadproject.io`, `v2.1.1`) integrated with Consul and Vault. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/nomad` (`17,184` stars), HashiCorp package taps, container images, and IBM enterprise sales. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` binary paired with paid Nomad Enterprise. Post-IBM-acquisition standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Kubernetes-alternative adoption expanded into enterprise HashiCorp stack bundles (Nomad + Consul + Vault). |
| **Ecosystem, Partnerships & Moats** | Low-complexity single-binary ergonomics, non-container workload support, and HashiCorp/IBM suite tie-in. |
| **Retention, Expansion & Risks** | Niche retention for legacy/batch fleets; `BSL-1.1` relicensing and `K3s` growth constrain greenfield share. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Keep Sharbh free of `BSL-1.1` Nomad code and point lightweight cluster users to `Apache-2.0` [K3s](../k3s/README.md), [kind](../kind/README.md), and [Podman](../podman/README.md).
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Deliver single-daemon local worker scheduling inside `srxd` and `srx-sandbox` without Raft servers or `raw_exec` exposure.
* **Auditability & governance counter-messaging:** Guarantee zero `BSL-1.1` restrictions, strict symlink refusal, and default-deny namespace isolation (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nomad Effective Today

* Provides an approachable single-binary Raft scheduler (`17,184` stars, `2,189` forks) spanning containers, batch jobs, and non-container executables.

### 2. How Sharbh Outperforms or Replaces It

* **Zero `BSL-1.1` legal exposure:** Excludes Nomad source, `jobspec2` parsers, client drivers, and binaries from Sharbh (`AGENTS.md`).
* **Open orchestrator `Interop`:** Points teams needing cluster scheduling to [K3s](../k3s/README.md), [kind](../kind/README.md), or [Podman](../podman/README.md) (`Apache-2.0`).
* **Hardened pure-Rust worker plane:** Runs local task confinement inside `srxd`, `srx-sandbox`, and `srx-policy` (`ADR-0008`) with symlink refusal and namespace isolation.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Source-available `BSL-1.1` restrictions from IBM Corp.
* Cross-namespace prefix/volume/policy enumeration gaps (`GH-28597`).
* Unsandboxed `raw_exec` execution defaults on shared developer hosts.

---

## Primary Sources

* [hashicorp/nomad Repository (BSL-1.1)](https://github.com/hashicorp/nomad)
* [Nomad `LICENSE` (BSL-1.1, IBM Corp.)](https://github.com/hashicorp/nomad/blob/main/LICENSE)
* [Nomad `v2.1.1` Release Notes](https://github.com/hashicorp/nomad/releases/tag/v2.1.1)
* [Nomad Official Website](https://www.nomadproject.io/)

---

## Cross-References

* [K3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [Podman Dossier](../podman/README.md)
* [Vault Dossier](../vault/README.md)
* [Consul Dossier](../consul/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
