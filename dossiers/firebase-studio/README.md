# Firebase Studio (formerly Project IDX)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Firebase Studio](https://firebase.studio) | [Google Cloud Docs](https://cloud.google.com)
* **Access & License:** **Proprietary** Google Cloud IDE service (built atop `Code - OSS` + Open VSX; **sunset announced March 19, 2026**; new workspaces disabled **June 22, 2026**; permanent shutdown & data deletion **March 22, 2027**)
* **Language / Stack:** `Code - OSS` web frontend, dedicated Google Cloud Linux VMs, **Nix** (`idx.nix`) declarative environments, Gemini multimodal agents, and browser-streamed Android/web emulators
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Firebase Studio**
<!-- srx:research:start -->
* **Verified Snapshot:** source `firebase.studio` (new workspaces disabled `2026-06-22`; shutdown `2027-03-22`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Browser-first workspace lifecycle without standalone offline ADE CLI. |
| **TUI** | None | Integrated terminal ran inside remote cloud VM browser tabs only. |
| **Desktop GUI** | None | Zero local desktop runtime shipped. |
| **IDE** | Deprecated | Hosted `Code - OSS` web IDE; new workspace creation disabled June 22, 2026. |
| **Web** | Deprecated | Scheduled for permanent shutdown and data deletion March 22, 2027. |
| **Mobile** | Indirect | Streamed remote Android emulators inside desktop browser tabs only. |
| **Tablet** | None | Not a supported authoring surface. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Confirmed sunset timeline:** Announced March 19, 2026; disabled new workspace creation June 22, 2026; permanent shutdown and workspace data deletion scheduled for **March 22, 2027**.
* **Declarative Nix manifests (`idx.nix`):** Pinned system packages, runtimes, extensions, and preview servers reproducibly inside each cloud Linux VM.
* **Google consolidation:** Product features folded into Google AI Studio and Google Antigravity rather than remaining a standalone browser IDE.
* **Disqualification rationale:** Confirmed vendor termination, disabled onboarding, and proprietary cloud-only lifecycle make Firebase Studio unsuitable for any active dependency or recommendation.

---

## Core Concepts and Technical Mechanisms

* **Reproducible Nix-defined VMs:** Booted fresh cloud Linux workspaces from committed `idx.nix` config files to avoid local "works on my machine" drift.
* **Browser-streamed emulators:** Co-located live web previews and remote Android emulators inside the hosted `Code - OSS` workbench.
* **Integrated Gemini agent panel:** Paired cloud editing with Google-managed model completions and template scaffolding.

```mermaid
flowchart LR
    Repo["Git Repo + idx.nix Manifest"] --> Cloud["Google Cloud Linux VM (Sunsetting 2027-03-22)"]
    Cloud --> Code["Hosted Code - OSS + Open VSX"]
    Cloud --> Emu["Browser-Streamed Web / Android Emulator"]
    Code -. "Shutting down" .-> Mig["Export -> AI Studio / Antigravity / Local"]
```

---

## Empirical Metrics and Benchmarks

* **Remaining service lifetime:** Less than four months remain between December 2026 and permanent shutdown on **March 22, 2027** (`0` new workspaces allowed since June 22, 2026).
* **Offline parity:** `0%` offline operation; all workspaces require Google Cloud VMs.
* **Migration export urgency:** Existing users must export code and data before permanent deletion.

---

## Security Posture, CVEs, and User Pain Points

* **Permanent data-deletion hazard:** Cloud-only workspaces face total deletion on March 22, 2027 if users miss manual export windows.
* **Abrupt platform churn:** Rebranding from Project IDX to Firebase Studio followed by sunsetting within two years illustrates single-vendor cloud IDE fragility.
* **Proprietary cloud VM coupling:** Zero ability to run identical Firebase Studio backends offline or self-hosted under `MIT`.
* **Remote latency and idle timeouts:** Browser-streamed editing and emulators suffer network latency and cloud sleep disconnects.

---

## Architectural Trade-offs and Limitations

* **End-of-life status:** Unsuitable for new projects or automation pipelines.
* **Cloud-VM requirement:** Wastes remote compute and bandwidth on edits that run faster locally.
* **Single-vendor Gemini lock-in:** Coupled default AI assistance to Google Cloud services.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* No longer viable for new workspaces; historically showed clean declarative Nix environment manifests paired with integrated web and mobile preview streaming.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded completely due to confirmed shutdown (`2027-03-22`), disabled workspace creation (`2026-06-22`), and proprietary cloud-only lifecycle (`ADR-0001`, `ADR-0006`).
* **Durable local-first replacement:** Pairs reproducible local manifests (`devcontainer.json`, optional Nix/flake interop where installed) with native `SandboxProvider` tiers (`Firecracker`, `apple/containerization`, `Landlock`) and local emulator/preview bridges over MCP (`ADR-0002`, `ADR-0004`, `ADR-0005`, `FF-CLU-003`).
* **Immune to vendor sunsetting:** Pure `MIT` Rust local binaries and plain Git repositories keep developer history usable forever with zero cloud-deletion risk (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never build developer workflows on sunsetting proprietary cloud IDEs facing permanent data deletion.
* Never require remote cloud VMs for routine editing, compilation, or preview loops.
* Never trap project environments inside vendor-controlled web platforms.

---

## Primary Sources

* [Firebase Studio Official Site](https://firebase.studio)
* [Google Cloud Documentation](https://cloud.google.com)
* [Wikipedia: Firebase Studio / Project IDX Sunset](https://en.wikipedia.org/wiki/Firebase_Studio)

---

## Cross-References

* [Google Jules Dossier](../google-jules/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
