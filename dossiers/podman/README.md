# Podman

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [podman-container-tools/podman](https://github.com/podman-container-tools/podman) *(transferred from `containers/podman` and `containers/libpod`; `podman.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** daemonless OCI container engine (`libpod`, `Netavark`, `CRIU`, Linux rootless + macOS/Windows VM)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Podman** (`podman-container-tools/podman`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `podman-container-tools/podman` | SPDX `Apache-2.0` | release `v6.2.1` | stars `33,554` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `podman` daemonless CLI covering images, containers, pods, builds, checkpointing, and VM machines (`cmd/`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Separate Podman Desktop project; core repository is headless CLI/API. |
| **IDE** | None | Editor-agnostic OCI container runtime. |
| **Web** | None | Documentation site at `podman.io` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Quarterly PGP-signed releases:** Releases publish every February, May, August, and November with PGP keys documented under `containers/release-keys`; only the latest release receives upstream support unless an LTS is designated.
* **Mac and Windows machine layer:** Ships `build_osx.md` and `build_windows.md` running Linux containers inside a Podman-managed virtual machine.
* **Security & governance artifacts:** Root ships `THREAT_MODEL.md`, `LLM_POLICY.md`, `SECURITY.md`, `GOVERNANCE.md`, `ADOPTERS.md`, `MAINTAINERS.md`, `ROADMAP.md`, and `AGENTS.md`.
* **OpenSSF and LFX health tracking:** Displays OpenSSF Best Practices badge (`10499`) and LFX Health Score / Contributor badges.

---

## Core Concepts and Technical Mechanisms

* **Daemonless OCI execution:** Runs containers and pods as direct child processes of `podman` via `libpod` without a privileged background root daemon.
* **Rootless Linux user namespaces:** Maps unprivileged host UIDs inside containers with `--userns` and `crun` or `runc` OCI runtimes to limit privilege escalation.
* **OCI image build and trust:** Builds images from `Containerfile` or `Dockerfile` via `podman build` and verifies registry signatures before pull.
* **Multi-container pod grouping:** Shares network and IPC namespaces across co-located containers managed via `podman pod` commands.
* **Userspace container networking:** Delegates bridge creation, IP allocation, DNS, and port rules to `Netavark` across rootless and rootful networks.
* **Live container checkpoint and restore:** Freezes and restores active container memory and filesystem state on Linux through `CRIU` integration.
* **Managed macOS and Windows VMs:** Bridges non-Linux hosts via `podman machine` virtual machines documented in `build_osx.md` and `build_windows.md`.
* **Quarterly PGP release cadence:** Publishes quarterly releases (`v6.2.1`) signed with keys in `containers/release-keys` under a single-latest-release support window.
* **Security and governance artifacts:** Ships `THREAT_MODEL.md`, `LLM_POLICY.md`, `SECURITY.md`, `GOVERNANCE.md`, and `AGENTS.md` alongside `cmd/`, `completions/`, `.golangci.yml`, and `.packit.yaml`.
* **Strict resource and flag controls:** Enforces `--memory` and `--cpus` caps on `podman run` while Sharbh's `srx-policy` rejects `--privileged` and host-root mounts.
* **Sharbh `Interop` boundary:** Sharbh defaults to native `srx-sandbox` (`Landlock`, `Seatbelt`, `AppContainer`) and `Tier1MicroVm`, and exposes `podman` as an optional `SandboxProvider`.

```mermaid
flowchart LR
    Srx["srx-sandbox (Pure Rust)"] --> Native["Default: Landlock / Seatbelt / AppContainer"]
    Srx -.->|"Optional Interop"| Pod["podman v6.2.1 CLI (libpod)"]
    Pod --> Net["Netavark + CRIU + Containerfile"]
    Pod --> Exec["Rootless Linux or macOS/Windows VM"]
```

---

## Release Notes and Feature Evolution

* **`v6.2.1` (`2026-11-24`, pushed `2026-12-21`, `33,554` stars, `3,518` forks, `Apache-2.0`):** Active `6.x` daemonless OCI/pod manager transferred to `podman-container-tools/podman`, shipping quarterly PGP-signed releases, `THREAT_MODEL.md`, `LLM_POLICY.md`, and Go `libpod` APIs.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes CLI entrypoints in `cmd/`, shell completions in `completions/`, build guides (`build_osx.md`, `build_windows.md`), `Makefile`, `.golangci.yml`, `.packit.yaml`, `.fmf/`, and governance files (`GOVERNANCE.md`, `REVIEWING.md`, `TRIAGE.md`).
* **Verification policy:** Documents release signing keys in `containers/release-keys` and threat analysis in `THREAT_MODEL.md`.

---

## Developer Workflow Analysis

1. **Install runtime:** Operator installs `podman` natively on Linux or initializes a Podman VM on macOS/Windows.
2. **Build or pull image:** Team builds OCI images from `Containerfile` / `Dockerfile` or pulls verified images from registries.
3. **Run rootless container or pod:** Developer launches isolated single containers or multi-container pods using `Netavark` networking.
4. **Checkpoint or discard:** Optional `CRIU` checkpoint/restore preserves state or tears down ephemeral build containers cleanly.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (daemonless on Linux; VM-backed footprint on macOS/Windows depends on allocated machine resources).
* **GitHub traction:** `33,554` stars, `3,518` forks, and `1,000` open issues on `podman-container-tools/podman` (`Apache-2.0`), release `v6.2.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Rootless advantage vs. VM mounts:** Daemonless rootless execution reduces privilege-escalation blast radius on Linux, but overbroad volume mounts on Linux/macOS/Windows still expose host workspace files.
* **Fast-moving support window:** Upstream supports only the most recent release unless a specific LTS is published, requiring disciplined patching.
* **CVEs and advisories:** Always track NVD advisories for `podman`, `libpod`, `Netavark`, `crun`/`runc`, and guest VM images in production CI.
* **User pain points:** `1,000` open issues; macOS/Windows still require a managed VM; Go/OCI toolchain external to Rust; occasional rootless networking or filesystem UID-mapping friction.

---

## SWOT Analysis

* **Strengths:** Gold-standard `Apache-2.0` daemonless OCI/pod engine (`33,554` stars, `v6.2.1`), rootless Linux design, PGP-signed releases, `THREAT_MODEL.md`, and OpenSSF Best Practices badge.
* **Weaknesses:** Still requires a Linux VM on macOS/Windows, narrow single-release support window, `1,000` open issues, and Go external binary dependency.
* **Opportunities:** Clean optional `Interop` `SandboxProvider` for Linux-container build and test pipelines inside Sharbh.
* **Threats:** Native OS confinement (`Landlock`, `Seatbelt`) and ultra-light microVMs (`nvx`, `microsandbox`) offer lower startup latency for per-command agent isolation.

---

## Competitive Positioning and TCO

| Dimension | Podman (`v6.2.1`) | Sharbh `srx-sandbox` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Go CLI (`libpod`) + `Netavark` + VM (macOS/Win) | Pure-Rust OS confinement + `Tier1MicroVm` |
| Daemon model | Daemonless child processes | Daemonless per-step worker sandbox |
| Cold start | Fast on Linux; VM boot on macOS/Windows | Sub-millisecond OS sandbox / fast microVM |
| Mount discipline | User-specified volume flags | Deny-by-default CoW worktree copy |
| OCI / pods | Full `Containerfile` / pod / `CRIU` support | Optional external `SandboxProvider` target |

* **Operational TCO:** Defaulting to native OS confinement avoids managing OCI images and macOS/Windows VMs for everyday editing while keeping existing `Containerfile` workflows accessible.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Linux security engineer:** Wants rootless, daemonless OCI container execution with PGP-signed binaries and explicit threat modeling.
* **CI/CD operator:** Wants `Containerfile`-compatible builds, `Netavark` networking, and optional `CRIU` snapshots without a root Docker daemon.
* **Sharbh user:** Wants optional `Interop` execution inside an existing rootless `podman` setup for Linux-specific integration tests.
* **Switching costs:** Low; `podman` remains an optional out-of-process target with standard OCI flags and zero forced migration.

---

## STRIDE Threat Model

| Category | Risk in Podman (`v6.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Pulled unsigned OCI image impersonates base image | Require digest pinning and image trust checks |
| **Tampering** | Writable bind mount lets agent alter host repo | Mount only isolated CoW worktree copy |
| **Repudiation** | Ad-hoc `podman run` skips ADE audit trail | Log command, image digest, and exit in `srx-audit.db` |
| **Information Disclosure** | Host env/secrets passed via `-e` leak to image | Strip ambient env; use `ByoProxyInjected` keyring |
| **Denial of Service** | Unbounded container memory/CPU starves host | Pass strict `--memory`, `--cpus`, and timeout limits |
| **Elevation of Privilege** | `--privileged` or socket mount breaks isolation | Forbid privileged flags and socket mounts in `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent passes `--privileged` or host `/` mount | Sandbox escape | Critical | Policy flag filter | Block unsafe container flags in `srx-policy` |
| Outdated Podman lags upstream support window | Unpatched runtime CVE | High | Version inventory check | Alert operator on stale `podman` version |
| Podman VM stopped on macOS/Windows | Build step fails | Low | Machine health probe | Return actionable diagnostic or fallback |
| Rootless UID-map mismatch breaks file writes | Build artifact error | Medium | Pre-flight write test | Use isolated CoW copy and `--userns` defaults |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux security engineers, CI/CD operators, and regulated enterprise teams that ban privileged root container daemons. |
| **Positioning & Messaging** | Daemonless, rootless `Apache-2.0` OCI engine (`v6.2.1`) with Docker CLI parity, `Netavark` networking, `CRIU` checkpointing, and PGP-signed quarterly releases. |
| **Distribution & Acquisition Channels** | Linux distro packages, `podman-container-tools/podman` (`33,554` stars, `3,518` forks), `podman.io`, OpenSSF Best Practices badge, and Podman Desktop. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source CLI and `libpod` runtime; commercial enterprise support revenue via Linux vendors remains `Undisclosed` in upstream repo docs. |
| **Sales Motion & Adoption Loop** | Drop-in `Containerfile` and `Dockerfile` compatibility eases Docker migration; macOS and Windows developers adopt via managed Linux VMs. |
| **Ecosystem, Partnerships & Moats** | Deep OCI standards alignment, `THREAT_MODEL.md` and `LLM_POLICY.md` governance, and `containers/release-keys` cryptographic provenance. |
| **Retention, Expansion & Risks** | Narrow single-release upstream support window, `1,000` open issues, and macOS/Windows VM startup lag favor native OS sandboxes for per-command agent isolation. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Expose an operator's existing rootless `podman` runtime as an optional out-of-process `SandboxProvider` for `Containerfile` integration tests (`ADR-0008`).
* **Zero-lock-in path:** Default everyday coding tasks to sub-millisecond pure-Rust `srx-sandbox` confinement (`Landlock`, `Seatbelt`, `AppContainer`) and `Tier1MicroVm` providers without Go or VM overhead.
* **Boundary messaging:** Enforce fail-closed flag guards in `srx-policy` against `--privileged` and host-root mounts while keeping `podman` external to Sharbh's `Apache-2.0` core.

---

## How Sharbh Surpasses or Uses This

### What Makes Podman Effective Today

* Leads daemonless OCI and pod management (`33,554` stars, `Apache-2.0`, `v6.2.1`) with `libpod`, rootless Linux execution, `Netavark` networking, `CRIU` checkpoint/restore, PGP-signed quarterly releases, and `THREAT_MODEL.md` rigor.

### How Sharbh Outperforms or Uses It

* **Optional rootless `SandboxProvider`:** Invokes an operator's existing `podman` runtime out-of-process with strict flag filtering, digest pinning, and memory/CPU caps for OCI-based builds.
* **Sub-millisecond default confinement:** Uses pure-Rust OS sandboxing (`Landlock`, `Seatbelt`, `AppContainer`) and fast `Tier1MicroVm` providers without requiring Go or macOS/Windows VMs.
* **Fail-closed flag guard:** Blocks `--privileged`, host-root mounts, and unpinned image pulls before spawning any external container.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Linux VM to isolate basic local commands on macOS and Windows.
* Narrow single-release upstream support burden inside the core ADE runtime.
* Allowing untrusted agent prompts to supply raw container runtime flags.

---

## Primary Sources

* [podman-container-tools/podman Repository (Apache-2.0)](https://github.com/podman-container-tools/podman)
* [podman-container-tools/podman Releases](https://github.com/podman-container-tools/podman/releases)
* [podman-container-tools/podman Issues](https://github.com/podman-container-tools/podman/issues)
* [Podman Official Documentation](https://podman.io/docs)

---

## Cross-References

* [Colima Dossier](../colima/README.md)
* [Lima Dossier](../lima/README.md)
* [nvx Dossier](../nvx/README.md)
* [microsandbox Dossier](../microsandbox/README.md)
* [E2B Dossier](../e2b/README.md)
* [Cloud & Container Sandboxes Cluster](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
