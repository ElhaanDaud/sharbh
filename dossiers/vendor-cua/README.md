# Anthropic Computer Use / OpenAI CUA

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Anthropic Computer Use](https://docs.anthropic.com/en/docs/agents-and-tools/computer-use) | [OpenAI CUA Sample](https://github.com/openai/openai-cua-sample-app) | [Claude Quickstarts](https://github.com/anthropics/claude-quickstarts)
* **Access & License:** Sample demos **MIT** (`anthropics/claude-quickstarts`, `openai/openai-cua-sample-app`); underlying frontier models, APIs, and hosted execution **Proprietary**
* **Language / Stack:** **Python** reference loops, Docker / X11 / VNC or Playwright browser containers, and cloud vision-action APIs (OpenAI Responses API, Anthropic Messages API)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Anthropic Computer Use / OpenAI CUA**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openai/openai-cua-sample-app` | SPDX `MIT` | stars `1,953` | pushed `2026-10-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python sample scripts launch headless Docker/X11 or Playwright action loops. |
| **TUI** | None | Visual GUI automation requires screenshot streams rather than terminal buffers. |
| **Desktop GUI** | Partial | Operates target desktop GUIs inside isolated `X11`/`VNC` containers. |
| **IDE** | Partial | Embedded as tool loops inside broader IDE or agent harnesses (such as `Claude Code`). |
| **Web** | Full | Primary OpenAI `CUA` / Operator lineage targets browser DOM and screenshot automation. |
| **Mobile** | None | No official native mobile host control loop ships in core samples. |
| **Tablet** | None | Not supported as a primary authoring target. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Consolidated vendor products:** OpenAI folded Operator into the `Responses API`; Google retired standalone **Project Mariner** in favor of Chrome/Gemini native tasks.
* **Containerized `X11`/`VNC` harness:** Anthropic's `computer-use-demo` runs `Xvfb`, a window manager, and `noVNC` inside Docker to isolate mouse and keyboard input.
* **Action-space primitives:** Both loops emit normalized pixel actions (`click`, `double_click`, `drag`, `scroll`, `type`, `key`) paired with post-action screenshots.
* **Zoom / high-res cropping:** Newer Anthropic tool revisions crop and zoom into dense UI regions for reading small text and icons.

---

## Core Concepts & Technical Mechanisms

* **Screenshot-reason-act loop:** Captures a `PNG` framebuffer, sends it to a vision model, runs one `mouse`/`keyboard` action, and re-captures state.
* **RL-based GUI grounding:** Trains frontier models on pixel-to-widget alignment across desktop `OS` windows and multi-tab `browser` UIs.
* **Human-in-the-loop (`HITL`) gates:** Pauses execution before sensitive flows (`payments`, `logins`, destructive deletes) for manual confirmation.
* **Provider-bound tool schemas:** Couples action signatures and image scaling math directly to `Anthropic` `Messages API` or `OpenAI` `Responses API`.
* **Containerized `Xvfb` isolation:** Runs `X11`, window manager, and `noVNC` inside `Docker` so actions stay off the host desktop.
* **Normalized coordinate space:** Emits `click`, `double_click`, `drag`, `scroll`, `type`, and `key` events independent of screen DPI.
* **Region zoom & cropping:** Magnifies dense UI sub-regions before predicting click targets on small controls or tables.
* **Browser DOM + vision pairing:** Combines `Playwright` browser containers with screenshot feedback across OpenAI `CUA` sample loops.
* **Retiring standalone wrappers:** Market shifted from standalone apps (`Project Mariner`) to native cloud `API` tool primitives.
* **Pixel-first cost trade-off:** Repeated high-resolution frames burn far more tokens and seconds than structured `AccessKit` or `CDP` queries.

```mermaid
flowchart LR
    Screen["X11 / VNC / Browser Screenshot"] --> Model["Cloud Vision-Action API"]
    Model --> Gate["HITL / Domain Safety Check"]
    Gate --> Action["Click / Drag / Type / Key Action"]
    Action --> Sandbox["Docker / Playwright Sandbox"]
    Sandbox --> Screen
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Early `2024` demo launch** | Published `computer-use-demo` (`Xvfb`/`noVNC`) and `OSWorld` baselines (`15-22%`). | Validated screenshot-driven desktop automation inside containers. |
| **OpenAI Operator → `Responses API`** | Folded standalone Operator workflows into native `Responses API` `CUA` primitives. | Concentrated GUI loops inside single-vendor cloud APIs. |
| **Google `Project Mariner` retirement** | Discontinued standalone wrapper in favor of Chrome/Gemini native tasks. | Showed high churn risk on proprietary single-vendor browser agents. |
| **High-res zoom revisions (`2026`)** | Added region zoom/cropping for dense UI targets. | Improved targeting accuracy without solving pixel-loop cost or latency. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `Docker` + `Xvfb` + `noVNC` env | Container | Sets display dimensions, VNC ports, and sandbox limits for sample loops. |
| `Anthropic` / `OpenAI` API keys | Process env | Authenticates cloud vision-action calls inside Python sample runners. |
| `HITL` confirmation prompts | Loop policy | Halts execution before payments, logins, or irreversible actions. |
| **Unified local config schema** | None | Each vendor defines distinct proprietary API request schemas. |

---

## Developer Workflow Analysis

1. **Boot isolated GUI container:** Operator starts `Docker`/`Xvfb`/`noVNC` or `Playwright` so clicks stay away from the host desktop.
2. **Capture framebuffer:** Runner takes a `PNG` screenshot of the target app or browser tab.
3. **Call vision-action API:** Cloud model predicts pixel coordinates and emits `click`, `drag`, `type`, or `key` actions.
4. **Pause on `HITL` gate:** Sensitive screens (logins, deletes, payments) wait for manual user approval.
5. **Re-capture and verify:** Loop takes another screenshot to confirm the UI changed as intended.

---

## Empirical Metrics and Benchmarks

* **`OSWorld` progression:** Early 2024 baseline lab scores sat around `15-22%`; December 2026 frontier scores vary by scaffold (`Unmeasured` inside Sharbh CI).
* **Action-step latency:** Full screenshot upload plus cloud reasoning takes seconds per click versus millisecond `AccessKit`/`CDP` queries (`Unmeasured`).
* **Token cost per task:** Repeated high-resolution frames burn orders of magnitude more tokens than structured DOM trees (`Unmeasured`).
* **Sample runtime RSS:** Python plus `Docker`/`Xvfb`/`Playwright` footprint relative to native Rust remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via pixels:** Malicious text on untrusted pages or docs steers agents into unintended clicks or data leaks.
* **Host mouse/keyboard blast radius:** Running `CUA` loops outside containers exposes password managers, open apps, and terminals.
* **Brittle pixel targeting:** DPI scaling, window resizing, font shifts, and JS popups break coordinate actions silently.
* **Full-screen data egress:** Uploading unredacted desktop frames leaks unrelated notifications, tabs, and secrets to cloud providers.
* **Vendor product churn:** Retirements such as `Project Mariner` hurt teams locked to single-vendor wrappers.
* **CVE record:** No verified composite CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Automates legacy desktop apps and canvas UIs lacking APIs or CLIs; `MIT` sample demos teach container + `HITL` patterns. |
| **Weaknesses** | Slow, high-token pixel loop; brittle coordinates; pixel-based prompt injection; unredacted screenshot egress; vendor API lock-in. |
| **Opportunities** | Combining structured `AccessKit`/`CDP` trees first with vision fallback cuts cost and latency while keeping full app reach. |
| **Threats** | Provider-neutral pure-Rust harnesses (`srx-verify`/`srx-browser`) outperform cloud-only pixel loops inside microVMs. |

### Strategic Takeaways

* Prefer structured `CLI`, `MCP`, `CDP`, and `AccessKit` trees first; escalate to screenshot vision only when structured trees fail.
* Confine every GUI loop inside Tier 1 microVMs or isolated browser profiles with redacted capture and `TrustRank` taint tags.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Anthropic / OpenAI `CUA`** | `MIT` Python demos; Proprietary APIs | Heavy `Docker`/`Xvfb` + cloud frames (`Unmeasured` RSS); zero offline mode | High per-step vision token cost; vendor API lock-in |
| **Standalone `Project Mariner`** | Proprietary (retired) | Cloud browser wrapper | Discontinued product churn cost |
| **Sharbh (`srx-verify` + `srx-browser`)** | Pure-Rust **`MIT`** runtime | `AccessKit`/`CDP` first, vision fallback; full `Airgap-Local` with `srx-llm` | Zero license cost; drastically lower token spend |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **QA automation engineer** | Verify legacy desktop and browser flows end to end reliably. | Low switching cost: switch brittle pixel scripts to `AccessKit`/`CDP` assertions in `srx-verify`. |
| **Security-conscious operator** | Automate untrusted web tasks without exposing host desktop apps. | Strong push off host `CUA` demos toward microVM-confined `srx-browser` profiles. |
| **Cost-focused AI platform lead** | Cut vision-token bills on repeatable multi-step GUI workflows. | High incentive to migrate off pixel-every-step loops to structured tree-first actions. |

---

## STRIDE Threat Model

| Threat | Mechanism in Vendor CUA | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Phishing UI dialogs mimic trusted confirmation prompts in screenshots. | Match verified app identities and `AccessKit` origins in `srx-browser`. |
| **Tampering** | Malicious pixel text triggers indirect prompt injection inside vision loops. | Tag all screen/DOM text as untrusted data under `TrustRank`. |
| **Repudiation** | Unlogged mouse clicks leave zero auditable intent trail. | Record structured actions and approvals inside `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Full-screen uploads leak unrelated desktop tabs and notifications. | Redact captures and isolate target windows inside Tier 1 microVMs. |
| **Denial of Service** | High-token screenshot loops burn API budgets on stuck popups. | Enforce step caps and SQLite spend circuit breakers in `srx-llm`. |
| **Elevation of Privilege** | Uncontained host mouse/keyboard control reaches shells and keychains. | Gate shell/login/external writes behind `Cedar` + mandatory `HITL`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Pixel prompt injection clicks delete/pay** | Critical | Medium | `TrustRank` / `HITL` gate | Require explicit user confirmation on high-`ActionRisk` actions. |
| **Window resize breaks coordinate click** | Medium | High | Post-action diff | Prefer semantic `AccessKit`/`CDP` selectors over pixel coordinates. |
| **Screenshot leaks secret notification** | High | Medium | Redaction filter | Capture only the isolated microVM/browser surface. |
| **Vendor deprecates wrapper API** | Medium | High | API deprecation | Keep `srx-verify` provider-neutral across local and BYOK models. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, AI platform teams, and enterprise operators who automate legacy desktop GUIs or browser flows without native APIs. |
| **Positioning & Messaging** | Frontier cloud vision-action APIs (`Anthropic Messages API`, `OpenAI Responses API`) paired with `MIT` Python `Docker`/`Xvfb`/`noVNC` and `Playwright` demos. |
| **Distribution & Acquisition Channels** | Vendor API docs (`docs.anthropic.com`, `openai.com`), GitHub samples (`openai/openai-cua-sample-app`, `1,953` stars; `anthropics/claude-quickstarts`), and built-in browser tasks. |
| **Pricing, Packaging & Monetization** | `MIT` Python demos that drive proprietary per-token and per-image cloud API bills (`Undisclosed` task costs; standalone `Project Mariner` retired). |
| **Sales Motion & Adoption Loop** | Developers clone `MIT` sample containers to test pixel-based GUI tasks and convert directly into metered cloud vision-action API spend. |
| **Ecosystem, Partnerships & Moats** | RL-trained frontier vision models, region zoom/cropping, and vendor consolidation that folds Operator into `Responses API` and Mariner into Chrome/Gemini. |
| **Retention, Expansion & Risks** | High token cost, slow per-click latency, DPI coordinate fragility, unredacted screen egress, pixel prompt injection, and wrapper retirement hurt retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win teams who burn cloud vision tokens on slow pixel loops. Also target teams exposed to unredacted screen egress, DPI click drift, and retired vendor wrappers.
* **Concrete migration & proof-of-value motion:** Migrate GUI QA to `srx-verify` and `srx-browser` (`FF-QA-001`, `ADR-0001`, `ADR-0002`) with fast `CLI`, `MCP`, `CDP`, and `AccessKit` trees first. Escalate to local (`srx-llm`) or BYOK vision fallback (`ADR-0003`, `ADR-0008`) inside Tier 1 microVMs (`ADR-0004`, `ADR-0006`) with `TrustRank`, `Cedar` + `HITL` (`ADR-0005`, `ADR-0007`), and `srx-audit.db`.
* **Crisp counter-messaging:** Automate legacy GUIs and browsers with sub-second semantic trees first, microVM isolation, redacted captures, and zero single-vendor API lock-in inside a pure-Rust `MIT` runtime.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Operates legacy desktop apps and canvas UIs that lack APIs, CLIs, or MCP servers.
* Establishes clear safety patterns combining container isolation with `HITL` confirmation checkpoints before irreversible actions.

### How Sharbh Outperforms or Uses It

* **Structured-first, vision-fallback (`srx-verify` / `srx-browser`):** Prefers CLI, MCP, CDP, and `AccessKit` semantic trees first (sub-second, low-token), escalating to screenshot GUI grounding only when structured trees fail (`ADR-0001`, `ADR-0002`, `FF-QA-001`).
* **Tiered sandbox confinement:** Runs GUI automation strictly inside Tier 1 microVMs or isolated browser profiles with host egress proxies and redacted screenshot capture (`ADR-0004`, `ADR-0006`).
* **Deterministic `TrustRank` + `Cedar` gates:** Tags all screen text and DOM content as untrusted data and requires confirmation before logins, shell escalations, or external writes (`ADR-0005`, `ADR-0007`).
* **Provider-neutral runtime:** Works across local vision models (`srx-llm`) or any BYOK API inside pure Rust (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never run uncontained screenshot-to-mouse loops directly against the user's live primary desktop.
* Never upload unredacted full-screen captures holding unrelated apps or secrets to cloud APIs by default.
* Never use slow, expensive pixel clicking where `AccessKit`, CDP, or CLI APIs already exist.

---

## Primary Sources

* [Anthropic Computer Use Documentation](https://docs.anthropic.com/en/docs/agents-and-tools/computer-use)
* [anthropics/claude-quickstarts (`computer-use-demo`)](https://github.com/anthropics/claude-quickstarts)
* [OpenAI CUA Sample App](https://github.com/openai/openai-cua-sample-app)
* [OpenAI Operator / CUA Overview](https://openai.com/index/introducing-operator/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [AccessKit Dossier](../accesskit/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
