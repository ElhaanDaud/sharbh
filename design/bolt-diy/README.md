# Bolt.diy

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [stackblitz-labs/bolt.diy](https://github.com/stackblitz-labs/bolt.diy)
* **Access & License:** App repository **MIT** (`stackblitz-labs/bolt.diy`); runtime dependency `@webcontainer/api` **Proprietary** *(free for personal/PoC/open-source; commercial/production use requires agreement with StackBlitz)*
* **Language / Stack:** TypeScript, Remix, Vite, Tailwind CSS, Nano Stores + Zustand, Vercel AI SDK (22+ providers including Ollama/LM Studio), CodeMirror/Monaco + `@xterm/xterm`, Node.js/pnpm, Docker, optional Electron wrapper
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Bolt.diy** (`stackblitz-labs/bolt.diy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stackblitz-labs/bolt.diy` | SPDX `MIT` | release `v1.0.3` | stars `20,221` | pushed `2026-12-04` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bolt.diy is an open-source full-stack web-app generator running Node.js inside browser tabs via StackBlitz WebContainers (`WASM` + `SharedArrayBuffer`) with live preview, virtual filesystem, `npm` installs, and BYOK/local routing across 22+ LLM providers.

---

## Architectural Trade-offs & Limitations

* **Commercial `@webcontainer/api` restriction:** Despite the `MIT` app repo, embedding `@webcontainer/api` in commercial distributions violates StackBlitz terms without a separate proprietary agreement—incompatible with Sharbh's unrestricted `MIT` core.
* **Browser WASM sandbox ceiling:** Cannot run native OS toolchains (`rustc`, Cargo, Docker, native Postgres, Xcode, Metal, or arbitrary Linux binaries).
* **Heavy web-stack coupling:** Remix/Vite/Electron/CodeMirror stack duplicates editor and terminal runtimes unnecessarily.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Zero-VM-provision live preview UX for JS/TS web apps with unified multi-provider LLM routing (including Ollama/LM Studio).

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified`:** Sharbh excludes both the Remix app and `@webcontainer/api` due to commercial runtime restrictions and inability to execute native toolchains.
* **Native Rust replacement:** Sharbh runs full native toolchains (`rustc`, Node.js, Python, Docker/OCI, Postgres/Dolt) inside local OS sandboxes (`Landlock`/`seccompiler`, `Firecracker`, `apple/containerization`), connects live previews via open MCP/Playwright/CDP, and routes 60+ local/cloud providers inside `srx-llm`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary WebContainer runtime clauses hidden beneath an `MIT` application wrapper.
* WASM-only browser sandboxes unable to compile or test non-JS native software.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
