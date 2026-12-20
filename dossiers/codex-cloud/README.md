# Codex Cloud

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [OpenAI Codex](https://openai.com/codex/) | [OpenAI Codex Docs](https://developers.openai.com/codex/)
* **Access & License:** **Proprietary** OpenAI cloud SaaS (distinct from open-source `Apache-2.0` `openai/codex` CLI)
* **Language / Stack:** Managed OpenAI containers / microVMs plus Agents SDK partner compute providers (Modal, E2B, Cloudflare, Daytona); internal backend implementation unverified
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Codex Cloud**
<!-- srx:research:start -->
* **Verified Snapshot:** source `openai.com/codex` (managed cloud tasks + default-off network) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Companion `openai/codex` CLI hands off or pulls cloud tasks; local mode tracked separately. |
| **TUI** | Indirect | Terminal supervision monitors cloud task status via OpenAI CLI/API hooks. |
| **Desktop GUI** | Indirect | ChatGPT / Codex desktop app launches and reviews Codex Cloud tasks alongside local worktrees. |
| **IDE** | Partial | VS Code extension bridges cloud task diffs and PR handoffs back locally. |
| **Web** | Full | Primary cloud dashboard dispatching parallel background coding tasks and PR reviews. |
| **Mobile** | Full | Companion ChatGPT mobile app monitors and steers running cloud jobs. |
| **Tablet** | Partial | Responsive web and ChatGPT tablet client access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default-off egress posture:** Network access inside Codex Cloud containers starts disabled by default; users opt in to domain allowlists explicitly per environment.
* **Vault-managed secrets:** Environment secrets inject securely at runtime outside repository source trees.
* **Partner compute adapters:** OpenAI Agents SDK ecosystems extend remote sandbox execution across Modal, E2B, Cloudflare, and Daytona backends.
* **Pre-warmed environment caching:** Setup scripts snapshot project dependencies to shrink startup delays across parallel background tasks.

---

## Core Concepts and Technical Mechanisms

* **Control-plane / compute separation:** Isolates the trusted OpenAI scheduling plane from untrusted cloud containers executing repository build and test commands.
* **Parallel background task queues:** Runs multiple isolated coding, bug-fix, and dependency-upgrade jobs asynchronously while local laptops sleep.
* **PR-first handoff:** Emits reviewable diffs, test logs, and branch updates compatible with GitHub and GitLab review queues.
* **Default-off network confinement:** Blocks arbitrary outbound package or data exfiltration during agent execution unless allowlisted.

```mermaid
flowchart LR
    User["Web / Mobile / Codex App / CLI"] --> Ctrl["OpenAI Codex Control Plane (Proprietary)"]
    Ctrl --> Vault["Vault-Managed Secrets"]
    Ctrl --> Env["Pre-Warmed Container / microVM (Net Off)"]
    Vault --> Env
    Env --> Pr["Diff + Test Logs + GitHub PR"]
```

---

## Empirical Metrics and Benchmarks

* **Cold-start vs. pre-warmed latency:** Exact container boot times with and without cached environment snapshots remain `Undisclosed` outside vendor docs.
* **Task completion and quota burn:** Exact parallel credit/rate-limit consumption across ChatGPT Plus/Pro/Enterprise tiers varies by model (`Unmeasured` inside Sharbh CI).
* **Offline capability:** `0%` offline operation; requires active OpenAI cloud connectivity.

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud control plane:** Scheduling, isolation layers, and container telemetry remain proprietary and unauditable.
* **Third-party source custody:** Repositories and environment secrets must be configured inside OpenAI-hosted infrastructure.
* **Subscription and quota lock-in:** Heavy background parallelism hits ChatGPT plan caps and ties CI-like work to one vendor's billing.
* **No local-first parity:** Cannot run identical self-hosted Codex Cloud containers inside an `Airgap-Local` datacenter.

---

## Architectural Trade-offs and Limitations

* **Cloud-only asynchronous model:** Poor fit for tight interactive editing, debugger stepping, or `<200 ms` local lint loops.
* **Single-vendor orchestration:** Separate from open Kubernetes burst specs (`kagent`, `Argo`, `Tekton`) and standard Task DAG IR.
* **Missing local `ChangeId` provenance:** Tracks tasks at remote PR boundaries instead of local sub-commit edit logs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean default-off network posture paired with opt-in domain allowlists and vault-managed secret injection.
* Parallel pre-warmed background jobs deliver clean PR diffs without taxing laptop battery or RAM.

### How Sharbh Outperforms or Uses It

* **Optional remote PR bridge (`Interop`):** Treats Codex Cloud strictly as an optional async PR target for BYO-subscription users — never as Sharbh's local runtime (`ADR-0001`, `ADR-0006`, `FF-CLU-002`).
* **Open local-first execution (`srx-kernel` + `srx-sandbox`):** Mirrors default-off egress and host-injected credentials natively across local Tier 1/2 sandboxes and self-hosted `srx-cluster` burst nodes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Offline worktree + Refinery continuity:** Runs solo tasks `Local-Full` offline with `ChangeId` provenance and sequential blind-holdout verification (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make a proprietary cloud sandbox mandatory for background coding jobs.
* Never default sandboxed agent networking to unrestricted outbound internet.
* Never bind local orchestration IR to one vendor's hosted subscription tier.

---

## Primary Sources

* [OpenAI Codex Product Page](https://openai.com/codex/)
* [OpenAI Codex Documentation](https://developers.openai.com/codex/)
* [openai/codex Repository (`Apache-2.0` CLI)](https://github.com/openai/codex)
* [OpenAI Codex App Dossier](../openai-codex-app/README.md)

---

## Cross-References

* [OpenAI Codex App Dossier](../openai-codex-app/README.md)
* [Claude Code Web Dossier](../claude-code-web/README.md)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
