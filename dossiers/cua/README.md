# Cua

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** [trycua/cua](https://github.com/trycua/cua)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Swift** (`Lume` on Apple Silicon `Virtualization.framework`), **Python / TypeScript / Swift / Rust** SDKs, `Cua Spaces`, `Cua Driver` **MCP**, `Cua Bench`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cua** (`trycua/cua`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trycua/cua` | SPDX `MIT` | release `cua-spaces-v0.43.0` | stars `36,639` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `Lume` CLI creates, boots, snapshots, and manages local macOS and Linux VMs on Apple Silicon. |
| **TUI** | None | No interactive terminal dashboard ships upstream. |
| **Desktop GUI** | Native | `Cua Spaces` desktop app manages multiple local/cloud VM Spaces with multiplayer separate cursors. |
| **IDE** | Indirect | Connects to `Cursor`, `Claude Desktop`, and ACP hosts via `Cua Driver` `MCP`. |
| **Web** | Partial | `Cua Cloud` serves remote VM Spaces in the browser outside local self-hosted runs. |
| **Mobile** | None | No native iOS or Android companion app. |
| **Tablet** | None | No native tablet workspace. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Session `Teleport`:** Bundles signed-in desktop apps (e.g., Chrome, Slack) and cookies from host into an isolated Space—high blast radius if enabled automatically.
* **Multiplayer separate cursors:** Lets human operators and computer-use agents operate the same virtual desktop concurrently without stealing physical pointer focus.
* **`Cua Driver` `MCP` server:** Exposes background GUI inspection, click, and typing primitives across macOS, Windows, and Linux to `MCP` clients.
* **`CUA-S1` decision models:** Pairs `Cua Bench` with small specialized GUI navigation models alongside frontier VLMs.

---

## Core Concepts & Technical Mechanisms

Cua (`trycua/cua`) is an `MIT`-licensed toolkit for **Computer-Use 2.0**, letting AI agents operate real macOS, Linux, and Windows desktops safely inside virtualized sandboxes.

* **`Lume` Apple Silicon VM CLI:** Uses Apple's native `Virtualization.framework` to boot near-native macOS and Linux guest VMs locally on Apple Silicon.
* **`Cua Spaces` desktop layer:** Manages fleets of local or cloud VM Spaces with snapshots, clean reset states, and visual supervision.
* **Separate virtual cursors:** Decouples agent pointer/keyboard actions from the user's physical mouse and keyboard so humans and agents share one Space.
* **Session `Teleport`:** Copies live signed-in host applications and authenticated cookies into an agent Space for logged-in workflows.
* **`Cua Driver` cross-OS automation:** Background daemon inspecting accessibility trees, clicking, and typing across native macOS, Windows, and Linux GUIs.
* **Native `MCP` bridge:** Exposes `Cua Driver` directly to `MCP` hosts (`Claude Desktop`, `Cursor`, Sharbh `srx-cua`) for asynchronous computer-use tasks.
* **Multi-language SDKs:** Ships `Python`, `TypeScript`, `Swift`, and `Rust` client SDKs plus CLI automation wrappers.
* **`Cua Bench` evaluation suite:** Defines reproducible GUI tasks and exports execution traces for benchmarking computer-use agents.
* **`CUA-S1` small GUI models:** Targets low-latency GUI grounding and step navigation without sending every frame to huge frontier VLMs.
* **Heavy VM boundary:** Full macOS/Linux desktop VMs consume gigabytes of RAM and disk, making them unsuitable for routine code-edit/test loops.

```mermaid
flowchart LR
    Agent["srx-agent (GUI Task Needed)"] --> Gate["Approval Gate (No Auto-Teleport Cookies)"]
    Gate --> Bridge["srx-cua (Disposable Interop Worker)"]
    Bridge -->|"MCP / SDK"| Driver["Cua Driver (trycua/cua, MIT)"]
    Driver --> Lume["Lume VM (Apple Silicon Virtualization.framework)"]
    Lume --> Review["srx-review Screenshots + Task Receipts"]
```

---

## Release Notes and Feature Evolution

* **`cua-spaces-v0.42.0` (verified `2026-12-20`, `36,461` stars):** Active `MIT` development expanding `Cua Spaces`, multiplayer separate cursors, and `Teleport` session handoff.
* **`Lume` foundation:** Grew from a lightweight Apple Silicon macOS/Linux VM CLI into the virtualization backbone for `Cua` sandboxes.
* **`Cua Bench` & `CUA-S1`:** Added standardized GUI evaluation benchmarks and compact GUI-navigation decision models.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `lume create` / `lume run` | CLI | Boots macOS/Linux VM via `Virtualization.framework` | Invoked lazily by `srx-cua` only on GUI tasks |
| `Cua Driver` `MCP` | Protocol | Exposes inspect/click/type over `MCP` | Behind `AgentPolicyGate` + `srx-sandbox` |
| Session `Teleport` | `Cua Spaces` | Moves signed-in app cookies into VM | **Blocked** by default; per-app opt-in only |
| Separate cursor mode | `Cua Spaces` | Isolates agent input from host pointer | Mirrors `srx-computer` safety isolation |
| `Cua Bench` traces | Eval CLI | Exports replayable desktop task traces | Feeds optional `srx-verify` GUI evals |
| `CUA-S1` model config | Runtime | Selects compact GUI decision model | Optional local model target in `srx-llm` |

---

## Developer Workflow Analysis

1. **Ordinary coding stays light:** Edit, compile, test, and diff loops stay inside `<50 MB` `srxd` and Tier 2 OS sandboxes—never booting gigabyte desktop VMs.
2. **GUI task escalation:** When a task genuinely needs macOS/Linux desktop GUI verification, `srx-cua` spawns `Lume` / `Cua Driver` as a disposable `Interop` worker.
3. **Fail-closed cookie boundary:** Sharbh blocks automatic `Teleport` of signed-in host browser/Slack sessions unless the operator signs a per-app approval.
4. **Audited receipts:** Every GUI action, step screenshot, and trace links directly back to the task receipt inside `srx-review` and `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `36,461` GitHub stars on `trycua/cua`, release `cua-spaces-v0.42.0`, pushed `2026-12-20`, SPDX `MIT`.
* **SDK surface:** Covers `4` languages (`Python`, `TypeScript`, `Swift`, `Rust`) plus `MCP`.
* **VM RAM & boot latency:** Full macOS/Linux GUI guests consume gigabytes of RAM/disk; exact cold-boot timing and `CUA-S1` accuracy inside Sharbh CI remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Session `Teleport` risk (pain point):** Copying live authenticated host cookies (Chrome, Slack) into an agent VM dramatically widens prompt-injection blast radius.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `trycua/cua` `v0.42.0` as of `2026-12-20`; track macOS `Virtualization.framework` and guest-to-host clipboard/shared-folder exposure.
* **Gigabyte VM overhead (pain point):** Booting full desktop VMs for ordinary CLI/code tasks wastes RAM, disk, and battery.
* **Apple Silicon host limit (pain point):** `Lume` macOS guests require Apple Silicon hosts, excluding Linux and Windows dev machines.
* **Polyglot maintenance stack (pain point):** Spanning Swift, Python, TypeScript, and Rust complicates core embedding.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`36,461` stars, `MIT`); near-native Apple Silicon `Lume` VMs; separate multiplayer cursors; cross-OS `Cua Driver` `MCP`; `Cua Bench` + `CUA-S1` models. |
| **Weaknesses** | Multi-gigabyte GUI VM cost; dangerous session `Teleport` credential transfer; Apple Silicon requirement for macOS guests; fragmented Swift/Python/TS/Rust stack. |
| **Opportunities** | Clean disposable `srx-cua` `Interop` worker lets Sharbh run real native GUI tests on macOS without bloating `srxd`. |
| **Threats** | Headless browser/CDP tools solving web QA far more cheaply; accidental cookie/session exfiltration turning GUI agents into high-risk targets. |

### Strategic Takeaways

* **SO:** Wire `Lume` and `Cua Driver` strictly as lazy `srx-cua` `Interop` workers invoked only when tasks demand real desktop GUI verification.
* **WO:** Disable automatic `Teleport` of signed-in host apps/cookies; demand explicit per-app operator sign-off.
* **ST:** Link every GUI action and screenshot into `srx-review` and `srx-audit.db` receipts under `INV-GUI-10` safety guards.
* **WT:** Keep routine edit/test loops on lightweight Tier 2 sandboxes and pure-Rust `srxd` rather than full GUI VMs.

---

## Competitive Positioning and TCO

| Dimension | `Cua` (`cua-spaces-v0.42.0`) | `LongHorizon-Harness` | Ephemeral Playwright/CDP | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + optional Cloud | `MIT` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core + lazy `srx-cua` |
| **Idle Footprint** | Multi-GB GUI VMs when running | Python + host desktop | Headless browser only | `<50 MB` `srxd`, VMs on demand |
| **Offline / Air-Gap** | Local `Lume` VMs offline | Local harness | Local browser | `AirgapLocal` default |
| **Extensibility** | `MCP` + 4-lang SDKs + `Cua Bench` | `AgentAdapter` | CDP / Playwright MCP | `MCP` + `INV-GUI-10` guard |
| **Safety Boundary** | VM isolate (Teleport risk) | Prompt-only auditor | Browser sandbox | No auto-Teleport + audit receipts |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS App Engineer** | Test native desktop apps inside clean disposable VMs. | Manual VM cloning and host cursor hijack. | Low; `Lume` CLI + `MIT` license. | Lazy `srx-cua` integration + screenshot receipts. |
| **Agent Eval Researcher** | Benchmark GUI navigation tasks reproducibly. | Flaky host desktops corrupt eval runs. | Low; standard `Cua Bench` trace format. | Disposable clean VM snapshots + `srx-verify`. |
| **Security Engineer** | Prevent GUI agents from stealing logged-in sessions. | `Teleport` copies live browser/Slack cookies. | Low; policy flag blocks auto-transfer. | Fail-closed cookie boundary + `ApprovalReceipt`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious web page mimics OS prompt inside guest VM. | Isolated VM desktop separates guest from host. | Host-level `Teleport` cookies still expose real accounts. |
| **Tampering** | Guest GUI agent clicks approval modal or destructive menu. | Separate cursors isolate host physical mouse. | Needs `INV-GUI-10` modal pause inside `srx-computer`. |
| **Repudiation** | Agent performs GUI actions with no linked task trace. | `Cua Bench` exports trace recordings. | Link every screenshot/action to `srx-audit.db`. |
| **Information Disclosure** | `Teleport` leaks host browser/Slack cookies to prompt injection. | Optional explicit user action. | Block auto-Teleport completely by default. |
| **Denial of Service** | Spawning multiple macOS VMs exhausts laptop RAM/SSD. | Manual Space management in `Cua Spaces`. | Gate concurrency via `srxd` Resource Lease Broker. |
| **Elevation of Privilege** | VM shared folder or clipboard bridges exploit host macOS. | Apple `Virtualization.framework` boundary. | Keep shared folders minimal and read-only where possible. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unintended `Teleport` cookie leak** | Critical | Medium | Compromised Chrome/Slack account | Policy gate audit | Block auto-Teleport; require explicit per-app grant. |
| **Host RAM exhaustion from parallel VMs** | High | Medium | macOS swap thrashing / OOM | Resource Lease Broker | Cap concurrent `Lume` VMs; auto-reap idle guests. |
| **Non-Apple-Silicon host mismatch** | Low | High | `Lume` macOS guest unavailable | `srx doctor` arch check | Fall back to Linux container or headless Playwright. |
| **Stale VM snapshot drifts app state** | Medium | Medium | Flaky GUI test results | Snapshot hash check | Boot from immutable clean base snapshots. |
| **Prompt injection inside rendered GUI** | High | Medium | Wrong clicks inside signed-in app | Screenshot review | Keep `TrustRank` isolation + `INV-GUI-10` pauses. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS Apple Silicon app teams, computer-use researchers, and automation engineers who run GUI agents across `macOS`, `Linux`, and `Windows` desktops. |
| **Positioning & Messaging** | Markets **Computer-Use 2.0** via `Lume` `Virtualization.framework` VMs, separate multiplayer cursors, `Cua Driver` `MCP`, and `CUA-S1` navigation models. |
| **Distribution & Acquisition Channels** | High-velocity GitHub open source (`36,639` stars snapshot, `cua-spaces-v0.43.0`), `Lume` CLI installs, `4`-language SDKs, and `MCP` server registries. |
| **Pricing, Packaging & Monetization** | Core toolkit (`trycua/cua`) is `MIT` (`$0`); hosted `Cua Cloud` VM Spaces price commercially with exact tiers `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption: boot local `Lume` VMs or attach `Cua Driver` `MCP` to `Cursor` and `Claude Desktop`, then scale to `Cua Spaces` or `Cua Cloud`. |
| **Ecosystem, Partnerships & Moats** | Deep Apple Silicon `Virtualization.framework` integration, `Cua Bench` trace evals, `4`-language SDKs (`Swift`, `Python`, `TypeScript`, `Rust`), and huge community reach. |
| **Retention, Expansion & Risks** | Multi-gigabyte VM RAM costs, Apple Silicon host limits for `macOS` guests, and default session `Teleport` cookie exposure deter routine CLI code loops. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Attach `Lume` and `Cua Driver` `MCP` as a lazy, disposable `srx-cua` `Interop` worker strictly when tasks need native desktop GUI verification (`ADR-0007`).
* **Zero-lock-in native path:** Keep edit, build, and test loops inside `<50 MB` `srxd` and Tier 2 sandboxes. Record `Cua` screenshots and `INV-GUI-10` approvals in `srx-review` and `srx-audit.db`.
* **Fail-closed boundary messaging:** Keep `Cua` optional and block automatic `Teleport` of host cookies. Signed-in browser or Slack sessions never enter VMs without per-app sign-off.

---

## How Sharbh Surpasses or Uses This

### What Makes Cua Effective Today

* Clean `MIT` virtualization (`Lume` on Apple Silicon `Virtualization.framework`), separate multiplayer cursors (`Cua Spaces`), cross-OS `Cua Driver` `MCP`, and reproducible `Cua Bench` evals (`36,461` stars).

### How Sharbh Outperforms or Uses It

* **Lazy disposable `srx-cua` `Interop`:** Calls `Lume` / `Cua Driver` strictly when tasks require real desktop GUI verification, keeping `srxd` lean (`<50 MB` idle) and routine edit/test loops on fast Tier 2 sandboxes.
* **Fail-closed cookie boundary:** Forbids automatic `Teleport` of signed-in host apps or browser cookies without explicit per-app operator approval (`ADR-0007`).
* **Unified audit trail:** Links every GUI action and screenshot back to task receipts inside `srx-review` and `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Default `Teleport` of live host browser cookies and signed-in desktop sessions into agent VMs.
* Multi-gigabyte GUI VM overhead for ordinary code edit and test loops.
* Fragmented Swift, Python, and TypeScript runtimes inside the core ADE daemon.

---

## Primary Sources

* [trycua/cua GitHub repository](https://github.com/trycua/cua)
* [Cua Documentation & Lume Guide](https://docs.trycua.com/)
* [Cua Releases (`cua-spaces-v0.42.0`)](https://github.com/trycua/cua/releases)

---

## Cross-References

* [LongHorizon-Harness Dossier](../longhorizon-harness/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
