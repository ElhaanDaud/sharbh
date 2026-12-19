# Void

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Apache-2.0** *(switched from `MIT`; core `voideditor/void` archived/deprecated read-only by Glass Devtools 2025–2026)*
* **Language / Stack:** TypeScript, Electron (Chromium + Node.js) fork of `Code - OSS`, React + scoped Tailwind
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Void**

---

## Core Concepts & Technical Mechanisms

Void was an open-source VS Code fork designed to send LLM requests directly from the desktop client to cloud APIs or local servers without an intermediary vendor backend.

* **Direct-to-Provider Pipeline:** Connected directly to cloud providers, Ollama, and vLLM via a `node/` IPC bridge bypassing browser CSP/CORS limits for local endpoints.
* **Streaming Diff Services:** Implemented `EditCodeService` (token-by-token streaming diffs) and `VoidModelService` inside a forked `Code - OSS` workbench, plus independent GitHub Actions build/signing/auto-update pipelines.

---

## Architectural Trade-offs & Limitations

* **Archived / read-only upstream:** Original maintainers (Glass Devtools) halted active development, leaving security updates and upstream `Code - OSS` rebases unmaintained.
* **Electron fork burden:** Hard-forking VS Code couples every feature to Chromium/Node.js RAM overhead and high upstream rebase cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated direct-to-provider local LLM routing (Ollama/vLLM) with zero intermediary vendor backend.
* Published `Apache-2.0` streaming-diff (`EditCodeService`) and CSP-free local IPC reference patterns.

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified` as a dependency:** Sharbh excludes the archived Electron fork entirely—never embedding or depending on `voideditor/void` or community forks.
* **Native Rust replacement:** Sharbh implements direct-to-provider cloud/local routing inside `ade-llm-worker` and token-streaming diffs directly in `ade-editor-core` + `ade-ui`, with no Chromium CSP/CORS workarounds required.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unmaintained, archived codebases lacking upstream security patching.
* Heavy Electron/Chromium VS Code forks carrying continuous rebase drag.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
