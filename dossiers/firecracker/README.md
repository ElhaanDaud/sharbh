# Firecracker (`firecracker-microvm/firecracker`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [firecracker-microvm/firecracker](https://github.com/firecracker-microvm/firecracker) | [firecracker-microvm.github.io](https://firecracker-microvm.github.io)
* **Access & License:** Open-source, **Apache-2.0** (Linux Foundation / AWS)
* **Language / Stack:** **Rust** VMM + Linux **KVM** (`/dev/kvm`) + `jailer` (`chroot`/namespaces/`cgroups`) + `seccomp-bpf` + REST API over `UDS`
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `firecracker-microvm/firecracker` | SPDX `Apache-2.0` | release `v1.19.0` | stars `38,623` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `firecracker` VMM binary and `jailer` isolation launcher (`--api-sock`, `--seccomp-level`, `--config-file`). |
| **TUI** | None | Headless microVM monitor; controlled by host orchestrators. |
| **Desktop GUI** | None | No desktop UI; Linux server/host runtime only. |
| **IDE** | None | Execution sandbox substrate only. |
| **Web** | None | No browser UI; REST API binds strictly to local Unix domain sockets. |
| **Mobile** | None | Requires Linux KVM (`/dev/kvm`); unsupported on iOS/Android phones. |
| **Tablet** | None | Unsupported on iPadOS/Android tablets. |
| **TV** | None | Unsupported. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimalist device flags:** Exposes MMIO transport by default and optional `virtio-pci` (note `CVE-2026-5747` impact scope on `virtio-pci`).
* **Snapshot/restore endpoints:** REST API supports VM pausing, full memory/device snapshot export, and rapid clone restoration.
* **Host wrappers:** Powers AWS Lambda, AWS Fargate, Fly.io Machines, E2B, `microsandbox`, and containerd/Kata integrations.

---

## Core Concepts and Technical Mechanisms

* **Minimal Rust VMM (zero legacy devices):** Strips BIOS/UEFI, arbitrary PCI buses, USB, audio, and graphics emulated by QEMU. Exposes only five `virtio` devices: `virtio-net`, `virtio-block`, `virtio-vsock`, `virtio-balloon`, and `virtio-rng`.
* **Hardware virtualization via `/dev/kvm`:** Runs untrusted guest kernels and agent code inside full hardware-virtualized VT-x / AMD-V / ARMv8 boundaries with memory-safe Rust VMM emulation.
* **Companion `jailer` defense-in-depth:** Before boot, spawns the VMM inside `chroot`, isolated PID/net/mount/IPC namespaces, dropped UID/GID, and strict `cgroups` CPU/memory/I/O quotas.
* **`seccomp-bpf` syscall allowlist:** Installs strict thread-specific BPF filters immediately after initialization so any unexpected VMM syscall triggers immediate termination.
* **REST control plane over `UDS`:** Configures vCPUs, guest memory, rootfs block drives, `tap`/`vsock` networking, and `InstanceStart` over a local Unix domain socket.
* **Snapshot cloning:** Captures guest memory and device state to disk for sub-second ephemeral sandbox forks across parallel workers.

```mermaid
flowchart LR
    Orch["srx-sandbox Supervisor"] --> Uds["REST API (UDS)"]
    Uds --> Jail["jailer (chroot + ns + cgroups + uid drop)"]
    Jail --> Vmm["Firecracker VMM (Rust + seccomp-bpf)"]
    Vmm --> Kvm["Linux /dev/kvm"]
    Kvm --> Guest["Disposable Guest Kernel (virtio-vsock/blk/net)"]
```

---

## Release Notes and Feature Evolution

* **`v1.13.2` / `v1.14.1+` jailer fix:** Patched `CVE-2026-1386` (Medium) blocking symlink overwrites inside pre-created jailer directories.
* **`v1.14.4` / `v1.15.1+` `virtio-pci` fix:** Patched `CVE-2026-5747` (High OOB write discovered with Anthropic security research); default MMIO transport stayed unaffected.
* **`v1.19.0` (`pushed 2026-12-18`, `38,623` stars, `Apache-2.0`):** Preserves the `<125 ms` cold-boot target and `<5 MiB` VMM RSS overhead on Linux `/dev/kvm` hosts.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / API / Wrapper | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **VMM binary flags** | `firecracker --api-sock`, `--seccomp-level`, `--config-file` | Strict thread-specific `seccomp-bpf` allowlist | Invoked out-of-process by `srx-sandbox` |
| **Jailer wrapper** | `jailer` (`chroot`, namespaces, UID/GID drop, `cgroups`) | Isolates VMM process before boot | Private root dir, non-root owner |
| **REST UDS endpoints** | vCPU/RAM, block drives, `tap`/`vsock`, `InstanceStart`, pause, snapshot | Binds strictly to local Unix domain socket | `Tier1MicroVm` supervisor protocol |
| **Device surface** | 5 default `virtio-mmio` devices (`net`, `block`, `vsock`, `balloon`, `rng`) | Opt-in `virtio-pci` increases attack surface | Defaults to `virtio-mmio` only |
| **Host prerequisite** | Linux `/dev/kvm`, version floor `>= 1.15.1` (`1.19.0+`) | Unavailable natively on macOS/Windows | Falls back to `Tier2OsSandbox` |

---

## Developer Workflow Analysis

