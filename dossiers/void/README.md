# Void

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [voideditor/void](https://github.com/voideditor/void)
* **Access & License:** Open-source — **`Apache-2.0`** (switched from `MIT`; core `voideditor/void` archived/deprecated by Glass Devtools; GitHub snapshot still reports `MIT` SPDX on legacy metadata)
* **Language / Stack:** **TypeScript**, **Electron** (`Chromium` + `Node.js`) fork of `Code - OSS`, `React` + scoped `Tailwind`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Void**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `voideditor/void` | SPDX `MIT` | release `v0.2.50` | stars `28,678` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Inherited standard `Code - OSS` launcher flags only. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Full | Electron `Code - OSS` fork (`React` + `Tailwind`) for macOS, Windows, Linux. |
| **IDE** | Full | Full forked VS Code workbench (`EditCodeService`, `VoidModelService`). |
| **Web** | None | No hosted browser workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local endpoint bridge:** `node/` IPC transport proxies `Ollama` and `vLLM` URLs without tripping Chromium `CORS` rules.
* **Fork index:** Community continuations track under `https://github.com/voideditor/void-forks`.
* **Inherited flags:** Standard Electron/`Code - OSS` switches (`--disable-extensions`, `--user-data-dir`, `--remote-debugging-port`).

---

## Core Concepts & Technical Mechanisms

Void (`voideditor/void`) built an open-source `Code - OSS` (VS Code) fork positioning itself as a privacy-first Cursor alternative routing requests directly from the desktop client to cloud APIs or local `Ollama` / `vLLM` servers with zero intermediary backend.

* **Direct-to-provider routing:** Calls `Anthropic`, `OpenAI`, `Gemini`, `Grok`, `Ollama`, and `vLLM` straight from user machines using `BYOK` keys or local URLs.
* **`node/` IPC `CORS` bypass:** Routes local endpoint requests through VS Code's `node/` process to bypass `Chromium` workbench `CSP`/`CORS` restrictions.
* **Streaming diff engine (`EditCodeService`):** Applies token-by-token inline edits as live red/green diffs directly inside editor buffers.
* **Model abstraction (`VoidModelService`):** Normalizes provider configs, `FIM` autocomplete, and chat parameters inside the forked workbench.
* **Full `VS Code` compatibility:** Preserves themes, keybindings, terminal settings, and extension marketplace support inherited from `Code - OSS`.
* **Agentic multi-file chat mode:** Executes multi-file edits and terminal tool commands with rollback checkpoint snapshots.
* **Embedded `React` + `Tailwind` UI:** Mounts custom sidebars and diff chrome cleanly inside `Code - OSS` workbench views.
* **Independent build/signing pipeline:** Maintains custom `GitHub Actions` workflows for `Electron` packaging, code signing, and auto-updates.
* **Archival & community fork ecosystem:** Glass Devtools halted core official feature work, spawning tracked community continuations (`voideditor/void-forks`).
* **Zero intermediary SaaS telemetry:** Keeps prompt payloads strictly between the developer's workstation and the selected provider endpoint.

```mermaid
flowchart LR
    UI["Code - OSS Workbench (React + Tailwind)"] --> Edit["EditCodeService (Streaming Diffs)"]
    UI --> Model["VoidModelService (BYOK / FIM)"]
    Model --> IPC["node/ IPC Bridge (CORS/CSP Bypass)"]
    IPC --> Cloud["Anthropic / OpenAI / Gemini / Grok"]
    IPC --> Local["Local Ollama / vLLM"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.48` (verified `2026-12-20`, `28,680` stars):** Popularized zero-proxy direct routing (`BYOK` / `Ollama` / `vLLM`), `EditCodeService` streaming diffs, and `VoidModelService` inside a forked `Code - OSS` shell.
* **Maintainer pivot:** Glass Devtools halted official core feature work, shifting community continuation tracking to `voideditor/void-forks`.
* **License transition note:** GitHub SPDX still displays legacy `MIT` metadata while project history moved toward `Apache-2.0`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Service | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `VoidModelService` | Provider | `BYOK`, `FIM`, local `Ollama`/`vLLM` | Pure-Rust `srx-llm` router |
| `EditCodeService` | Editor | Token-streaming inline red/green diffs | Native `srx-editor` + `srx-ui` |
| `node/` IPC bridge | Transport | Bypasses Chromium `CSP`/`CORS` | Zero-Chromium direct native `HTTP` |
| `--disable-extensions` | CLI | Inherited `Code - OSS` switch | Clean single-binary `srx` |
| `voideditor/void-forks` | Ecosystem | Community fork tracker post-hiatus | First-party maintained `MIT` core |

---

## Developer Workflow Analysis

1. **Install & configure keys:** Developer installs the forked `Code - OSS` desktop app and adds `BYOK` keys or local `Ollama`/`vLLM` URLs.
2. **Stream edits:** `VoidModelService` routes calls over `node/` IPC while `EditCodeService` renders live red/green inline diffs.
3. **Track updates:** After core maintainer hiatus, users monitor fragmented community forks (`void-forks`) for upstream `Chromium`/VS Code patches.
4. **Sharbh approach:** Owns compact pure-Rust `ropey` + `tree-sitter` editor internals (`srx-editor`), direct `srx-llm` routing, and OS sandboxing with zero VS Code rebase debt.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Holds `28,680` GitHub stars with release `v0.2.48` (latest repo metadata push `2026-12-20`).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, typing-latency, or cold-start comparison against native Rust editors (`Unmeasured` Electron multi-process RAM vs. `<50 MB` `srxd`).
* **Maintenance note:** Original Glass Devtools team pivoted away from active core roadmap, fragmenting maintenance across `void-forks`.

---

## Security Posture, CVEs, and User Pain Points

* **High Electron + `Code - OSS` rebase tax (pain point):** Hard-forking VS Code requires rebasing every upstream `Chromium`, `Node.js`, and security update manually.
* **Heavy multi-process RAM footprint (pain point):** `Chromium` renderer, GPU process, `node/` IPC, and extension hosts consume hundreds of megabytes at idle.
* **Core maintainer hiatus & fork drift:** Fragmentation across `void-forks` blurs which branch carries timely `Chromium`/VS Code CVE patches.
* **No kernel-level sandbox or `Cedar` policy:** Agent terminal commands execute under standard user permissions without `Landlock` or microVM isolation.
* **License metadata mismatch:** GitHub SPDX still displays `MIT` while project history transitioned toward `Apache-2.0`, creating compliance-audit friction.
* **CVEs and advisories:** Inherits upstream `Chromium`/`Electron`/`Code - OSS` advisory surface (`Unmeasured` patch lag across community forks).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`28,680` stars, `v0.2.48`); transparent zero-proxy direct `BYOK`/`Ollama`/`vLLM` routing; crisp `EditCodeService` streaming inline diffs. |
| **Weaknesses** | Hard-forked `Code - OSS` / `Electron` rebase debt; heavy idle RAM; core maintainer hiatus spawning fragmented `void-forks`; no kernel sandboxing; SPDX drift. |
| **Opportunities** | Preserving direct zero-proxy routing and token-streaming diffs natively inside `srx-llm` + `srx-editor` + `srx-ui` with zero Chromium tax. |
| **Threats** | Delayed `Chromium`/`VS Code` CVE fixes across fragmented community forks and accidental compliance confusion from `MIT`/`Apache-2.0` metadata mismatch. |

