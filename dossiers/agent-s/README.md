# Agent S

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [simular-ai/Agent-S](https://github.com/simular-ai/Agent-S) (`simular.ai`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Swift** desktop app + **Python** framework (`app/`, `gui_agents/`, `agent_s4/`, `osworld_setup/`, `WAA_setup.md`, `scienceboard_setup/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Agent S** (`simular-ai/Agent-S`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `simular-ai/Agent-S` | SPDX `Apache-2.0` | release `v0.3.21` | stars `13,270` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Python `gui-agents` package and benchmark setup scripts (`osworld_setup/`, `WAA_setup.md`). |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full | Ships macOS Apple Silicon `.dmg` (`macOS 14+`) and Windows `10/11 x64` `.exe` / portable `.zip`. |
| **IDE** | None | Controls external desktop and web apps via screen observation. |
| **Web** | Partial | Project website at `simular.ai` and `website/`; drives web apps through desktop actions. |
| **Mobile** | None | Desktop OS focus (macOS, Windows, Linux). |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **On-device private mode:** macOS app exposes *Sandbox on This Mac* paired with local Ollama inference so both agent and model stay on-device.
* **Benchmark harnesses:** Root directory ships `osworld_setup/`, `WAA_setup.md`, `scienceboard_setup/`, and `evaluation_sets/`.
* **Agent evolution directories:** Contains `gui_agents/` (including `s3/`), `agent_s4/`, `integrations/`, `models.md`, and `LESSONS.md`.

---

## Core Concepts and Technical Mechanisms

* **Open computer-use agent framework:** Agent S accepts plain-English goals, observes desktop screens, and executes clicks, text entry, and scroll events across desktop and web applications.
* **Modular `gui_agents/` package:** The PyPI `gui-agents` library organizes versioned agent implementations across `gui_agents/s3/`, `cli_app.py`, coordinate modules, and action executors.
* **Evolving interface synthesis (`agent_s4/`):** The `agent_s4/` module evolves reusable tool and shadow interfaces from prior task trajectories rather than static action prompts.
* **Native Swift desktop shell (`app/`):** The `app/` directory builds the signed macOS Apple Silicon `.dmg` client for `macOS 14+` alongside Windows `.exe` and `.zip` binaries.
* **Private on-device macOS sandbox:** The desktop app pairs *Sandbox on This Mac* with local `Ollama` inference so screenshots and actions remain on the device.
* **Multi-provider `MLLM` routing (`models.md`):** The `models.md` guide documents cloud providers, local `vLLM` servers, and dedicated visual coordinate models such as `UI-TARS`.
* **Benchmark evaluation harnesses:** Root directories `osworld_setup/`, `scienceboard_setup/`, and `evaluation_sets/` alongside `WAA_setup.md` package reproducible desktop agent benchmark configurations.
* **OSWorld performance baseline:** Upstream reports `72.60%` accuracy on `OSWorld` for Agent S3 and `73%` lower cost on `OSWorld 2.0` for `Sai`.
* **Cross-surface project layout:** Additional directories `integrations/` and `website/` alongside `LESSONS.md` store ecosystem adapters, site assets, and recorded operational notes.
* **Open `Apache-2.0` licensing (`v0.3.21`):** Release `v0.3.21` distributes both the Swift macOS app and Python `gui-agents` runtime under permissive `Apache-2.0` terms.
* **Vision-first screen grounding:** Action executors map multimodal model coordinates to OS pointer and keyboard events instead of native accessibility trees.

```mermaid
flowchart LR
    Goal["Plain-English User Goal"] --> Agent["Agent S v0.3.21 (Swift App / Python gui-agents)"]
    Agent --> Model["Cloud MLLM or Local Ollama"]
    Agent --> Sbx["Sandbox on This Mac / OS Desktop"]
    Sbx --> Act["Click / Type / Scroll + Screen Grounding"]
```

---

## Release Notes and Feature Evolution

* **`v0.3.21` (`2026-12-18`, pushed `2026-12-21`, `13,270` stars, `1,561` forks, `Apache-2.0`):** Active multi-OS computer-use release with native Swift macOS app, Windows portable `.zip`, *Sandbox on This Mac* + local Ollama mode, `agent_s4/`, and low open-issue count (`94`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Model guide:** Documents supported multimodal and local Ollama backends inside `models.md`.
* **Packaging layout:** Organizes desktop UI in `app/`, Python agent framework in `gui_agents/` / `agent_s4/`, and setup guides in `osworld_setup/` and `WAA_setup.md`.

---

## Developer Workflow Analysis

1. **Install desktop or Python package:** Engineer installs the macOS `.dmg`, Windows `.exe`/`.zip`, or PyPI `gui-agents`.
2. **Select private or cloud mode:** Operator picks *Sandbox on This Mac* with local Ollama for offline privacy or attaches a cloud MLLM.
3. **Assign GUI task:** Developer submits a plain-English task spanning ordinary desktop or web applications.
4. **Verify outcome:** User monitors clicks, typing, and scrolling and reviews `LESSONS.md` / evaluation benchmarks (`OSWorld`).

---

## Empirical Metrics and Benchmarks

* **Upstream OSWorld claims (README):** Agent S3 reports `72.60%` on OSWorld; Sai reports topping OSWorld 2.0 at `73%` lower cost (self-reported upstream).
* **Sharbh local RSS/latency:** `Unmeasured` inside Sharbh's harness (Swift + Python runtime).
* **GitHub traction:** `13,270` stars, `1,561` forks, and `94` open issues on `simular-ai/Agent-S` (`Apache-2.0`), release `v0.3.21`.

---

## Security Posture, CVEs, and User Pain Points

* **Broad GUI actuation blast radius:** Clicking and typing across real desktop apps can trigger irreversible actions (payments, deletes, emails) if un-gated.
* **Screen-based prompt injection:** Malicious text inside observed web pages or emails can hijack vision-grounded click sequences.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Split Swift/Python architecture adds packaging complexity; Linux relies on Python `gui-agents` rather than a native binary.

---

## Architectural Trade-offs and Limitations

* **Pixel grounding vs accessibility trees:** Visual screen-clicking handles arbitrary legacy apps, yet is slower and more brittle than `AccessKit` accessibility-tree diffs where available.
* **Swift + Python vs pure Rust:** Two-language stack prevents sharing Sharbh's single-binary cross-OS `srx-computer` core cleanly.
* **General desktop automation vs coding ADE:** Lacks `SCIP`/`LSP` indexing, CoW Git worktrees, and `Refinery` merge queues.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`13,270` stars), active `v0.3.21` releases, low open-issue count (`94`), private local Ollama macOS sandbox, and top self-reported OSWorld accuracy.
* **Weaknesses:** Split Swift/Python stack, pixel-clicking fragility vs accessibility trees, and Linux second-class installer parity.
* **Opportunities:** Validates offering a private on-device sandbox mode and OSWorld evaluation loop inside Sharbh's pure-Rust `srx-computer`.
* **Threats:** Un-gated GUI agents risk catastrophic unintended clicks without strict `Cedar` blast-radius confirmation.

---

## Competitive Positioning and TCO

| Dimension | Agent S (`v0.3.21`) | Sharbh `srx-computer` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Swift app + Python `gui-agents` | Pure-Rust `srx-computer` |
| UI grounding | Vision screenshot grounding | `AccessKit` tree diffs first + vision fallback |
| Isolation mode | *Sandbox on This Mac* | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Local inference | Local Ollama option | Native `srx-llm` local routing |
| Audit trail | Local run logs | Signed `srx-audit.db` action receipts |

* **Operational TCO:** Building `srx-computer` in pure Rust with `AccessKit`-first grounding delivers faster, cross-OS automation with zero Swift/Python split.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **QA engineer:** Wants automated end-to-end testing across real desktop and web apps with private on-device execution.
* **Privacy operator:** Wants local sandbox isolation paired with local Ollama so screenshots never leave the laptop.
* **Security team:** Needs explicit confirmation cards and action audit receipts before any agent clicks destructive UI controls.
* **Switching costs:** Low; evaluation suites (`OSWorld`) and task prompts transfer cleanly to `srx-computer`.

---

## STRIDE Threat Model

| Category | Risk in Agent S (`v0.3.21`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Pop-up dialog tricks agent into clicking confirm | Verify window focus and origin via `AccessKit` |
| **Tampering** | Indirect prompt injection inside observed webpage | Frame screen OCR/DOM text as untrusted data |
| **Repudiation** | Rapid GUI clicks obscure which step failed | Record timestamped receipts in `srx-audit.db` |
| **Information Disclosure** | Screenshots sent to cloud MLLM leak secrets | Default to local mode + redact sensitive fields |
| **Denial of Service** | Stuck click loop drains model budget | Hard step and budget circuit breakers in `srxd` |
| **Elevation of Privilege** | Full desktop control reaches password managers | Isolate inside sandbox; deny sensitive app windows |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent clicks destructive button (delete/send) | Irreversible external action | Critical | Blast-radius classifier | Require human confirm for risky UI actions |
| Screen prompt injection hijacks clicks | Unauthorized desktop actions | Critical | Taint check | Separate visual text from system instructions |
| Minor UI shift breaks pixel coordinates | Wrong click target | Medium | `AccessKit` diff check | Prefer semantic accessibility tree targets |
| Cloud MLLM receives sensitive desktop window | Confidential data leak | High | Window allowlist | Keep default on-device or blocklist secret apps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, privacy-minded macOS/Windows power users, and computer-use researchers who automate desktop and web apps. |
| **Positioning & Messaging** | Open `Apache-2.0` computer-use agent (`v0.3.21`) that pairs top self-reported `OSWorld` scores (`72.60%` for Agent S3) with private local Ollama execution. |
| **Distribution & Acquisition Channels** | GitHub (`simular-ai/Agent-S`, `13,270` stars, `1,561` forks, `94` open issues), `simular.ai` website, macOS `.dmg`, Windows `.exe`/`.zip`, and PyPI `gui-agents`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` desktop apps and Python framework (`Undisclosed` paid enterprise plans on `simular.ai`); users supply cloud MLLM keys or local Ollama. |
| **Sales Motion & Adoption Loop** | Zero-config macOS `.dmg` or PyPI install, test *Sandbox on This Mac* with local Ollama, benchmark via `osworld_setup/`, and deploy desktop workflows. |
| **Ecosystem, Partnerships & Moats** | `OSWorld`/`WAA` benchmark leadership (where `Sai` reports `73%` lower cost on `OSWorld 2.0`) and native Swift macOS packaging build strong developer trust. |
| **Retention, Expansion & Risks** | Low open-issue count (`94`) and local Ollama privacy retain users; split Swift/Python codebase, second-class Linux parity, pixel-click fragility, and un-gated GUI blast radius slow enterprise rollout. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target cross-OS QA teams and security reviewers blocked by Agent S's Swift/Python split, Linux Python-only packaging, brittle pixel coordinates, or un-gated screen actions.
* **Migration & proof-of-value motion:** Port `OSWorld` automation suites to `MIT` pure-Rust `srx-computer`. Combine `AccessKit`-first semantic tree diffs with vision fallback, `srx-llm` local routing, `Cedar` blast-radius confirm cards, and `srx-audit.db` receipts (`ADR-0007`).
* **Crisp counter-messaging:** Market Sharbh as single-binary cross-OS GUI automation across Linux, macOS, and Windows with semantic speed and fail-closed secret-app blocklists.

---

## How Sharbh Surpasses or Uses This

### What Makes Agent S Effective Today

* Combines `Apache-2.0` licensing (`13,270` stars, `v0.3.21`), active development, native macOS/Windows packaging, private *Sandbox on This Mac* + Ollama mode, and leading self-reported OSWorld performance (`72.60%` for Agent S3).

### How Sharbh Outperforms or Uses It

* **Pure-Rust cross-OS parity:** Replaces the Swift/Python split with a unified pure-Rust `srx-computer` engine spanning Linux, macOS, and Windows.
* **`AccessKit`-first grounding:** Queries semantic accessibility trees first for deterministic speed, falling back to vision only when needed.
* **Safety-gated actuation:** Enforces `Cedar` confirmation cards, secret-app blocklists, and `srx-audit.db` receipts on every GUI step (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Split Swift desktop and Python framework runtimes.
* Un-gated pixel-clicking automation lacking deterministic accessibility verification.
* Sending raw full-desktop screenshots to cloud models without sensitive-app blocklists.

---

## Primary Sources

* [simular-ai/Agent-S Repository (Apache-2.0)](https://github.com/simular-ai/Agent-S)
* [Simular Website (simular.ai)](https://www.simular.ai)
* [simular-ai/Agent-S Releases](https://github.com/simular-ai/Agent-S/releases)
* [simular-ai/Agent-S README](https://github.com/simular-ai/Agent-S/blob/main/README.md)

---

## Cross-References

* [OSWorld Dossier](../osworld/README.md)
* [Cua Dossier](../cua/README.md)
* [LongHorizon-Harness Dossier](../longhorizon-harness/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
