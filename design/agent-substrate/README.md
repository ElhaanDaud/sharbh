# Agent Substrate

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0** (Google / gVisor)
* **Language / Stack:** Cluster runtime (gVisor / microVMs)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Agent Substrate`**

---

## Core Concepts & Technical Mechanisms

Agent Substrate is a CNCF Sandbox (`Apache-2.0`, Google / gVisor lineage) high-density cluster sandboxing runtime engineered specifically for autonomous AI agent workloads:

* **Suspend-to-storage & `<500 ms` resume:** Snapshots idle agent sandbox memory and execution state to storage so clusters can pack far more dormant agents per node, resuming them in **`<500 ms`** when a webhook, review comment, or scheduled task wakes them up.
* **Stronger kernel isolation:** Runs workloads inside `gVisor` user-space kernels or microVM backends rather than plain shared-kernel Linux containers.
* **K8s-scale capability target:** Maps naturally onto Sharbh's `SandboxProvider` trait with **`supports_suspend_resume = true`**.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Cluster-scale runtime requiring Kubernetes + `gVisor`/microVM infrastructure — invoked strictly across **`ade-cluster-bridge`**, never embedded into `ade-daemon`.
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox).
* **Not suitable for solo laptops:** Requires cluster scheduling, persistent snapshot storage backends, and `gVisor`/microVM host support; solo Mac/Linux laptops use local `SandboxProvider` tiers (Tier 1 `apple/containerization` on macOS 26+ Apple Silicon / microVM on Linux, or Tier 2 Landlock/seccomp / Seatbelt).
* **Snapshot secret/taint hygiene:** Suspended sandbox memory images can capture sensitive transient tokens or tainted files if long-lived credentials live inside the guest environment.
* **Verdict rationale:** Optional K8s-scale `SandboxProvider` target (`supports_suspend_resume = true`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves cluster density economics for fleets of mostly-idle coding and review agents by suspending state cleanly and resuming in `<500 ms`.
* Builds on CNCF `Apache-2.0` isolation primitives (`gVisor` / microVMs) rather than proprietary cloud sandbox SaaS.

### How Sharbh Outperforms or Uses It
* **Explicit `SandboxProvider` capability descriptor:** Sharbh models every sandbox backend with `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}`. Agent Substrate plugs in optionally via `ade-cluster-bridge` declaring `supports_suspend_resume = true` — keeping laptop and cluster execution behind one trait with zero K8s tax locally.
* **Zero plaintext secrets inside snapshots:** Sharbh never places long-lived bearer secrets inside child agent environments or `/proc/<pid>/environ`; host-side credential-injecting egress proxies insert auth headers only for pinned `(scheme, host, path_prefix)` allowlists, keeping suspended sandbox snapshots safer.
* **Consistent policy & oracle isolation:** Applies the same `Cedar` policy schemas, `egress_tier` rules, and separate `ade-oracle` namespace boundaries whether an agent runs locally or resumes inside Agent Substrate.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No mandatory cluster sandbox for local editing:** Local Tier 1/Tier 2 `SandboxProvider` backends work offline with zero Kubernetes cluster.
* **No opaque proprietary sandbox lock-in:** Targets open CNCF `Apache-2.0` interfaces through `ade-cluster-bridge`.
* **No credential leakage in hibernated state:** Keeps credentials outside guest memory images.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
