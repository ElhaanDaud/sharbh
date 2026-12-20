# Centaur

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/paradigmxyz/centaur` (`1,498` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** (verified via GitHub `/license` API; flagged `NOASSERTION` by classifier)
* **Language / Stack:** **Rust** multiplayer self-hosted agent runtime with Slack-native conversations, Kubernetes sandboxes, and durable workflows
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `paradigmxyz/centaur` | SPDX `NOASSERTION` | release `v2026.12.18` | stars `1,498` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages self-hosted deployment and workflow configuration. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native GPU desktop client. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Slack-native interaction model plus self-hosted web administration. |
| **Mobile** | Partial | Indirect mobile access through Slack client apps. |
| **Tablet** | Partial | Indirect tablet access through Slack client apps. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust durable workflows:** Implements multiplayer agent execution and durable state persistence in Rust under `Apache-2.0 OR MIT`.
* **Kubernetes sandboxes:** Isolates agent runs inside Kubernetes pods for team-scale workloads.
* **Slack-native conversations:** Treats Slack threads as the shared multiplayer interface for triggering and steering agents.
* **Shared team tools:** Exposes common tool definitions across team members operating inside one self-hosted instance.

---

## Architectural Trade-offs and Limitations

* **Kubernetes-first baseline:** Requires a Kubernetes cluster for sandboxed execution instead of local zero-Docker `Landlock`/`AppContainer` or `Tier1MicroVm`.
* **Slack UI dependency:** Relies on a proprietary SaaS chat product instead of first-party local-first collaboration (`srx-collab`).
* **No local IDE or GPU terminal:** Lacks native editing, `srx-pty` terminals, `ChangeId` stacked diffs, and CoW worktrees.
* **Missing cryptographic proof core:** Does not combine `Cedar` taint gates with blind `srx-oracle` verification and `DSSE` proof bundles.

---

## How Sharbh Surpasses or Uses This

### What Makes Centaur Effective Today

* Strong engineering pedigree (`paradigmxyz`, `1,498` stars) with dual `Apache-2.0 OR MIT` Rust licensing.
* Pairs durable workflows with Kubernetes sandbox isolation cleanly.
* Gives teams shared tool catalogs and thread-based multiplayer access.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Local-first default + optional K8s (`srx-cluster`):** Runs zero-Docker locally on macOS, Linux, and Windows, while keeping `kube` isolated inside optional `srx-cluster`.
* **Zero-SaaS team collaboration (`srx-collab`):** Ships `loro` CRDT docs, Kanban, signed Git COBs, and P2P huddles without Slack lock-in.
* **Optional Slack bridge (`srx-bots`):** Connects Slack webhooks as `TrustRank::UntrustedExternal` inputs in `v0.2.0` instead of making Slack required.
* **Full six-surface ADE:** Provides CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV from one kernel.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Kubernetes clusters before a developer can run one local agent safely.
* Coupling core multiplayer UX to proprietary SaaS chat platforms.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Centaur.

---

## Cross-References

* [cloud-sandboxes Cluster Dossier](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
