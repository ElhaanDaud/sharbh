# Continue

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [continuedev/continue](https://github.com/continuedev/continue)
* **Access & License:** Open-source **`Apache-2.0`** (discontinued / read-only after **Cursor / Anysphere acquisition in June 2026**)
* **Language / Stack:** **TypeScript** `VS Code` / `JetBrains` extension + **`cn` CLI** + declarative **YAML** config layer
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Continue**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `continuedev/continue` | SPDX `Apache-2.0` | release `v2.0.0-vscode` | stars `36,708` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Continue (`continuedev/continue`, `v2.0.0-vscode`) popularized open-source bring-your-own-LLM (`BYOL`) chat, autocomplete, and agent workflows across `VS Code`, `JetBrains`, and the terminal (`cn`) before **Cursor (Anysphere) acquired Continue Dev, Inc. in June 2026**.

* **Declarative YAML config (`config.yaml`):** Standardized team-shareable YAML blocks for cloud APIs, local runtimes (`Ollama`, `LM Studio`, `llama.cpp`), context providers, and MCP tools.
* **Dual IDE extensions:** Delivered chat, inline edit, tab autocomplete, and multi-file agent panels across both `VS Code` and `JetBrains` IDEs.
* **Continue CLI (`cn`):** Added terminal coding agent mode supporting interactive TUI loops and headless CI scripting (`cn -p "prompt"`).
* **Continue Hub (`hub.continue.dev`):** Operated a shared registry of reusable agent configs, rules, prompts, and workflow templates.
* **Mission Control dashboard:** Explored background "continuous AI" converting `Sentry` alerts, `GitHub` issues, and `Slack` triggers into automated PR tasks.
* **Final `v2.0.0` cleanup:** Stripped anonymous telemetry and hardcoded auth dependencies so the archived codebase runs cleanly standalone.
* **Local-first model neutrality:** Supported `Anthropic`, `OpenAI`, `DeepSeek`, `Ollama`, and `LM Studio` with zero mandatory Continue cloud inference.
* **Context-provider plugin model:** Unified `@file`, `@codebase`, `@docs`, `@diff`, and MCP resource references inside prompt construction.
* **Post-acquisition read-only freeze:** Cursor acquisition in June 2026 halted independent roadmap evolution, archiving `continuedev/continue`.
* **Rich `Apache-2.0` blueprint:** Leaves a well-documented reference architecture for BYOL configs and IDE extension UX.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (`cn`, archived) | Terminal agent supporting interactive TUI and headless `-p "prompt"` CI mode. |
| TUI | Supported (`cn`, archived) | Interactive terminal session inside `cn`. |
| Desktop GUI | Not shipped | Runs inside `VS Code`/`JetBrains` hosts or terminal. |
| IDE | Primary (archived) | `VS Code` (`v2.0.0-vscode`) and `JetBrains` plugins. |
| Web | Hub / Mission Control (legacy) | `hub.continue.dev` registry and continuous-AI dashboard. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI flags:** `cn -p "<prompt>"` executes headless CI automation sharing the same `config.yaml` schema as IDE extensions.
* **Config paths:** Stores declarative YAML models, rules, and MCP servers under `~/.continue/config.yaml`.
* **Post-acquisition note:** `v2.0.0` removed legacy hosted auth and telemetry hooks before repository freeze.

---

## Architecture

```mermaid
flowchart LR
    YAML["Declarative config.yaml (Models / Rules / MCP)"] --> Ext["VS Code & JetBrains Extensions (Archived)"]
    YAML --> CLI["Continue CLI cn (TUI / -p Headless)"]
    Ext --> Core["Shared TypeScript Core (Apache-2.0)"]
    CLI --> Core
    Core --> LLMs["Cloud APIs / Ollama / LM Studio / llama.cpp"]
    Core --> Hub["Legacy Hub & Mission Control"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.0-vscode` (`pushed 2026-12-19`, `36,699` stars, `Apache-2.0`, `Disqualified`):** Stripped anonymous telemetry and hardcoded auth dependencies before Cursor (Anysphere) acquired Continue Dev, Inc. in June 2026 and halted independent roadmap updates.
* **Pre-archive multi-surface expansion:** Delivered `VS Code` and `JetBrains` plugins alongside `cn` CLI (`-p "prompt"`), `hub.continue.dev` config sharing, and the `Mission Control` continuous-AI dashboard.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Token | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Declarative config** | `~/.continue/config.yaml` | YAML blocks for models, rules, context providers, and MCP servers | `.srx/config.toml` declarative layers |
| **Local model engines** | `Ollama`, `LM Studio`, `llama.cpp` | Zero-cost offline chat, inline edit, and autocomplete | `srx-llm` local router (`AirgapLocal`) |
| **Cloud providers** | `Anthropic`, `OpenAI`, `DeepSeek` | BYOK endpoints with no mandatory Continue cloud inference | Direct `srx-llm` BYOK + proxy |
| **Context providers** | `@file`, `@codebase`, `@docs`, `@diff` | Unified prompt-context references plus MCP resources | `srx-index` local context retrieval |
| **Headless CLI** | `cn -p "<prompt>"` | Shares `config.yaml` between interactive TUI and CI scripts | `srx run` headless mode |
| **Legacy registry** | `hub.continue.dev` | Shared team registry for configs, rules, and prompts | Git-versioned `.agents/` + `.srx/` |

---

## Developer Workflow Analysis

1. **Declarative setup:** Team writes `~/.continue/config.yaml` listing approved cloud APIs, local runtimes (`Ollama`, `LM Studio`, `llama.cpp`), rules, and MCP tools.
2. **IDE-native loop:** Developer runs chat, inline edit, tab autocomplete, and agent panels inside `VS Code` or `JetBrains` using `@file`, `@codebase`, `@docs`, and `@diff`.
3. **CLI and CI parity:** Developer switches to `cn` TUI interactively or executes `cn -p "<prompt>"` inside headless CI with the same YAML schema.
4. **Clean-room boundary:** Teams study this observable BYOL design while excluding the acquisition-frozen repo from dependencies.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v2.0.0-vscode` holds `36,699` GitHub stars (metadata push `2026-12-19`, post-June 2026 acquisition wind-down).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS comparison against pure-Rust daemons (`unmeasured` TypeScript extension-host RAM footprint vs. `<50 MB` `srxd`).
* **Maintenance inflection:** `0` independent product roadmap after Cursor/Anysphere acquisition in June 2026.

---

## Architectural Trade-offs, Security & User Pain Points

* **Acquisition-frozen repository:** Cursor's June 2026 acquisition ended independent development, leaving new LLM features and CVE patches unmaintained.
* **Extension-host lock-in:** Coupling to `VS Code` and `JetBrains` extension APIs prevents unified native editor buffers, PTY survival, or kernel sandboxing.
* **TypeScript/Node memory footprint:** Adds duplicate extension-host and Node.js memory overhead across every open IDE window.
* **No OS-level sandbox or `Cedar` gate:** Terminal/tool execution relies on host permissions and UI prompts rather than `Landlock`/microVM isolation.
* **Security & CVE posture:** Acquisition-frozen repository receives zero future CVE patches; extension-host and `Node.js` runtime layers carry pain point exposure across open IDE windows (`Unmeasured` post-June 2026 lag).
* **Cloud Hub drift:** Legacy `hub.continue.dev` and Mission Control services reflect pre-acquisition SaaS continuity risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` BYOL blueprint (`36,699` stars, `v2.0.0-vscode`); declarative `config.yaml` shared across `VS Code`, `JetBrains`, and `cn` CLI; zero mandatory cloud inference. |
| **Weaknesses** | Discontinued/read-only after June 2026 Cursor acquisition; `VS Code`/`JetBrains` extension-host lock-in; `TypeScript`/`Node.js` RAM overhead; zero kernel sandboxing. |
| **Opportunities** | Modeling clean declarative `.srx/` provider configs, local engine neutrality, and unified CLI/UI parity inside `<50 MB` pure-Rust `srxd`. |
| **Threats** | Unpatched extension-host CVEs and broken upstream LLM adapters as providers evolve past the June 2026 freeze. |

### Strategic Takeaways

* **SO:** Ship declarative `.srx/config.toml` + `srx-llm` local/BYOK routing natively across all 5 surfaces (`FF-LLM-001`).
* **WO:** Share identical config schemas between interactive `srx` TUI/GUI and headless `srx run` CI automation.
* **ST:** Exclude acquisition-frozen `continuedev/continue` strictly from Sharbh dependencies (`ADR-0001`, `ADR-0006`).
* **WT:** Back every tool/terminal invocation with `Cedar` egress policy and `srx-sandbox` instead of bare IDE host permissions.

---

## Competitive Positioning and TCO

| Dimension | `Continue` (Archived) | `Cursor` (Acquirer SaaS) | `Sharbh` (`srx-llm` + `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (frozen) | Proprietary SaaS | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `VS Code`/`JetBrains` ext host | `Electron` fork | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Local `Ollama`/`llama.cpp` | Cloud-centric | Full `AirgapLocal` default | Local-first |
| **Surface Parity** | IDE ext + `cn` CLI | Desktop IDE | `CLI`/`TUI`/`Desktop`/`Web`/`Mobile` | 5-surface sync |
| **Sharbh Status** | **Disqualified** (frozen) | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **BYOL Developer** | Swap cloud & local models via YAML. | Archived repo freezes adapters. | Low; port YAML rules to `.srx/`. | Native `srx-llm` + `.srx/` config. |
| **CI Automation Eng** | Run headless prompts with same config. | `cn` CLI stops receiving updates. | Low; swap `cn -p` for `srx run`. | Shared `srxd` headless/UI parity. |
| **Security Lead** | Isolate agent tools from host OS. | IDE extension runs with host perms. | Zero; fail-closed default. | `Cedar` + `srx-sandbox` confinement. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue registry template on legacy Hub. | Manual config review. | Git-versioned `.agents/` + `.srx/`. |
| **Tampering** | Untrusted repo `config.yaml` swaps endpoint. | User config path. | Committed-`HEAD` `.srx/` trust gate. |
| **Repudiation** | Disputed headless `cn -p` action in CI. | Stdout logs only. | Signed `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Context provider leaks secret file to API. | Manual ignore rules. | `srx-redact` + `Cedar` egress policy. |
| **Denial of Service** | Extension hosts multiply RAM per window. | Single window limit. | Shared `<50 MB` `srxd` daemon. |
| **Elevation of Privilege** | Unpatched ext host allows ambient shell. | IDE UI prompts. | Kernel `Landlock`/`Seatbelt` sandbox. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Acquisition freeze leaves CVEs unpatched** | High | High | Extension-host exposure | Last active roadmap | Migrate off archived `v2.0.0-vscode`. |
| **Provider API drift breaks adapters** | High | High | Failed model calls | HTTP `400` error | Active pure-Rust `srx-llm` maintenance. |
| **Legacy Hub / Mission Control outage** | Medium | High | Broken shared templates | HTTP `404`/`5xx` | Git-versioned local `.agents/` rules. |
| **Unconfined tool run via IDE host** | Critical | Medium | Host file/secret loss | Post-run diff | Default-deny `srx-sandbox` jail. |
| **Duplicate extension-host RAM bloat** | Medium | High | Slow multi-window IDE | RSS monitor | One `<50 MB` `srxd` for all surfaces. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Pre-acquisition enterprise and BYOL teams running `VS Code` or `JetBrains` extensions plus headless `cn -p` CI workflows over `Ollama` or cloud APIs. |
| **Positioning & Messaging** | Built `36,708` stars (`v2.0.0-vscode`) as the standard open `Apache-2.0` BYOL assistant (`config.yaml`), `hub.continue.dev` registry, and `Mission Control` continuous AI. |
| **Distribution & Acquisition Channels** | Distributed via `VS Code` Marketplace, `JetBrains` plugin repository, `continuedev/continue` GitHub, and `cn` CLI before the June 2026 Cursor (`Anysphere`) acquisition. |
| **Pricing, Packaging & Monetization** | Core extensions and `cn` CLI shipped free under `Apache-2.0` (`$0`), paired with `hub.continue.dev` and `Mission Control` SaaS before `v2.0.0` stripped auth and telemetry. |
| **Sales Motion & Adoption Loop** | Bottom-up `VS Code`/`JetBrains` installs converted teams via shareable `config.yaml` and `hub.continue.dev` blocks until acquisition halted independent roadmap growth. |
| **Ecosystem, Partnerships & Moats** | Held strong model neutrality (`Anthropic`, `OpenAI`, `DeepSeek`, `Ollama`, `LM Studio`, `llama.cpp`) and `MCP` adapters, now frozen read-only post-acquisition. |
| **Retention, Expansion & Risks** | Discontinued status leaves zero CVE patches, drifting LLM provider adapters, extension-host RAM bloat, and host-permission security gaps. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Lead with eliminating acquisition-freeze risk, unpatched `Node.js`/extension-host CVEs, and broken upstream LLM adapters in read-only `v2.0.0-vscode`.
* **Migration to `MIT` Sharbh crates:** Port `~/.continue/config.yaml` model lists and MCP servers cleanly into `.srx/config.toml` (`FF-LLM-001`), replacing `cn -p` with `srx run`, `srx-llm` local/BYOK routing, `srx-index`, `srx-redact`, and `<50 MB` `srxd` across five surfaces (`ADR-0001`–`ADR-0008`).
* **Auditability & governance messaging:** Move off acquisition-frozen IDE extension hosts onto `MIT` pure-Rust Sharbh with `Cedar` egress policies, `srx-sandbox` OS jails, and signed `srx-audit.db` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Standardized clean declarative BYOL YAML configs, IDE-agnostic MCP wiring, and shared IDE/CLI (`cn -p`) automation patterns under `Apache-2.0`.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes the acquisition-frozen TypeScript extension completely from its `MIT` workspace and dependencies (`ADR-0001`, `ADR-0006`).
* **Native declarative `.srx/` & `srx-llm`:** Models provider, local-engine (`mistral.rs`, `Candle`, `mlx-lm`, `Ollama`, `llama-server`), and MCP config natively in Rust under `Cedar` egress policy (`ADR-0002`, `ADR-0004`, `FF-LLM-001`).
* **Unified daemon across 5 surfaces:** Replaces fragmented extension hosts with one `<50 MB` `srxd` feeding CLI, TUI, desktop GPU, web, and mobile clients (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on discontinued, acquisition-frozen extension repositories.
* Splitting core agent, PTY, VCS, and editor state across separate IDE extension hosts.

---

## Primary Sources

* [continuedev/continue GitHub repository](https://github.com/continuedev/continue)
* [Continue CLI official documentation](https://docs.continue.dev/cli/overview)
* [Continue v2.0.0 release page](https://github.com/continuedev/continue/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Void Dossier](../void/README.md)
* [PearAI Dossier](../pearai/README.md)
* [Design Directory Index](../README.md)
