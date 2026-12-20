# Void

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [voideditor/void](https://github.com/voideditor/void)
* **Access & License:** Open-source — **`Apache-2.0`** (switched from `MIT`; core `voideditor/void` archived/deprecated by Glass Devtools; GitHub snapshot still reports `MIT` SPDX on legacy metadata)
* **Language / Stack:** **TypeScript**, **Electron** (`Chromium` + `Node.js`) fork of `Code - OSS`, `React` + scoped `Tailwind`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Void**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `voideditor/void` | SPDX `MIT` | release `v0.2.48` | stars `28,680` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Void (`voideditor/void`) built an open-source `Code - OSS` (VS Code) fork positioning itself as a privacy-first Cursor alternative routing requests directly from the desktop client to cloud APIs or local `Ollama` / `vLLM` servers with zero intermediary backend.

* **Direct-to-provider routing:** Calls `Anthropic`, `OpenAI`, `Gemini`, `Grok`, `Ollama`, and `vLLM` straight from user machines using BYO API keys or local URLs.
* **`node/` IPC CORS bypass:** Routes local endpoint requests through VS Code's `node/` process to bypass Chromium workbench `CSP`/`CORS` restrictions.
* **Streaming diff engine (`EditCodeService`):** Applies token-by-token inline edits as live red/green diffs directly inside editor buffers.
* **Model abstraction (`VoidModelService`):** Normalizes provider configs, FIM autocomplete, and chat parameters inside the forked workbench.
* **Full VS Code compatibility:** Preserves themes, keybindings, terminal settings, and extension marketplace support inherited from `Code - OSS`.
* **Agentic multi-file chat mode:** Executes multi-file edits and terminal tool commands with rollback checkpoint snapshots.
* **Embedded React + Tailwind UI:** Mounts custom React/Tailwind sidebars and diff chrome cleanly inside `Code - OSS` workbench views.
* **Independent build/signing pipeline:** Maintains custom GitHub Actions workflows for Electron packaging, code signing, and auto-updates.
* **Archival & community fork ecosystem:** Glass Devtools halted core official feature work, spawning tracked community continuations (`voideditor/void-forks`).
* **Zero intermediary SaaS telemetry:** Keeps prompt payloads strictly between the developer's workstation and the selected provider endpoint.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Inherited | Standard `Code - OSS` launcher flags only. |
| TUI | Not shipped | No native terminal UI. |
| Desktop GUI | Primary | Electron `Code - OSS` fork (`React` + `Tailwind`) for macOS, Windows, Linux. |
| IDE | Primary | Full forked VS Code workbench (`EditCodeService`, `VoidModelService`). |
| Web | Not shipped | No hosted browser workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Local endpoint bridge:** `node/` IPC transport proxies `Ollama` and `vLLM` URLs without tripping Chromium CORS rules.
* **Fork index:** Community continuations track under `https://github.com/voideditor/void-forks`.
* **Inherited flags:** Standard Electron/`Code - OSS` switches (`--disable-extensions`, `--user-data-dir`, `--remote-debugging-port`).

---

## Architecture

```mermaid
flowchart LR
    UI["Code - OSS Workbench (React + Tailwind)"] --> Edit["EditCodeService (Streaming Diffs)"]
    UI --> Model["VoidModelService (BYOK / FIM)"]
    Model --> IPC["node/ IPC Bridge (CORS/CSP Bypass)"]
    IPC --> Cloud["Anthropic / OpenAI / Gemini / Grok"]
    IPC --> Local["Local Ollama / vLLM"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Holds `28,680` GitHub stars with release `v0.2.48` (latest repo metadata push `2026-12-20`).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, typing-latency, or cold-start comparison against native Rust editors (`unmeasured` Electron multi-process RAM vs. `<50 MB` `srxd`).
* **Maintenance note:** Original Glass Devtools team pivoted away from active core roadmap, fragmenting maintenance across `void-forks`.

---

## Architectural Trade-offs, Security & User Pain Points

* **High Electron + `Code - OSS` rebase tax:** Hard-forking VS Code requires rebasing every upstream Chromium, Node.js, and security update manually.
* **Heavy multi-process RAM footprint:** Chromium renderer, GPU process, `node/` IPC, and extension hosts consume hundreds of megabytes at idle.
* **Core maintainer hiatus & fork drift:** Fragmentation across `void-forks` blurs which branch carries timely Chromium/VS Code CVE patches.
* **No kernel-level sandbox or `Cedar` policy:** Agent terminal commands execute under standard user permissions without `Landlock` or microVM isolation.
* **License metadata mismatch:** GitHub SPDX still displays `MIT` while project history transitioned toward `Apache-2.0`, creating minor compliance-audit confusion.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers want transparent direct-to-provider routing (`Ollama`/`vLLM`/BYOK) with zero mandatory vendor proxy backend.
* Demonstrated crisp token-streaming inline diffs (`EditCodeService`) inside an open editor.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `voideditor/void` and its Electron forks completely from its `MIT` workspace and Cargo graph.
* **Pure-Rust direct routing & streaming diffs:** `srx-llm` connects directly to cloud and local engines with zero Chromium CORS hacks, while `srx-editor` + `srx-ui` render token-streaming diffs natively in Rust.
* **Zero rebase drag:** Owns compact `ropey` + `tree-sitter` editor internals instead of maintaining a multi-million-line VS Code fork.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hard-forking Electron/`Code - OSS` and inheriting ongoing Chromium rebase and CVE debt.
* Depending on fragmented community forks following core maintainer wind-down.

---

## Primary Sources

* [voideditor/void GitHub repository](https://github.com/voideditor/void)
* [voideditor/void-forks community tracker](https://github.com/voideditor/void-forks)
* [Void official archive overview](https://voideditor.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [PearAI Dossier](../pearai/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
