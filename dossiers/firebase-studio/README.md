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

## Core Concepts & Technical Mechanisms

Firebase Studio (formerly Project IDX) was a proprietary Google Cloud browser IDE combining `Code - OSS`, Open VSX, `idx.nix` Linux VMs, Gemini agents, and streamed emulators. Google announced its sunset on March 19, 2026, with permanent deletion on March 22, 2027.

* **Reproducible `idx.nix` VMs:** Booted cloud Linux workspaces from committed `idx.nix` manifests to cut environment drift.
* **Hosted `Code - OSS` + Open VSX:** Delivered browser-based VS Code editing and extensions with zero local install.
* **Browser-streamed emulators:** Co-located live web previews and remote Android emulators inside browser tabs.
* **Integrated Gemini agent panel:** Paired cloud editing with Google-managed completions and template scaffolding.
* **Zero offline operation:** Required continuous Google Cloud VM uptime, disabling air-gapped or local-only workflows.
* **Confirmed sunset (`2026-03-19`):** Stopped new workspace creation on `2026-06-22` ahead of permanent shutdown on `2027-03-22`.
* **Permanent data deletion:** Any unexported cloud workspaces face total removal on March 22, 2027.
* **Product consolidation:** Folded active capabilities into `Google AI Studio` and `Google Antigravity`.
* **Proprietary lock-in:** Offered zero self-hosted open-source backend or `MIT` local escape hatch.
* **Single-vendor model coupling:** Tied default AI workflows strictly to Google-hosted Gemini APIs.

```mermaid
flowchart LR
    Repo["Git Repo + idx.nix Manifest"] --> Cloud["Google Cloud Linux VM (Sunsetting 2027-03-22)"]
    Cloud --> Code["Hosted Code - OSS + Open VSX"]
    Cloud --> Emu["Browser-Streamed Web / Android Emulator"]
    Code -. "Shutting down" .-> Mig["Export -> AI Studio / Antigravity / Local"]
```

---

## Release Notes and Feature Evolution

* **Sunset announced (`2026-03-19`):** Google confirmed end of life for standalone Firebase Studio following the Project IDX rebrand.
* **New workspaces disabled (`2026-06-22`):** Onboarding closed permanently while existing projects shifted to export mode.
* **Permanent shutdown (`2027-03-22`):** All hosted workspaces and data scheduled for permanent deletion.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `idx.nix` | Env config | Declarative Nix VM packages/previews | `devcontainer.json` + optional Nix `Interop` |
| `Code - OSS` + Open VSX | Editor | Hosted browser IDE frontend | Local pure-Rust `srx-editor` + 6 surfaces |
| Cloud Linux VM | Compute | Proprietary Google Cloud runtime | Native `SandboxProvider` (`Firecracker`/`Landlock`) |
| Android/web emulator | Preview | Remote streamed tab preview | Local emulator bridges over `MCP` |
| Gemini panel | AI | Google-only model integration | Model-neutral `srx-llm` (`AirgapLocal` default) |

---

## Developer Workflow Analysis

1. **Legacy setup:** Developer defined packages and previews inside `idx.nix` and booted a Google Cloud VM from the browser.
2. **Cloud-only editing:** Edits, builds, Gemini prompts, and Android/web previews streamed strictly through remote Google servers.
3. **Mandatory exit (`2026-2027`):** Remaining teams must export code and migrate before March 22, 2027 data deletion.
4. **Sharbh approach:** Stores plain Git/JJ repositories and reproducible local manifests (`devcontainer.json`, optional Nix) on disk so developers stay immune to SaaS shutdowns (`FF-CLU-003`).

---

## Empirical Metrics and Benchmarks

* **Remaining service lifetime:** Less than four months remain between December 2026 and permanent shutdown on **March 22, 2027** (`0` new workspaces allowed since June 22, 2026).
* **Offline parity:** `0%` offline operation; all workspaces require Google Cloud VMs.
* **Browser stream latency:** Exact remote emulator frame latency remains `Unmeasured` due to deprecated status.

---

## Security Posture, CVEs, and User Pain Points

* **Permanent data-deletion hazard:** Cloud-only workspaces face total deletion on March 22, 2027 if users miss manual export windows.
* **Abrupt platform churn (pain point):** Rebranding from Project IDX to Firebase Studio followed by sunsetting within two years illustrates single-vendor cloud IDE fragility.
* **Proprietary cloud VM coupling (pain point):** Zero ability to run identical Firebase Studio backends offline or self-hosted under `MIT`.
* **Remote latency and idle timeouts (pain point):** Browser-streamed editing and emulators suffer network latency and sleep disconnects.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Historically clean declarative `idx.nix` manifests paired with co-located web and Android emulator previews inside `Code - OSS`. |
| **Weaknesses** | **Shutting down `2027-03-22`** (`0` new workspaces since `2026-06-22`); proprietary closed backend; `0%` offline support; single-vendor Gemini lock-in. |
| **Opportunities** | Applying declarative local environment manifests + local `MCP` emulator bridges inside durable `MIT` local-first Sharbh crates (`FF-CLU-003`). |
| **Threats** | Permanent workspace data deletion for teams delaying migration; ongoing vendor churn across hosted cloud IDEs. |

### Strategic Takeaways

* **SO:** Support reproducible local `devcontainer.json` manifests (and optional Nix `Interop`) directly on native `SandboxProvider` tiers.
* **WO:** Keep all code, history, and environment configs in plain local repos immune to SaaS discontinuations.
* **ST:** Exclude sunsetting proprietary cloud IDEs permanently from recommended workflows and docs.
* **WT:** Never trap developer environments or data inside vendor-controlled browser VM platforms.

---

## Competitive Positioning and TCO

