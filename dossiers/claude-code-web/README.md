# Claude Code Web

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Claude Code Web](https://claude.ai/code) | [Claude Code Docs](https://docs.anthropic.com/en/docs/claude-code)
* **Access & License:** **Proprietary** Anthropic cloud service (`claude.ai/code`, CLI `--cloud` / `--teleport` / `/remote-env`); separate local `@anthropic-ai/sandbox-runtime` package tracked under `sandbox-runtime`
* **Language / Stack:** Managed Linux containers / VMs (Ubuntu LTS, `~8 GB` RAM / `10 GB` disk typical, pre-installed runtimes + Playwright/Chromium) or AWS/GCP environments; internal orchestrator unverified
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Web**
<!-- srx:research:start -->
* **Verified Snapshot:** source `claude.ai/code` (CLI `--cloud` / `--teleport`, scoped Git proxy) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local `claude` CLI hands off or resumes sessions via `--cloud`, `--teleport`, and `/remote-env`. |
| **TUI** | Indirect | Teleported sessions resume inside local Claude Code terminal UI. |
| **Desktop GUI** | Full | Integrated with Claude Desktop cloud Cowork/code session management. |
| **IDE** | Indirect | Bridges PR diffs back into standard editors via GitHub/GitLab sync. |
| **Web** | Full | Primary `claude.ai/code` dashboard dispatching parallel cloud sessions and live steering. |
| **Mobile** | Full | Companion Claude mobile app monitors and steers running cloud coding sessions. |
| **Tablet** | Partial | Responsive web and mobile app access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Continuity flags (`--cloud`, `--teleport`, `/remote-env`):** Pushes an active local CLI session into an Anthropic cloud sandbox or pulls a cloud session back into the local terminal seamlessly.
* **Scoped Git credential proxy:** Keeps long-lived SSH keys, signing keys, and GitHub PATs **outside** the sandbox VM; a trusted proxy validates refspecs and attaches short-lived scoped credentials before forwarding Git traffic.
* **Pre-baked browser verification:** Typical Ubuntu LTS cloud sandboxes (`~8 GB` RAM / `10 GB` disk) ship pre-installed runtimes plus Playwright/Chromium for headless visual checks.
* **Dual-boundary OS parity:** Pairs filesystem confinement with outbound domain allowlists inside cloud VMs (and mirrors locally via Seatbelt on macOS and `bubblewrap` on Linux).

---

## Core Concepts and Technical Mechanisms

* **Zero-key-in-sandbox Git proxy:** Prevents compromised sandbox shells or prompt injections from stealing SSH agent sockets or pushing to unauthorized branches and repositories.
* **Parallel cloud session steering:** Runs multiple isolated repo tasks concurrently on Anthropic-managed compute with real-time browser and mobile progress updates.
* **Seamless local-to-cloud handoff:** Transitions work cleanly between laptop terminal and cloud runner (`--cloud` / `--teleport`) for long migrations or laptop-sleep continuity.
* **Allowlisted egress filtering:** Restricts sandbox outbound traffic to approved domains during package installation and API testing.

```mermaid
flowchart LR
    Local["Local Terminal (--cloud / --teleport)"] --> Web["claude.ai/code Cloud Control Plane"]
    Web --> Vm["Managed Ubuntu VM (~8 GB RAM + Playwright)"]
    Vm --> Fs["Filesystem + Domain Egress Allowlist"]
    Vm --> GitProxy["Trusted Scoped Git Credential Proxy"]
    GitProxy --> GitHub["GitHub (Scoped Short-Lived Token)"]
```

---

## Empirical Metrics and Benchmarks

* **Sandbox allocation baseline:** Typical cloud environments provision `~8 GB` RAM and `10 GB` disk with pre-installed runtimes (`Unmeasured` independently for peak burst ceilings).
* **Session handoff latency:** Exact `--cloud` and `--teleport` state-sync latency depends on repo size and transcript length (`Unmeasured`).
* **Offline parity:** Cloud sessions require internet connectivity and active Anthropic subscriptions (`0%` offline).

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary cloud and subscription coupling:** Orchestration, hosted runners, and billing remain closed-source Anthropic services tied to Claude plans.
* **Local OS sandbox asymmetry:** Local fallback mirrors platform disparities (macOS Seatbelt deprecation surface versus Linux `bwrap` / `userns` requirements).
* **Remote source-code custody:** Repositories and session context execute inside Anthropic-managed or cloud-hosted VMs rather than user-owned air-gapped hosts.
* **No vendor-neutral burst target:** Cannot redirect `--cloud` sessions transparently onto self-hosted Kubernetes, SSH, or `E2B` clusters.

---

## Architectural Trade-offs and Limitations

* **Closed cloud control plane:** Cannot audit or self-host the remote scheduler inside `MIT` deployments.
* **Single-vendor model lock-in:** Bound exclusively to Anthropic Claude models.
* **No unified Task DAG or Refinery:** Lacks open cross-agent DAG scheduling, `ChangeId` provenance, and sequential blind-holdout integration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Scoped Git credential-proxy isolation keeps long-lived SSH keys and PATs completely outside untrusted sandbox shells.
* Pre-installed Playwright/Chromium and `--teleport` continuity simplify long-running background PR work.

### How Sharbh Outperforms or Uses It

* **Optional remote PR bridge (`Interop`):** BYO-subscription users can offload background tasks explicitly across an optional PR/remote bridge without making Anthropic's cloud Sharbh's primary runtime (`ADR-0001`, `ADR-0006`, `FF-CLU-002`).
* **Native Rust hookless Git and egress proxy (`srx-sandbox`):** Clean-room implements the scoped Git credential-proxy pattern directly with `GIT_CONFIG_NOSYSTEM=1`, empty hooks path, refspec allowlists, and host-side header injection pinned to `(scheme, host, path_prefix)` — scrubbing credential bytes from responses across all local and cluster backends (`ADR-0004`, `ADR-0007`).
* **Self-hosted cluster burst (`srx-cluster`):** Pairs offline local execution with open self-hosted burst targets (`kagent`, `Argo`, `Tekton`, SSH) (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never pass raw SSH agent sockets or long-lived GitHub PATs inside untrusted sandbox environments.
* Never require proprietary cloud control planes or vendor subscriptions for local work.
* Never lock remote session handoff to one model vendor.

---

## Primary Sources

* [Claude Code Web (`claude.ai/code`)](https://claude.ai/code)
* [Claude Code Documentation](https://docs.anthropic.com/en/docs/claude-code)
* [Claude Code Dossier](../claude-code/README.md)
* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)

---

## Cross-References

* [Claude Desktop / Cowork Dossier](../claude-desktop-cowork/README.md)
* [Codex Cloud Dossier](../codex-cloud/README.md)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
