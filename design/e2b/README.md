# E2B

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [e2b-dev/runtime](https://github.com/e2b-dev/runtime)
* **Access & License:** Open-source, **Apache-2.0** (`e2b-dev/runtime`, control plane, SDKs, in-VM agent, dashboard); managed E2B Cloud and E2B Embed commercial offerings available
* **Language / Stack:** **Go** runtime/control plane, AWS **Firecracker** microVMs, object-storage snapshot backend, Linux `userfaultfd` + CoW rootfs overlay, `nftables` egress firewall with SNI/Host inspection; Python/JS SDKs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **E2B** (`e2b-dev/runtime`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `e2b-dev/runtime` | SPDX `Apache-2.0` | release `2026.30` | stars `1,966` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages microVM template builds and self-hosted cluster operations. |
| **TUI** | None | Headless cloud/server sandbox platform only. |
| **Desktop GUI** | None | No local desktop IDE or terminal app ships. |
| **IDE** | Indirect | Invoked by coding agents via Python and JavaScript SDKs. |
| **Web** | Companion | Ships an `Apache-2.0` management dashboard alongside E2B Cloud. |
| **Mobile** | None | Unsupported. |
| **Tablet** | None | Unsupported. |
| **TV** | None | Unsupported. |

### Hidden Flags, Environment Variables, and Wrappers

* **Lazy snapshot paging:** Uses Linux `userfaultfd` + CoW rootfs overlays backed by object storage to restore microVMs in `~150 ms`.
* **Egress inspection:** Separates control/data planes with `nftables` firewall rules plus TLS SNI and HTTP `Host` header checks.
* **Self-hostable runtime:** Open-sourced the Go control plane, Firecracker runtime, in-VM agent, SDKs, and dashboard under `Apache-2.0`.

---

## Core Concepts and Technical Mechanisms

E2B provides fast cloud microVM sandboxes built specifically for autonomous AI code execution and stateful agent sessions.

* **Sub-second lazy snapshot restore (`~150 ms`):** Boots Firecracker microVMs from memory and disk template snapshots in object storage via `userfaultfd` lazy paging and CoW rootfs overlays.
* **Pause, resume, and live forking:** Diffs dirty guest memory pages and disk blocks back to object storage to suspend, resume, or fork active sandboxes in place.
* **SNI / Host egress firewall (`nftables`):** Decouples control and data planes while filtering outbound traffic using `nftables` paired with TLS SNI and HTTP `Host` header checks.

```mermaid
flowchart LR
    Sdk["Python / JS SDK (pause / resume / fork)"] --> Ctrl["E2B Go Control Plane (Apache-2.0)"]
    Ctrl --> Vm["Firecracker MicroVM (/dev/kvm)"]
    Obj["Object Storage Snapshots (userfaultfd)"] --> Vm
    Vm --> Fw["nftables Egress (TLS SNI / Host)"]
```

---

## Release Notes and Feature Evolution

* **`2026.30` (`pushed 2026-12-20`, `1,966` stars, `Apache-2.0`):** Active open-source release covering `e2b-dev/runtime`, Go control plane, Firecracker microVMs, in-VM agent, dashboard, and Python/JS SDKs alongside managed E2B Cloud and E2B Embed.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mechanism / API | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Template snapshots** | Memory + disk snapshots in object storage | Restores Firecracker microVMs via `userfaultfd` (`~150 ms`) | CoW worktrees + warm microVM snapshots |
| **Egress firewall** | `nftables` + TLS SNI / HTTP `Host` | Filters outbound guest traffic cleanly | `srx-proxy` + `Cedar` egress allowlists |
| **SDK lifecycle** | Python / JS SDK `pause`, `resume`, live fork | Branches parallel agent attempts from live VM state | `HolisticCheckpoint` + `srx-vcs` fork |
| **Host prerequisite** | Linux `/dev/kvm`, `nftables`, object store | Requires Linux server (no native macOS host) | Optional remote `SandboxProvider` |

---

## Developer Workflow Analysis

1. **Template build:** Platform builds a reusable Firecracker memory and disk template stored in object storage.
2. **Sub-second resume:** Agent SDK resumes a sandbox in `~150 ms` using `userfaultfd` lazy paging and a CoW rootfs overlay.
3. **Filtered execution:** Untrusted code runs inside the microVM while `nftables` enforces TLS SNI and HTTP `Host` egress rules.
4. **Pause or fork:** SDK persists dirty pages back to object storage or forks the live sandbox for parallel agent experiments.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `1,966` GitHub stars (`e2b-dev/runtime`, release `2026.30`, pushed `2026-12-20`).
* **Snapshot restore latency:** Advertises `~150 ms` Firecracker lazy snapshot restore via `userfaultfd`; exact Sharbh CI comparison remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Isolation boundary:** Combines hardware KVM microVMs with `nftables` SNI/Host egress filtering.
* **Cloud offload boundary (pain point):** Managed E2B Cloud moves repository state off local laptops unless self-hosted on Linux infrastructure.
* **Server footprint (pain point):** Requires `/dev/kvm`, `nftables`, Go control plane, and object storage — mismatched to a solo laptop binary.

---

## Architectural Trade-offs and Limitations

* **Linux/KVM server footprint:** Requires Linux hosts with `/dev/kvm`, `nftables`, object storage, and a multi-service Go control plane — mismatched to a single local desktop binary.
* **No native macOS host support:** Cannot run locally on macOS without a nested Linux VM.
* **Networked cloud offload cost/privacy:** Sending repository state to managed E2B Cloud crosses the local-first boundary unless self-hosted on user-controlled Linux infrastructure.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Fully `Apache-2.0` runtime/control plane delivering `~150 ms` Firecracker snapshot restore and live sandbox forking.
* Shows practical `nftables` + SNI/Host inspection egress filtering for microVMs.

### How Sharbh Outperforms or Uses It
* **Optional remote `Interop` backend:** Sharbh bridges E2B via its `Apache-2.0` API/SDK behind `SandboxProvider` for users who explicitly opt into cloud or self-hosted Linux microVM offloading — never bundling its Go control plane into `srxd`.
* **Local-first egress and CoW parity:** Sharbh implements the SNI/Host egress allowlist and credential-injecting proxy concept natively inside `srx-sandbox` for both local Tier 1 (`Firecracker` / `apple/containerization`) and Tier 2 (`Landlock` + `bwrap`) backends, and achieves fast local branching via APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`) without object storage.

### Structural Weaknesses Sharbh Refuses to Inherit
* Deploying Go orchestrators, object storage, and `userfaultfd` snapshot servers just to isolate a solo developer laptop.
* Moving source code to remote microVM clouds by default when local Tier 1/2 sandboxes cover daily development.

---

## Primary Sources

* [e2b-dev/runtime GitHub Repository](https://github.com/e2b-dev/runtime)
* [E2B Official Documentation](https://e2b.dev/docs)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
