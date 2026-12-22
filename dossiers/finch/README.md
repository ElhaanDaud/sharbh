# Finch

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [runfinch/finch](https://github.com/runfinch/finch) *(`www.runfinch.com`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** container client bundling `containerd`, `lima-vm`, and `nerdctl` (`cmd/finch`, `cmd/credserver`, `cmd/finchhost-credential-helper`, `pkg/lima`, `config.yaml`, `networks.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Finch** (`runfinch/finch`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `runfinch/finch` | SPDX `Apache-2.0` | release `v1.19.0` | stars `4,085` | pushed `2026-12-18` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `finch` Go binary in `cmd/finch` wrapping `nerdctl`, `containerd`, and `lima-vm`. |
| **TUI** | None | Standard CLI output and logs (`pkg/flog`); no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI and native installers (`installer-builder`, `msi-builder`). |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Public benchmark dashboard at `runfinch.github.io/finch/dev/bench/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Credential helpers:** Ships `cmd/credserver` and `cmd/finchhost-credential-helper` alongside `pkg/credserver` to bridge host registry credentials into the VM.
* **Opinionated VM networking:** `networks.yaml` defines `finch-shared` (`192.168.105.1/24`) and `host` (`192.168.106.1/24`) using `/opt/finch/bin/socket_vmnet`.
* **Systemd and platform builds:** Includes `finch@.service`, `Makefile.darwin`, `Makefile.windows`, `installer-builder`, `msi-builder`, and `winres` for macOS, Linux, and Windows packaging.
* **Resource overrides:** `config.yaml` documents optional fields (`memory: 4GiB`, `cpus: 4`) and states that an empty file is valid.

---

## Core Concepts and Technical Mechanisms

* **Opinionated container bundle:** Combines `containerd/v2` (`2.2.8` in `v1.19.0`), `nerdctl`, and `lima-vm` behind one native installer rather than exposing separate daemon choices.
* **VM-isolated Linux runtime:** Manages guest virtual machines through `pkg/lima`, `pkg/disk`, `pkg/fmemory`, and `pkg/fssh` on macOS and Windows hosts.
* **Strict root-owned `socket_vmnet` paths:** `networks.yaml` requires `/opt/finch/bin/socket_vmnet`, `/private/var/run/finch-lima`, and `/private/etc/sudoers.d/finch-lima` to have zero symlinks and non-user-writable parents.
* **PID-file tamper defense:** Because `vde_vmnet` runs via `sudo`, `networks.yaml` warns that user-writable PID directories would allow arbitrary privileged process termination.
* **Cross-platform host credential bridging:** `cmd/credserver` and `cmd/finchhost-credential-helper` forward registry authentication requests from guest containers without storing plain secrets in the VM image.
* **Why Sharbh uses it as Interop:** Sharbh runs agent commands natively inside `srx-sandbox` (`Seatbelt`, `Landlock`, `seccomp`) without requiring a VM daemon, and calls `finch` only when a target repo explicitly needs OCI container builds or integration tests.

```mermaid
flowchart LR
    Repo["Target Repo (Containerfile)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Finch["finch v1.19.0 (Go CLI)"]
    Finch --> Lima["lima-vm + socket_vmnet"]
    Lima --> Ctr["containerd/v2 + nerdctl"]
```

---

## Release Notes and Feature Evolution

* **`v1.19.0` (`2026-09-16`, pushed `2026-12-18`, `4,085` stars, `120` forks, `Apache-2.0`):** Updates `github.com/containerd/containerd/v2` from `2.2.5` to `2.2.8`.
* **`v1.18.0` (`2026-08-20`):** Updates `golang.org/x/image` from `0.38.0` to `0.41.0` for installer/tooling dependencies.
* **`v1.17.2` (`2026-06-30`):** Security and stability dependency bumps for `github.com/containerd/containerd/v2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Default `config.yaml`:** Sets optional VM sizing keys (`memory: 4GiB`, `cpus: 4`); additional VM config drops live under `finch.yaml.d`.
* **Network config (`networks.yaml`):** Configures `paths.socketVMNet`, `paths.varRun`, `paths.sudoers`, `group: everyone`, and `networks` (`finch-shared`, `host` with `mode`, `gateway`, `dhcpEnd`, `netmask`).
* **Repository layout:** Organizes `cmd/` (`credserver`, `finch`, `finchhost-credential-helper`), `pkg/` (`command`, `config`, `credserver`, `dependency`, `disk`, `flog`, `fmemory`, `fssh`, `lima`, `support`, `system`, `templates`, `version`, `winutil`), `benchmark/`, `e2e/`, `installer-builder/`, and `msi-builder/`.

---

## Developer Workflow Analysis

1. **Install bundle:** Operator installs Finch via `installer-builder` (macOS), `msi-builder` (Windows), or native package manager.
2. **Tune VM resources:** Engineer sets `memory` and `cpus` in `config.yaml` or leaves the file empty for defaults.
3. **Run container commands:** Engineer or CI job invokes `finch` commands proxied to `nerdctl` and `containerd/v2` inside the Lima VM.
4. **Authenticate registries:** `cmd/credserver` serves host credentials when pulling private images.

---

## Empirical Metrics and Benchmarks

* **Upstream benchmarks:** Public benchmark suite hosted at `runfinch.github.io/finch/dev/bench/`; `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `4,085` stars, `120` forks, and `98` open issues on `runfinch/finch` (`Apache-2.0`), release `v1.19.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Privileged network helper surface:** `networks.yaml` explicitly documents that `vde_vmnet` PID files and parent directories must stay non-writable by regular users to block privileged process killing.
* **Symlink path hardening:** Canonical paths such as `/private/var/run/finch-lima` avoid `/var` symlinks during privileged `sudoers` validation.
* **Dependency maintenance:** Recent releases (`v1.17.2`–`v1.19.0`) focus heavily on updating `containerd/v2` and Go dependencies to keep container isolation current.
* **User pain points:** `98` open issues; VM memory/CPU overhead (`4GiB` / `4` CPUs default) exceeds native OS sandboxes; credential helper setup adds friction across corporate proxies.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license, cohesive `containerd/v2` + `nerdctl` + `lima-vm` bundle, strict `socket_vmnet` path hardening, and cross-platform packaging (`Darwin`, `Windows`, `Linux`).
* **Weaknesses:** Higher baseline RAM/CPU footprint than native sandboxes, `sudo`-backed networking helper complexity, and smaller community (`4,085` stars) than Docker or Podman.
* **Opportunities:** Gives Sharbh a permissive `Apache-2.0` OCI container `Interop` target on macOS and Windows when users avoid Docker Desktop licensing.
* **Threats:** Competes directly with `colima`, `podman`, `lima`, and Apple's native containerization tooling on macOS.

---

## Competitive Positioning and TCO

| Dimension | Finch (`v1.19.0`) | Sharbh `srx-sandbox` |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Isolation primitive | `lima-vm` + `containerd/v2` | Native OS sandbox (`Seatbelt`, `Landlock`, `seccomp`) |
| Default memory | `4GiB` VM (`config.yaml`) | Zero VM; process-level limits |
| Registry credentials | `cmd/credserver` helper | Policy-gated secret broker |
| Symlink defense | `/private/var` non-symlink rule | Canonicalized worktree boundaries |
| Execution role | Optional OCI build/test `Interop` | Primary agent execution runtime |

* **Operational TCO:** Avoids commercial container desktop fees for teams that already standardize on `nerdctl` and `containerd/v2` while Sharbh keeps routine agent execution VM-free.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one `Apache-2.0` installer packaging `containerd/v2`, `nerdctl`, and `lima-vm` without manual component wiring.
* **Release operator:** Wants reproducible container builds across macOS and Windows using `config.yaml` and `finchhost-credential-helper`.
* **Security team:** Wants explicit non-symlink, root-owned `socket_vmnet` boundaries documented in `networks.yaml`.
* **Switching costs:** Low; Finch tracks standard `nerdctl` and OCI workflows, so target repos switch between `finch`, `colima`, and `podman` with minimal changes.

---

## STRIDE Threat Model

| Category | Risk in Finch (`v1.19.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Malicious container spoofs registry helper socket | Broker registry credentials per task inside `srx` |
| **Tampering** | User-writable PID file causes wrong process kill | Verify root-owned `/private/var/run/finch-lima` invariants |
| **Repudiation** | Ad-hoc VM container runs leave no audit receipt | Record image digests and commands in `srx-audit.db` |
| **Information Disclosure** | Host credential helper leaks private tokens to VM | Limit helper scope to approved registry hosts only |
| **Denial of Service** | VM exhausts host RAM under `4GiB`+ workloads | Enforce caps before invoking optional `finch` tasks |
| **Elevation of Privilege** | Symlinked `varRun` or `sudoers` path hijack | Keep `finch` optional outside core `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `socket_vmnet` parent path becomes writable | Privileged process risk | High | Startup permission check | Fail closed and require root-owned `/opt/finch` |
| `containerd/v2` CVE lags upstream release | Container escape risk | High | Dependency audit | Track Finch release tag in `srx doctor` |
| VM fails to boot with `4GiB` RAM limit | Container tests blocked | Medium | CLI exit code | Report VM error and allow host fallback |
| Credential helper socket unreachable | Private image pull fails | Low | Pull error output | Prompt operator for scoped registry auth |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, release operators, and enterprises avoiding commercial container desktop fees on macOS and Windows. |
| **Positioning & Messaging** | Markets a cohesive `Apache-2.0` CLI bundling `containerd/v2` (`2.2.8`), `nerdctl`, and `lima-vm` behind one native installer. |
| **Distribution & Acquisition Channels** | Distributed via `runfinch/finch` (`4,085` stars, `120` forks, `v1.19.0`), `installer-builder` (macOS), `msi-builder` (Windows), and `www.runfinch.com`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source bundle (`$0`). Commercial support plans and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve bottom-up installation for OCI builds and `nerdctl` workflows; AWS-backed credibility supports enterprise Docker Desktop replacements. |
| **Ecosystem, Partnerships & Moats** | Anchored in CNCF `containerd/v2`, `nerdctl`, and `lima-vm`, with native registry helpers (`cmd/credserver`) and public benchmark dashboards. |
| **Retention, Expansion & Risks** | `4GiB` / `4`-CPU VM baseline overhead, `sudo`-backed `socket_vmnet` complexity, and rivalry from `colima`, `podman`, and Apple containerization limit reach. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose `finch` strictly as an optional `Apache-2.0` OCI container `Interop` target invoked only when repositories require container builds or integration tests.
* **Zero-lock-in land-and-expand path:** Run routine agent isolation directly inside zero-VM `srx-sandbox` (`Seatbelt`, `Landlock`, `seccomp`) while logging optional `finch` image digests in `srx-audit.db` under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Never require a `4GiB` VM or `sudo`-managed `vde_vmnet` helper for local file edits or shell commands.

---

## How Sharbh Surpasses or Uses This

### What Makes Finch Effective Today

* Packages `containerd/v2` (`2.2.8`), `nerdctl`, and `lima-vm` under a single `Apache-2.0` installer (`4,085` stars, `v1.19.0`) with explicit `socket_vmnet` security rules and native credential helpers.

### How Sharbh Outperforms or Uses It

* **Optional OCI `Interop` target:** Sharbh calls `finch` only for explicit container build or test commands, never for routine file edits or shell commands.
* **Lower idle footprint:** Sharbh runs ordinary agent sandboxes via OS primitives (`Seatbelt`, `Landlock`, `seccomp`) with zero `4GiB` VM overhead.
* **Unified audit trail:** Logs container image digests, command invocations, and exit codes in `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a `4GiB` virtual machine just to isolate local shell commands.
* Depending on `sudo`-managed `vde_vmnet` helpers for default developer workflows.
* Splitting runtime packaging across separate external Go binaries for core agent execution.

---

## Primary Sources

* [runfinch/finch Repository (Apache-2.0)](https://github.com/runfinch/finch)
* [Finch Official Website](https://www.runfinch.com)
* [Finch `networks.yaml` Configuration](https://github.com/runfinch/finch/blob/main/networks.yaml)
* [Finch Benchmarks](https://runfinch.github.io/finch/dev/bench/)

---

## Cross-References

* [Lima Dossier](../lima/README.md)
* [Colima Dossier](../colima/README.md)
* [Podman Dossier](../podman/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
