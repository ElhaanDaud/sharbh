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

## Core Concepts & Technical Mechanisms

E2B provides fast cloud microVM sandboxes built specifically for autonomous AI code execution and stateful agent sessions.

* **Sub-Second Lazy Snapshot Restore (~150 ms):** Boots Firecracker microVMs from pre-built memory + disk template snapshots stored in object storage using Linux `userfaultfd` lazy paging and copy-on-write rootfs overlays, avoiding cold-boot delays.
* **Pause / Resume & Live Forking:** Diffs dirty guest memory pages and disk blocks back to object storage for suspend/resume, and forks active sandboxes in place to branch parallel agent attempts.
* **SNI / Host Egress Firewall (`nftables`):** Decouples control and data planes while filtering outbound microVM traffic using `nftables` paired with TLS SNI and HTTP `Host` header inspection.

---

## Architectural Trade-offs & Limitations

* **Linux/KVM server footprint:** Requires Linux hosts with `/dev/kvm`, `nftables`, object storage, and a multi-service Go control plane—mismatched to a single local desktop binary.
* **No native macOS host support:** Cannot run locally on macOS without a nested Linux VM.
* **Networked cloud offload cost/privacy:** Sending repository state to managed E2B Cloud crosses the local-first boundary unless self-hosted on user-controlled Linux infrastructure.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Fully `Apache-2.0` runtime/control plane delivering ~150 ms Firecracker snapshot restore and live sandbox forking.
* Demonstrates practical `nftables` + SNI/Host inspection egress filtering for microVMs.

### How Sharbh Outperforms or Uses It
* **Optional remote `Interop` backend:** Sharbh bridges E2B via its `Apache-2.0` API/SDK behind `SandboxProvider` for users who explicitly opt into cloud or self-hosted Linux microVM offloading—never bundling its Go control plane into `srxd`.
* **Local-first egress & CoW parity:** Sharbh implements the SNI/Host egress allowlist and credential-injecting proxy concept natively inside `srx-sandbox` for both local Tier 1 (`Firecracker` / `apple/containerization`) and Tier 2 (`Landlock` + `bwrap`) backends, and achieves fast local branching via APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`) without object storage.

### Structural Weaknesses Sharbh Refuses to Inherit
* Deploying Go orchestrators, object storage, and `userfaultfd` snapshot servers just to isolate a solo developer laptop.
* Moving source code to remote microVM clouds by default when local Tier 1/2 sandboxes cover daily development.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
