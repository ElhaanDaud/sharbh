# Vagrant

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [hashicorp/vagrant](https://github.com/hashicorp/vagrant) *(`www.vagrantup.com`)*
* **Access & License:** Open-source, **MIT** *(`LICENSE` Copyright IBM Corp. 2026; `vagrant.gemspec` `s.license = 'MIT'`)*
* **Language / Stack:** **Ruby** (`>= 3.3, < 4.1`) virtualized development environment CLI (`bin/`, `contrib/`, `ext/`, `keys/`, `lib/`, `plugins/`, `tasks/`, `templates/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Vagrant** (`hashicorp/vagrant`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/vagrant` | SPDX `MIT` | release `v2.4.9` | stars `27,250` | pushed `2026-12-14` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vagrant` Ruby CLI (`bin/`) for `init`, `up`, `ssh`, `halt`, `reload`, `provision`, `destroy`, and `box`. |
| **TUI** | None | Streaming stdout provisioning logs only. |
| **Desktop GUI** | None | Headless CLI driving external hypervisor UIs (`VirtualBox`, `VMware`, `Hyper-V`). |
| **IDE** | None | No official IDE client; `Vagrantfile` is plain Ruby DSL. |
| **Web** | None | No built-in web UI in core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified `MIT` license status (`LICENSE`, `vagrant.gemspec`):** Despite HashiCorp moving Terraform, Vault, Consul, Nomad, and Packer to `BSL-1.1`, live repository inspection verifies `hashicorp/vagrant` carries **`MIT`** (Copyright IBM Corp. `2026`).
* **Release cadence note:** Latest GA tag is `v2.4.9` (`2025-08-21`); GitHub publishes prerelease dev builds (`2.4.10.dev+000834-2757db88` through `2026-06-01`, repository pushed `2026-12-14`).
* **Default telemetry dependency (`vagrant.gemspec`):** Pulls `hashicorp-checkpoint` (`~> 0.1.5`), a version-check telemetry pattern that Sharbh excludes.
* **No Ruby runtime in Sharbh:** Sharbh never embeds Ruby or hypervisor plugins inside `srxd`.

---

## Core Concepts and Technical Mechanisms

* **Declarative Ruby `Vagrantfile` DSL (`lib/`):** Executes arbitrary Ruby code to define VMs, synced folders, networking, and provisioner chains.
* **Provider plugin architecture (`plugins/`):** Abstracts hypervisors (`VirtualBox`, `VMware`, `Hyper-V`, `Libvirt`, and `Docker`) behind Ruby plugin interfaces.
* **Base box distribution (`vagrant box`):** Downloads and caches prebuilt VM disk images with versioned metadata before cloning per project.
* **Provisioner hooks:** Runs shell, configuration management, or script provisioners automatically on first boot or `vagrant provision`.
* **Embedded Ruby runtime dependencies (`vagrant.gemspec`):** Requires Ruby `>= 3.3, < 4.1` and depends on `base64`, `bcrypt_pbkdf`, `childprocess`, `cgi`, `csv`, `ed25519`, `erubi`, and `hashicorp-checkpoint`.
* **Insecure bootstrap key pattern (`keys/`):** Historically ships well-known default SSH keys used only during initial boot and replaced with generated keys on `vagrant up`.
* **Synced folder mount model:** Bridges host project directories into guest VMs over VirtualBox shared folders, NFS, SMB, or rsync.
* **Version-check telemetry (`hashicorp-checkpoint`):** Calls HashiCorp checkpoint endpoints unless operators disable checkpoint checks explicitly.
* **Slower GA release pace (`v2.4.9`):** Long gap between `v2.4.9` (`2025-08-21`) and `2.4.10.dev` builds signals mature maintenance compared to active microVM stacks.
* **Why Sharbh uses it as Interop:** Sharbh isolates local developer sessions inside fast pure-Rust `srx-sandbox` (`Landlock`, `seccomp`, microVMs, `srxd`, `srx-policy`, `ADR-0008`), invoking external `vagrant` (`MIT`) strictly as optional legacy `Interop` for brownfield `Vagrantfile` repos.

```mermaid
flowchart LR
    Repo["Brownfield Vagrantfile (Ruby DSL)"] --> Gate["Sharbh srx-policy (No Untrusted Ruby Eval)"]
    Gate -.->|"Optional Legacy VM Interop"| Vag["Vagrant v2.4.9 (MIT, Ruby >=3.3)"]
    Sbx["Sharbh srx-sandbox (Default Native Rust)"] --> Fast["Landlock / seccomp / microVM"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.9` (`2025-08-21`, `27,251` stars, `4,418` forks, `MIT`):** Latest stable GA release (`CHANGELOG.md` linked in release notes); earlier `2.4.x` tags include `v2.4.8`, `v2.4.7`, `v2.4.6`, and `v2.4.5`.
* **Prerelease dev snapshots (`2026-03-18` to `2026-06-01`, pushed `2026-12-14`):** `2.4.10.dev+000759-0b7d460a`, `2.4.10.dev+000781-f9e2630d`, and `2.4.10.dev+000834-2757db88`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`vagrant.gemspec`):** `name: vagrant`, `license: 'MIT'`, `required_ruby_version: >= 3.3, < 4.1`, `dependencies: bcrypt_pbkdf, childprocess, ed25519, erubi, hashicorp-checkpoint`.
* **Repository layout:** `.ci/`, `bin/`, `contrib/`, `docs/`, `ext/`, `keys/`, `lib/`, `plugins/`, `scripts/`, `tasks/`, `templates/`, `test/`.
* **Configuration surface:** Per-repo `Vagrantfile` (executable Ruby) plus user-home `~/.vagrant.d/` boxes, plugins, and keys.
* **Keybindings:** None (CLI-only workflow).

---

## Developer Workflow Analysis

1. **Default to native `srx-sandbox`:** Run modern repositories inside lightweight pure-Rust `Landlock`/`seccomp` or microVM sandboxes rather than booting full hypervisor VMs.
2. **Treat `Vagrantfile` as untrusted code:** Never evaluate third-party `Vagrantfile` Ruby outside explicit human approval (`srx-policy`).
3. **Disable checkpoint pings when air-gapped:** Keep outbound telemetry opt-in only inside `srxd` and disable `hashicorp-checkpoint` in isolated environments.
4. **Rotate legacy default keys:** Verify Vagrant replaces initial `keys/` SSH credentials cleanly during VM provisioning.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `27,251` stars and `4,418` forks on `hashicorp/vagrant` (`MIT`), release `v2.4.9`.
* **VM boot latency, Ruby startup time, and hypervisor RAM:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Executable Ruby config risk:** Opening or running an untrusted repository `Vagrantfile` executes arbitrary Ruby on the host workstation with the developer's privileges.
* **Telemetry dependency (`hashicorp-checkpoint`):** Ships checkpoint version-check code that violates strict air-gap defaults unless disabled.
* **Bootstrap SSH key pattern (`keys/`):** Misconfigured boxes or custom templates that keep the insecure default key expose VM SSH access.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; consult vendor advisories and `CHANGELOG.md`.
* **User pain points:** Slow GA cadence since `v2.4.9` (`2025-08-21`); heavy VM boot times and host hypervisor conflicts (macOS Apple Silicon, VirtualBox/VMware licensing); Ruby plugin dependency breakage.

---

## Architectural Trade-offs and Limitations

* **Full VM fidelity vs. microVM / OCI speed:** Vagrant handles full legacy OS VMs cleanly, yet consumes gigabytes of RAM and minutes of boot time compared to `Lima`, `Colima`, `Firecracker`, or native `srx-sandbox`.
* **Turing-complete Ruby DSL vs. declarative config:** Using Ruby enables expressive configs, but prevents safe untrusted static parsing before execution.
* **Legacy maintenance footprint:** Keeping Ruby `>= 3.3` and hypervisor drivers out of Sharbh protects workstation simplicity and startup latency.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Iconic developer VM brand (`27,251` stars, `4,418` forks) carrying a verified **`MIT`** license (`LICENSE`). | Slow GA release cadence (`v2.4.9` in August `2025`), heavy Ruby runtime, and `hashicorp-checkpoint` dependency. |
| Broad multi-hypervisor plugin model (`VirtualBox`, `VMware`, `Hyper-V`, `Libvirt`, `Docker`). | Executable Ruby `Vagrantfile` configs prevent safe untrusted parsing; slow VM boot vs. microVMs. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `MIT` legacy `Interop` lane for brownfield VM repositories inside Sharbh. | [Lima](../lima/README.md) (`Apache-2.0`), [Colima](../colima/README.md) (`MIT`), `Firecracker`, and DevContainers replace Vagrant on modern stacks. |
| Apple Silicon native virtualization makes legacy x86 VirtualBox workflows obsolete. | Slower GA updates erode contributor and plugin ecosystem momentum. |

* **Strategic takeaway:** Keep Vagrant strictly optional legacy `MIT` `Interop` for brownfield `Vagrantfile` repos, while defaulting modern isolation to pure-Rust `srx-sandbox`.

---

## Competitive Positioning and TCO

| Dimension | Vagrant (`v2.4.9`) | Lima (`Apache-2.0`) | Sharbh `srx-sandbox` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `MIT` (IBM Corp. `2026`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Ruby `>= 3.3` + hypervisor | Go + `VZ`/`QEMU` | In-process `Landlock`/`seccomp`/microVM |
| Pricing / cost | `$0` OSS (+ hypervisor fees) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (GB-scale VMs) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Needs local boxes + checkpoint off | Local images supported | Fail-closed local-first default |
| Extensibility | Ruby plugins + `Vagrantfile` | YAML templates | `SandboxProvider` traits + `srx-policy` |

* **Operational TCO:** Avoids bundling Ruby or gigabyte VM orchestration into Sharbh while preserving brownfield compatibility for legacy teams.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legacy ops / systems engineer:** Wants reproducible brownfield OS VMs (`Vagrantfile`) without forcing immediate container rewrites.
* **Security engineer:** Wants human gates before executing Ruby `Vagrantfile` code and zero default phone-home telemetry.
* **Modern app developer:** Wants sub-second local isolation (`srx-sandbox`) rather than multi-minute hypervisor boots.
* **Switching costs:** Low for containerizable apps moving to `Lima`/`Colima`/`Podman`; high for OS-kernel or multi-VM network labs encoded in bespoke Ruby `Vagrantfile` plugins.

---

## STRIDE Threat Model

| Category | Risk in Vagrant (`v2.4.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Altered downloaded base box image | Verify box checksums and pin versions |
| **Tampering** | Untrusted `Vagrantfile` runs arbitrary Ruby | Human approval gate in `srx-policy` before `vagrant up` |
| **Repudiation** | Ad-hoc VM provisioning unlogged | Record invocations in `srxd` audit receipts |
| **Information Disclosure** | `hashicorp-checkpoint` phone-home ping | Keep air-gap default; disable checkpoint env |
| **Denial of Service** | Heavy VM consumes host RAM/disk | Prefer `srx-sandbox` or bounded microVMs |
| **Elevation of Privilege** | Default insecure SSH key retained (`keys/`) | Confirm key replacement and restrict forwarded mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted `Vagrantfile` executes host code | Critical | Medium | Full host user account | `srx-policy` exec gate | Require manual review before `up` |
| Insecure default SSH key left active | High | Low | Guest VM SSH compromise | Post-boot key check | Replace key immediately |
| Hypervisor/macOS upgrade breaks VM boot | Medium | High | Dev environment outage | Preflight doctor check | Migrate repo to `Lima`/`Colima` |
| Unwanted checkpoint telemetry egress | Low | Medium | Air-gap policy breach | Network egress guard | Disable checkpoint env variable |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Legacy infrastructure teams, educators, and systems engineers running reproducible multi-VM labs across VirtualBox, VMware, and Libvirt. |
| **Positioning & Messaging** | Markets easy-to-build, distributable virtualized development environments (`www.vagrantup.com`, `v2.4.9`) under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/vagrant` (`27,251` stars), HashiCorp package taps, RubyGems, and Vagrant Cloud/HCP boxes. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS CLI (`$0`); downstream hypervisor and HCP Vagrant Registry monetization is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Historical grassroots developer pull (`27,251` stars) sustaining brownfield VM maintenance and training labs. |
| **Ecosystem, Partnerships & Moats** | Massive legacy `Vagrantfile` footprint and multi-hypervisor plugin history. |
| **Retention, Expansion & Risks** | Brownfield inertia keeps users; modern container/microVM stacks (`Lima`, `Colima`, DevContainers) displace greenfield adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external `vagrant` (`MIT`) strictly for brownfield `Vagrantfile` repos without bundling Ruby or hypervisors.
* **Zero-lock-in land-and-expand path:** Default modern projects to fast pure-Rust `srx-sandbox`, offering smooth exits from heavy hypervisor VMs.
* **Boundary messaging:** Gate Ruby `Vagrantfile` execution behind human approval, block checkpoint telemetry when air-gapped, and verify SSH key rotation (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Vagrant Effective Today

* Remains the best-known `MIT` `Vagrantfile` VM environment tool (`27,251` stars, `4,418` forks) supporting multi-hypervisor legacy labs.

### 2. How Sharbh Outperforms or Uses It

* **Sub-second native confinement:** Defaults daily isolation to pure-Rust `srx-sandbox` (`Landlock`/`seccomp`/microVM) rather than multi-GB VMs.
* **Optional legacy `MIT` `Interop`:** Permits explicit human-gated calls to external `vagrant` for existing `Vagrantfile` repos.
* **Zero Ruby or telemetry bloat:** Keeps Ruby `>= 3.3` and `hashicorp-checkpoint` completely outside `srxd` (`srx-policy`, `ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing Turing-complete Ruby code as a repository configuration format.
* Default outbound version-check telemetry inside CLI startup (`hashicorp-checkpoint`).
* Slow GA maintenance cycles and multi-gigabyte VM footprints for routine local commands.

---

## Primary Sources

* [hashicorp/vagrant Repository (MIT)](https://github.com/hashicorp/vagrant)
* [Vagrant `LICENSE` (MIT, Copyright IBM Corp. 2026)](https://github.com/hashicorp/vagrant/blob/main/LICENSE)
* [Vagrant `vagrant.gemspec`](https://github.com/hashicorp/vagrant/blob/main/vagrant.gemspec)
* [Vagrant `v2.4.9` Release Notes](https://github.com/hashicorp/vagrant/releases/tag/v2.4.9)
* [Vagrant Official Website](https://www.vagrantup.com)

---

## Cross-References

* [Lima Dossier](../lima/README.md)
* [Colima Dossier](../colima/README.md)
* [Podman Dossier](../podman/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
