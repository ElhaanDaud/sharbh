# k3s / kind / Cilium / Tetragon / Prometheus

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF / **Apache-2.0**
* **Language / Stack:** Go / eBPF / metrics
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`**

---

## Core Concepts & Technical Mechanisms

This CNCF / `Apache-2.0` operational stack provides optional local-cluster development harnesses plus production eBPF security enforcement and metrics scraping:

* **`k3s` / `kind`:** Lightweight single-binary (`k3s`) and container-backed (`kind`) Kubernetes clusters used solely to integration-test `ade-cluster-bridge`, `Argo`/`Tekton` burst jobs, and one-way `kagent` CRD exports without cloud accounts.
* **`Cilium`:** eBPF-based Kubernetes CNI and network policy plane enforcing L3/L4/L7 cluster egress allowlists aligned with Sharbh's 3-tier OS egress lattice.
* **`Tetragon`:** eBPF kernel-level runtime security observability and enforcement detecting unexpected syscalls, binary execs, file writes, or egress attempts inside Linux cluster nodes.
* **`Prometheus`:** Standard metrics scraping and alerting server consuming OTLP/Prometheus-formatted counters exported by `ade-telemetry` / `ade-cluster-bridge` (including queue depth, worker RSS, and dropped-telemetry counters).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External **Go / Linux eBPF** cluster components; zero runtime dependencies inside Sharbh's desktop binaries.
* **Licensing & supply-chain posture:** CNCF / **`Apache-2.0`**.
* **Linux & privileged-kernel requirement:** `Cilium` and `Tetragon` require Linux kernels with eBPF capabilities (not available natively on macOS laptops).
* **Overkill for solo workstations:** Developers running single-machine Sharbh sessions rely on `ade-diag-top`, local `AdeSpanEvent` JSONL/OTLP sinks, and OS-native Landlock/seccomp or Seatbelt instead of running clusters.
* **Verdict rationale:** Optional local-cluster dev testing and production eBPF security/metrics plane.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides reproducible local K8s test beds (`k3s`/`kind`) for validating `ade-cluster-bridge` manifests offline.
* Adds defense-in-depth kernel-level eBPF egress enforcement (`Cilium`), syscall auditing (`Tetragon`), and standard alerting metrics (`Prometheus`) on Linux clusters.

### How Sharbh Outperforms or Uses It
* **Defense-in-depth alignment on cluster nodes:** Mirrors Sharbh's local `Airgap-Local` -> `LAN/VPN-Mesh` -> `Internet-Relay` egress lattice with `Cilium` NetworkPolicies and `Tetragon` tracing policies on burst clusters.
* **Zero cluster overhead locally:** Solo laptops observe worker health via built-in `ade diag top` (reporting per-PID RSS/PSS/swap/VRAM/FDs/dropped telemetry) and write redacted `AdeSpanEvent` traces locally — zero `k3s`, `Cilium`, or `Prometheus` required.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No local Kubernetes requirement for ADE core features:** Preserves zero-K8s-tax design end to end.
* **No raw prompt scraping into Prometheus labels:** Enforces redaction and prompt-capture-off-by-default before any telemetry leaves `ade-telemetry`.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