| Dimension | `Firebase Studio` (EOL) | `Google Antigravity` / AI Studio | `Sharbh` (`srxd` + `srx-sandbox`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Proprietary` (shutting down) | Proprietary vendor terms | `MIT` core (`$0`) | Forever local `MIT` |
| **Idle Footprint** | Remote Google Cloud VM | Cloud + desktop | `<15 MB` `srxd` local binary | Zero cloud VM tax |
| **Offline / Air-Gap** | `0%` offline | Cloud-coupled | Full `AirgapLocal` default | Complete offline |
| **Service Lifespan** | Deletes data `2027-03-22` | Vendor-controlled | Immutable local Git/JJ + Rust | Zero sunset risk |
| **Sharbh Status** | **Disqualified** | External ecosystem | Default runtime | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Legacy IDX User** | Export projects safely before `2027-03-22`. | Forced migration & data deletion clock. | Medium; `idx.nix` needs local port. | Local Git + `devcontainer.json`/Nix. |
| **Mobile/Web Dev** | Preview web & Android builds cleanly. | Browser-streamed lag & sleep timeouts. | Low; local emulators via `MCP`. | Local `MCP` emulator bridges. |
| **Enterprise Architect** | Guarantee 10-year dev environment longevity. | Cloud IDE sunsetting within two years. | Zero; open local-first binaries. | Pure `MIT` offline-first ADE. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Phishing portal impersonates export tool pre-EOL. | Official Google Cloud auth. | Verify export domains and sign local archives. |
| **Tampering** | Vendor shutdown drops unexported workspace edits. | Manual export window until `2027-03-22`. | Local-first Git/JJ eliminates cloud custody. |
| **Repudiation** | Disputed audit trail after VM deletion. | Temporary cloud logs only. | Durable local `srx-audit.db` receipts. |
| **Information Disclosure** | Source code stored on third-party cloud VMs. | Google Cloud IAM controls. | `AirgapLocal` keeps code strictly on device. |
| **Denial of Service** | Service cutoff (`2026-06-22` / `2027-03-22`). | None for cloud-only users. | Offline pure-Rust binaries cannot be turned off. |
| **Elevation of Privilege** | Over-scoped cloud VM IAM credentials. | Cloud IAM config required. | `srx-proxy --broker` + local `Cedar` rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Team misses `2027-03-22` export deadline** | Critical | Medium | Permanent workspace data loss | EOL banner | Migrate all repos to local Git/JJ immediately. |
| **CI references `firebase.studio` URL** | High | Medium | Broken onboarding scripts | HTTP `404`/disabled | Replace with local `devcontainer.json` + `srx`. |
| **Network outage halts remote VM editing** | Medium | High | Total developer stoppage | Disconnect alert | Local-first `srxd` runs offline continuously. |
| **Vendor rebrands/pivots cloud IDE again** | High | High | Repeat migration churn | Roadmap shift | Own local `MIT` toolchain permanently. |
| **Streamed emulator lags on large builds** | Low | High | Slow mobile UI testing | Frame lag | Run local emulators bridged via `MCP`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Former Project IDX, Firebase web, and Android app developers who previously wanted zero-install Google Cloud Linux VMs inside browser tabs. |
| **Positioning & Messaging** | Previously marketed `idx.nix` reproducibility, Open VSX extensions, Gemini agent assistance, and streamed emulators; now directs users to export before shutdown. |
| **Distribution & Acquisition Channels** | Historical distribution ran through `firebase.studio` and Google Cloud onboarding; new workspace creation closed `2026-06-22` after the `2026-03-19` sunset notice. |
| **Pricing, Packaging & Monetization** | Operated as a proprietary Google Cloud browser IDE service; legacy pricing tiers and transition economics for the deprecated product are `Undisclosed` or EOL. |
| **Sales Motion & Adoption Loop** | Former free cloud onboarding loop is dead; active motion now consists of mandatory project export into `Google AI Studio`, `Google Antigravity`, or local Git repos. |
| **Ecosystem, Partnerships & Moats** | Integrated `Code - OSS`, Open VSX, `idx.nix`, and Google-hosted Gemini models; platform consolidation erased any standalone product moat. |
| **Retention, Expansion & Risks** | Faces `100%` churn risk before permanent shutdown and workspace data deletion on `2027-03-22`, alongside `0%` offline operation and stream lag. |

### Sharbh Counter-GTM Playbook

* **Sunset and data-loss wedge:** Target teams displaced by the `2026-03-19` sunset and `2027-03-22` deletion clock who refuse vendor-controlled browser VM lock-in.
* **Local-first migration path:** Export `idx.nix` and Git repositories onto `MIT` `srxd` with `devcontainer.json` and optional Nix `Interop`. Pair `SandboxProvider` (`Firecracker`, `apple/containerization`, `Landlock`) with `srx-editor` and local `MCP` emulator bridges (`FF-CLU-003`, `ADR-0001`–`ADR-0005`).
* **Permanence and auditability messaging:** Prove durability with `AirgapLocal` `srx-llm` defaults, `srx-proxy --broker`, and `Cedar` policies. Store immutable local logs in `srx-audit.db` that no SaaS vendor can delete.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* No longer viable for new workspaces; historically showed clean declarative Nix environment manifests paired with integrated web and mobile preview streaming.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded completely due to confirmed shutdown (`2027-03-22`), disabled workspace creation (`2026-06-22`), and proprietary cloud-only lifecycle (`ADR-0001`, `ADR-0006`).
* **Durable local-first replacement:** Pairs reproducible local manifests (`devcontainer.json`, optional Nix/flake interop where installed) with native `SandboxProvider` tiers (`Firecracker`, `apple/containerization`, `Landlock`) and local emulator/preview bridges over `MCP` (`ADR-0002`, `ADR-0004`, `ADR-0005`, `FF-CLU-003`).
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
