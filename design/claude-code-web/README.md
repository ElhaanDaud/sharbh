# Claude Code Web

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Claude Code Web](https://claude.ai/code)
* **Access & License:** **Proprietary** Anthropic cloud service (`claude.ai/code`, CLI `--cloud` / `/remote-env`); separate `@anthropic-ai/sandbox-runtime` published for local OS sandboxing *(license not verified in this pass)*
* **Language / Stack:** Managed Linux containers/VMs (Ubuntu LTS, ~8 GB RAM / 10 GB disk typical, pre-installed runtimes + Playwright/Chromium) or AWS/GCP environments *(internal orchestrator language unverified)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Web**

---

## Core Concepts & Technical Mechanisms

Claude Code Web runs background coding sessions inside Anthropic-managed remote Linux sandboxes while preserving strict credential separation.

* **Dual-Boundary Security Model:** Combines filesystem confinement with allowlisted outbound network filtering inside managed containers/VMs (and mirrors this locally via Seatbelt on macOS and `bwrap` on Linux).
* **Scoped Git Credential Proxy:** Keeps long-lived SSH and signing keys **outside** the sandbox. A trusted proxy validates and attaches short-lived scoped credentials before forwarding Git operations to GitHub.

---

## Architectural Trade-offs & Limitations

* **Proprietary cloud & subscription coupling:** Orchestration, hosted runners, and billing are closed-source Anthropic services tied to Claude subscriptions.
* **Same local OS asymmetry:** Local fallback mirrors the underlying platform split (deprecated Seatbelt on macOS vs. `bwrap`/`userns` on Linux).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Scoped Git-proxy credential isolation prevents compromised sandbox commands or prompt injections from exfiltrating SSH keys or pushing to unauthorized branches/repos.
* Pre-installed runtimes and Playwright allow immediate background PR verification without taxing the developer's laptop.

### How Sharbh Outperforms or Uses It
* **Optional remote PR bridge (`Interop`):** Users bringing Anthropic subscriptions can offload background tasks explicitly across an optional PR/remote bridge without making Anthropic's cloud Sharbh's primary runtime.
* **Native Rust hookless Git/egress credential proxy:** Sharbh builds the scoped Git credential-proxy pattern directly into `srx-sandbox` with `GIT_CONFIG_NOSYSTEM=1`, empty hooks path, refspec allowlisting, and host-side header injection for pinned `(scheme, host, path_prefix)` endpoints—scrubbing credential bytes from responses across all local and cluster backends.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary cloud control plane lock-in and mandatory subscription billing for local work.
* Passing raw SSH agent sockets or long-lived GitHub PATs inside untrusted sandbox environments.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