1. **Jailer setup:** Supervisor creates a private non-writable directory, launches `jailer` with dropped UID/GID, namespaces, and `cgroups`, and opens the local UDS REST socket.
2. **MicroVM configuration:** Supervisor attaches minimal kernel, rootfs block drive, and `virtio-vsock` device using default MMIO transport rather than `virtio-pci`.
3. **Fast boot or snapshot clone:** Supervisor sends `InstanceStart` (booting in `<125 ms`) or restores a saved memory/device snapshot for sub-second worker clones.
4. **Proxied agent execution and teardown:** Untrusted guest requests cross `virtio-vsock` into the host `Cedar` egress proxy (zero bearer tokens inside the guest), then the microVM terminates cleanly.

---

## Empirical Metrics and Benchmarks

* **Cold boot time:** Meets its `<125 ms` design target from `InstanceStart` API call to guest `/sbin/init` (frequently `<50 ms` on tuned hosts).
* **Memory RSS overhead:** `<5 MiB` VMM overhead per microVM for a reference configuration, enabling thousands of microVMs per host.
* **Adoption:** `38,623` GitHub stars (`firecracker-microvm/firecracker`, `v1.19.0`, pushed `2026-12-18`).
* **Mac/Windows availability:** `0` native KVM support on macOS or Windows without Linux VMs/WSL2 nested virtualization.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Gold-standard `Tier1MicroVm` hardware boundary on bare-metal/nested-virt Linux hosts. Combines KVM hardware isolation, minimal Rust VMM, `jailer`, and `seccomp-bpf`.
* **Disclosed CVEs (2026):**
  * **`CVE-2026-5747` (High, `virtio-pci` OOB write):** Disclosed in versions `1.13.0–1.14.3` and `1.15.0` (discovered with Anthropic security research). Privileged guest root modifying `virtio` queue registers post-activation triggered an out-of-bounds write crashing the VMM or risking host code execution. Patched in `1.14.4` / `1.15.1+` (legacy MMIO transport unaffected).
  * **`CVE-2026-1386` (Medium, jailer symlink):** Local host users with write access to pre-created jailer directories could overwrite host files via symlinks if `jailer` ran as root. Patched in `v1.13.2` / `v1.14.1+`.
* **Linux-only KVM requirement (pain point):** Cannot run natively on macOS developer laptops or standard Windows desktops without Apple Virtualization Framework / WSL2 adapters.
* **Snapshot memory-discard edge cases (pain point):** Complex shared-memory transitions during snapshot restore require strict patching and guest-kernel coordination.
* **External guest image plumbing (pain point):** Teams must build, patch, and distribute minimal Linux kernels and rootfs images separately from their Rust Cargo binary.

---

## Architectural Trade-offs and Limitations

* **Strict Linux `/dev/kvm` dependency:** Leaves macOS and Windows desktop hosts needing separate platform backends (`Apple Virtualization` / `WHP` / `Tier2OsSandbox`).
* **Opt-in `virtio-pci` risk lesson:** Expanding device surface beyond minimal MMIO increases attack surface (`CVE-2026-5747`).
* **Guest rootfs operations overhead:** Managing kernels, initramfs, `tap` networking, and overlay block devices adds operational complexity for solo developers.
* **No policy engine:** Enforces *isolation* only — requires an external policy layer (`Cedar`) and egress proxy to govern *what* code/network calls an agent may perform.

---

## How Sharbh Surpasses or Uses This

### What Makes Firecracker Effective Today

* Sub-125 ms boot and `<5 MiB` VMM RSS overhead set the benchmark for disposable multi-tenant compute isolation.
* Minimalist Rust VMM + `jailer` + `seccomp-bpf` provides the strongest practical open-source Linux microVM boundary.

### How Sharbh Outperforms or Uses It

* **Optional `Tier1MicroVm` `Interop` backend (`srx-sandbox`):** Invoked out of process strictly on Linux hosts with `/dev/kvm` — never linked into `srxd --no-default-features` (`ADR-0003`, `FF-021`). Defaults to `virtio-mmio` over `virtio-pci` and enforces `>= 1.15.1` (`1.19.0+`) version checks.
* **3-OS unified fallback ladder:** Pairs Firecracker (`Tier1MicroVm` on Linux KVM) with `Tier2OsSandbox` (`Landlock` + `seccompiler` / `bwrap` on Linux, `Seatbelt` on macOS, Job Objects/`AppContainer` on Windows) so developers always get zero-config isolation.
* **Adds `Cedar` + host egress proxy:** Governs every guest request across `virtio-vsock` through `AgentPolicyGate` so bearer tokens never enter the guest VM. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking heavy VMM code into the core `<50 MB` `srxd` daemon.
* Enabling opt-in `virtio-pci` unnecessarily when MMIO satisfies `vsock`/block/net needs.
* Running unpatched `jailer` directories writable by untrusted local users (`CVE-2026-1386`).

---

## Primary Sources

* [Firecracker GitHub Repository](https://github.com/firecracker-microvm/firecracker)
* [Firecracker Official Documentation](https://firecracker-microvm.github.io)
* [Firecracker Security Advisories](https://github.com/firecracker-microvm/firecracker/security/advisories)
* [NVD — CVE-2026-5747](https://nvd.nist.gov/vuln/detail/CVE-2026-5747)

---

## Cross-References

* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Cedar Policy Dossier](../cedar-policy/README.md)
* [Microsandbox Dossier](../microsandbox/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
