# Coder

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [coder/coder](https://github.com/coder/coder)
* **Access & License:** Self-hosted core **AGPL-3.0** (`coder/coder`); enterprise governance/RBAC features **Commercial** (JWT license key)
* **Language / Stack:** **Go** (`coderd` control plane, `provisionerd` Terraform runner, in-workspace agent daemon), PostgreSQL state store, Terraform templates, WireGuard (Tailscale-derived)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Coder** (`coder/coder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coder/coder` | SPDX `AGPL-3.0` | release `v2.39.7` | stars `17,684` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Coder provisions standardized remote developer workspaces defined as Terraform templates across Docker, Kubernetes, and cloud VMs, tunneling SSH/browser/IDE traffic over WireGuard.

* **Terraform-Defined Workspaces & Idle Shutdown:** Manages persistent home volumes with automated start/stop schedules to curb cloud compute bills.
* **Control-Plane Agent Loop (`Coder Tasks` / `Coder Agents`, 2025–2026):** Moves the AI agent loop into `coderd` rather than the developer container so **LLM API keys stay outside the untrusted workspace**.
* **AI Gateway & Process-Level Agent Firewall:** Centralizes model routing and enforces outbound traffic controls around workspace agent processes.

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` copyleft boundary:** Network copyleft precludes embedding `coderd` or its Go modules into Sharbh's `MIT` core.
* **Heavy infrastructure footprint:** Running PostgreSQL, Terraform (`provisionerd`), and `coderd` is disproportionate for a local-first single-developer desktop ADE.
* **Linux/cloud host focus:** macOS serves primarily as a client rather than the workspace host sandbox.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested enterprise self-hosting with Terraform workspace reproducibility and WireGuard tunneling.
* Strong security separation in `Coder Agents`: keeping LLM API credentials inside the trusted control plane rather than injecting them into workspace containers.

### How Sharbh Outperforms or Uses It
* **Optional enterprise `Interop` only:** Teams already running Coder can connect Sharbh as a client via Coder's CLI/API/SSH boundaries—never embedding `AGPL-3.0` `coderd` or requiring Postgres/Terraform locally.
* **Same credential separation in `<50 MB` Rust:** Sharbh implements Coder's control-plane credential isolation natively on a solo laptop inside `srx-sandbox` + host-side credential-injecting egress proxy (`srxd` holds tokens outside Tier 1/2 sandboxes), avoiding Postgres, Terraform, and Go control planes entirely.

### Structural Weaknesses Sharbh Refuses to Inherit
* `AGPL-3.0` network copyleft or commercial JWT license gates inside core code.
* Mandatory PostgreSQL + Terraform infrastructure for local single-user development.
* Placing LLM API keys or long-lived Git tokens inside untrusted workspace environments.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
