# Scion

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/GoogleCloudPlatform/scion` (`2,237` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** orchestration testbed running agents in parallel isolated containers with normalized telemetry
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GoogleCloudPlatform/scion` | SPDX `Apache-2.0` | release `v0.4.0` | stars `2,237` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches and monitors parallel containerized agent runs. |
| **TUI** | None | No interactive terminal multiplexer UI. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Telemetry and run inspection via external cloud/dashboard integrations. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Parallel container isolation:** Runs each agent instance inside a dedicated isolated container.
* **Dynamic coordination:** Adjusts agent fan-out and collaboration topologies at runtime across parallel runs.
* **Normalized telemetry schema:** Emits uniform event records across heterogeneous agent implementations for comparison and debugging.
* **Evaluation testbed design:** Focuses on reproducible multi-agent container experiments rather than daily IDE editing.

---

## Architectural Trade-offs and Limitations

* **Container daemon dependency:** Relies on container infrastructure rather than lightweight OS-native `Landlock`/`AppContainer` sandboxes.
* **Testbed scope:** Does not provide a code editor, GPU terminal, diff review, or local-first collaboration UI.
* **Go runtime separate from ADE kernel:** Adds an extra runtime if used as the primary local orchestrator.
* **No `Cedar` taint gate:** Container isolation does not replace action-scoped `Cedar` taint tracking or `ScopedReverseProxy` secret injection.

---

## How Sharbh Surpasses or Uses This

### What Makes Scion Effective Today

* Official Google Cloud Platform (`Apache-2.0`) testbed with `2,237` stars.
* Normalizes telemetry across parallel containerized agents cleanly.
* Supports dynamic multi-agent coordination experiments in isolated runtimes.

### How Sharbh Uses It as `Interop`

* **Optional remote benchmark target:** Sharbh can target `Scion` environments via `srx-remote` for cloud container fleet experiments.
* **Native local isolation:** `srxd`, `srx-sandbox`, and `srx-cluster` provide zero-Docker local OS/microVM isolation plus optional Kubernetes job execution.
* **Open `OTLP` telemetry:** `srx-telemetry` emits standard `OTLP` spans without requiring a separate testbed runtime.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring local container daemons for everyday single-developer worktree tasks.
* Separating telemetry evaluation from cryptographic audit and proof chains.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Scion.

---

## Cross-References

* [cloud-sandboxes Cluster Dossier](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