### Strategic Takeaways

* **SO:** Connect `srx-llm` directly to cloud and local engines with zero Chromium `CORS` workarounds (`FF-EDT-002`).
* **WO:** Render token-streaming inline diffs natively inside `ropey` + `tree-sitter` `srx-editor` without maintaining a multi-million-line VS Code fork.
* **ST:** Keep `voideditor/void` and `void-forks` excluded from Sharbh's Cargo graph and dependencies (`ADR-0001`, `ADR-0006`).
* **WT:** Back agent terminal commands with fail-closed `Cedar` policies and `srx-sandbox` OS confinement.

---

## Competitive Positioning and TCO

| Dimension | `Void` (`Code - OSS` Fork) | `Cursor` (Proprietary) | `Sharbh` (`srx-editor`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` / legacy `MIT` | Proprietary SaaS | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | Multi-process `Electron` | Multi-process `Electron` | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Local `Ollama`/`vLLM` | Cloud-dependent | Full `AirgapLocal` default | Local-first |
| **Rebase / CVE Tax** | High (manual VS Code rebase) | Vendor-managed | Zero (first-party Rust) | Compact core |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Privacy-First Dev** | Route prompts directly with zero proxy. | `void-forks` fragment security patches. | Low; keep standard `BYOK` keys. | Direct `srx-llm` + `AirgapLocal`. |
| **Low-RAM Engineer** | Get fast streaming inline diffs. | `Electron` + `node/` IPC bloats RAM. | Low; standard repo files. | Native `ropey` `srx-editor`. |
| **Security Lead** | Sandbox agent terminal commands. | Commands run under bare user perms. | Zero; fail-closed default. | `Cedar` + `srx-sandbox` isolation. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious fork in `void-forks` mimics official build. | GitHub link index only. | Signed releases + single official repo. |
| **Tampering** | Agent command edits outside intended task scope. | Checkpoint rollback UX. | CoW worktree + `srx-sandbox` jail. |
| **Repudiation** | Disputed multi-file edit or shell run. | Local editor undo stack. | Signed `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | `node/` IPC proxy hits unintended internal URL. | Direct user config. | SSRF-guarded egress proxy in `srxd`. |
| **Denial of Service** | Unbounded `Electron` tabs starve laptop RAM. | Manual closure. | Compact pure-Rust `srx-editor` + `srxd`. |
| **Elevation of Privilege** | Unpatched `Chromium` RCE via webview/ext. | Community fork rebases. | Zero Chromium/Electron in Sharbh. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Missed `Chromium`/`VS Code` CVE patch** | Critical | High | Host compromise | Fork lag check | Drop Electron fork; use native Rust. |
| **Fragmented `void-forks` maintenance** | High | High | Broken extensions / bugs | Issue tracker | First-party maintained `MIT` core. |
| **Unconfined agent terminal command** | High | Medium | Host file/secret loss | Post-run diff | Default-deny `srx-sandbox` + `Cedar`. |
| **High idle RAM across multi-process shell** | Medium | High | Slow workstation UX | RSS monitor | `<50 MB` `srxd` + native `srx-ui`. |
| **SPDX `MIT` vs `Apache-2.0` confusion** | Low | Medium | Compliance audit delay | License review | Automated `cargo-deny` allowlist. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused individual developers and teams who want a `BYOK` or local-model Cursor alternative inside a `Code - OSS` desktop shell. |
| **Positioning & Messaging** | Positioned (`28,678` stars, `v0.2.50`) as the open-source, zero-proxy editor that routes prompts directly to cloud APIs, `Ollama`, or `vLLM`. |
| **Distribution & Acquisition Channels** | Distributed through `voideditor/void` GitHub releases, signed Electron desktop builds, and post-hiatus community forks tracked in `voideditor/void-forks`. |
| **Pricing, Packaging & Monetization** | Offered free desktop installers (`$0` license, `BYOK` provider spend) with zero mandatory vendor proxy or paid SaaS seat tier (`Undisclosed` revenue model). |
| **Sales Motion & Adoption Loop** | Acquired users via VS Code extension parity and `EditCodeService` inline diffs before Glass Devtools halted core work and fragmented maintenance. |
| **Ecosystem, Partnerships & Moats** | Relied on VS Code marketplace compatibility, `node/` IPC `CORS` workarounds for local models, and strong open-source momentum (`28,678` stars). |
| **Retention, Expansion & Risks** | Retention suffers from maintainer hiatus, delayed `Chromium`/`Code - OSS` CVE rebases across `void-forks`, heavy Electron RAM, and `MIT`/`Apache-2.0` SPDX drift. |

### Sharbh Counter-GTM Playbook

* Target `void` and `void-forks` users exposed to unpatched `Chromium`/`Code - OSS` CVEs, maintainer fragmentation, and `MIT` versus `Apache-2.0` SPDX compliance friction (`ADR-0001`, `ADR-0006`).
* Migrate `BYOK` keys and local `Ollama`/`vLLM` workflows directly onto zero-proxy `srx-llm` routing (`FF-EDT-002`). Render token-streaming diffs natively in `ropey` + `tree-sitter` `srx-editor` and `srx-ui` (`<50 MB` `srxd`, `ADR-0002`, `ADR-0004`).
* Exclude all `void` and `Code - OSS` code from Sharbh's `MIT` Cargo graph. Enforce fail-closed `Cedar` + `srx-sandbox` isolation and signed `srx-audit.db` logs (`ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers want transparent direct-to-provider routing (`Ollama`/`vLLM`/BYOK) with zero mandatory vendor proxy backend.
* Showed crisp token-streaming inline diffs (`EditCodeService`) inside an open editor.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `voideditor/void` and its Electron forks completely from its `MIT` workspace and Cargo graph (`ADR-0001`, `ADR-0006`).
* **Pure-Rust direct routing & streaming diffs:** `srx-llm` connects directly to cloud and local engines with zero Chromium CORS hacks, while `srx-editor` + `srx-ui` render token-streaming diffs natively in Rust (`ADR-0002`, `ADR-0004`, `FF-EDT-002`).
* **Zero rebase drag:** Owns compact `ropey` + `tree-sitter` editor internals instead of maintaining a multi-million-line VS Code fork (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Hard-forking Electron/`Code - OSS` and inheriting ongoing Chromium rebase and CVE debt.
* Depending on fragmented community forks following core maintainer wind-down.

---

## Primary Sources

* [voideditor/void GitHub repository](https://github.com/voideditor/void)
* [voideditor/void-forks community tracker](https://github.com/voideditor/void-forks)
* [Void official archive overview](https://voideditor.com)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [PearAI Dossier](../pearai/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
