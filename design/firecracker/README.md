# Firecracker

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **Apache-2.0** (`firecracker-microvm/firecracker`)
* **Language / Stack:** **Rust** VMM + companion `jailer` process; requires **Linux KVM** (`/dev/kvm` or AWS Nitro)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Firecracker** (`firecracker-microvm/firecracker`)

---

## Core Concepts & Technical Mechanisms

Firecracker is AWS's memory-safe Rust Virtual Machine Monitor (VMM) purpose-built for lightweight, multi-tenant hardware-virtualized microVMs.

* **Hardware Virtualization & Minimal Device Model:** Boots a dedicated guest Linux kernel over `/dev/kvm` with a stripped-down virtio device surface (`virtio-net`, `virtio-block`, `virtio-vsock`, `virtio-balloon`), eliminating legacy BIOS/PCI emulation attack surface.
* **Companion `jailer` Isolation:** Wraps each VMM process in chroot, Linux namespaces, cgroups, dropped privileges, and `seccomp` BPF filters before launching guest code.
* **Snapshot / Restore & Sub-Second Boot:** Supports microVM memory and disk snapshots enabling rapid restore of pre-warmed agent environments.

---

## Architectural Trade-offs & Limitations

* **No native macOS support:** Depends strictly on Linux KVM (`/dev/kvm`); upstream maintainers explicitly consider macOS (`Hypervisor.framework` / `Virtualization.framework`) out of scope. Local macOS use would require nested virtualization inside a Linux VM (Lima/UTM/VMware), adding memory and latency overhead.
* **Host privileges & image lifecycle:** Requires `/dev/kvm` access plus ongoing guest Linux kernel and rootfs image CVE patching, storage allocation, and TAP/bridge networking setup.
* **Not suitable for in-daemon linking:** Embedding VMM orchestration directly into a `<50 MB` idle control daemon bloats attack surface and lifecycle coupling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides true hardware-virtualized guest kernel isolation in memory-safe `Apache-2.0` Rust—closing the shared-kernel exploit gap present in Landlock/`bwrap`.
* Snapshot/restore primitives allow fast startup of clean, reproducible sandbox environments.
* Minimal device surface and `jailer` process model set a strong baseline for untrusted code execution.

### How Sharbh Outperforms or Uses It
* **Optional Tier 1 Linux microVM `Interop`:** Sharbh never links Firecracker inside `ade-daemon`. Instead, `ade-sandbox` implements the `SandboxProvider` trait to launch the external `firecracker` + `jailer` binaries out-of-process on Linux hosts with `/dev/kvm`, pairing it with `apple/containerization` on macOS 26+ Apple Silicon.
* **Unified `SandboxProvider` capability contract:** Exposes explicit `{target_os_arch: "linux-*", supports_suspend_resume: true, egress_enforcement: Strict, fs_mode, max_latency_class}` descriptors so `ade-kernel` picks Tier 1 microVMs for `Dark Factory` / untrusted-repo tasks and fast Tier 2 `Landlock` + `seccompiler` for routine low-latency local checks.
* **Host-side credential injection & `Airgap-Local` networking:** Replaces direct outbound guest routes with a host-side SNI/Host egress proxy and credential injector over `virtio-vsock`/TAP, keeping SSH and LLM keys outside the guest kernel and RAM snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring `/dev/kvm`, root TAP networking, or guest-kernel images for solo laptop Tier 2 workflows where KVM is unavailable.
* Treating Firecracker as a cross-platform runtime despite Linux-only upstream scope.
* Storing long-lived bearer secrets inside snapshotable guest VM memory or disk images.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
