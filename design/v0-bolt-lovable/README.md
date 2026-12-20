# v0 / Bolt.new / Lovable

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [v0 (Vercel)](https://v0.dev)
* **Access & License:** **Proprietary** commercial SaaS platforms (`v0.app` / Vercel; `bolt.new` / StackBlitz commercial terms prohibiting self-hosted competing backends; `lovable.dev` / GPT Engineer)
* **Language / Stack:**
  * **v0:** Composite LLM/RAG pipeline via Vercel AI Gateway; **Vercel Sandbox** on Firecracker microVMs running Node.js; outputs Next.js/React/Tailwind/`shadcn/ui`.
  * **Bolt.new:** Browser-native **WebContainers** (WASM Node.js), virtual FS, npm/Vite/Next.js, default Supabase BaaS, Bolt Cloud hosting.
  * **Lovable:** Cloud sandbox + in-browser AST compilation; outputs React/TypeScript/Tailwind + **Supabase Cloud** ("Lovable Cloud": Postgres, Auth/RLS, Storage, Edge Functions).
  * *(Internal orchestrator languages unverified.)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **v0 / Bolt.new / Lovable**

---

## Core Concepts & Technical Mechanisms

These three commercial web-app builders pioneered tight visual feedback loops linking live rendered UI previews directly back to source code and AI edits.

* **AST-Mapped Point-and-Click Visual Edits:** Clicking a rendered DOM element maps back to the owning React/JSX AST node so visual tweaks (text, layout, classes) apply directly to source—or batch multiple UI adjustments into a **single LLM round-trip** (`Bolt.new` Inspector, `Lovable` Visual Edits, `v0` Design Mode).
* **Live Preview + Console Self-Correction:** Streams dev-server stdout and browser console errors back into the agent loop to fix build/runtime failures automatically.
* **Managed Full-Stack Scaffolding:** Pairs frontend generation with automated GitHub branch/PR sync and hosted preview/BaaS provisioning (`Vercel Preview`, `Supabase Cloud` RLS/edge functions).

---

## Architectural Trade-offs & Limitations

* **Closed cloud & framework lock-in:** Strongly opinionated toward Next.js/React/Tailwind and proprietary hosted backends (Vercel Firecracker SaaS, WebContainers, Supabase Cloud).
* **WebContainer toolchain limits:** Browser WASM sandboxes (`Bolt.new`) cannot run native database daemons or non-JS/WASM native toolchains locally.
* **No multi-language local ADE:** Unsuitable for offline systems programming, Rust/C++/Go backends, mobile native builds, or `Airgap-Local` repositories.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Batched AST-mapped visual DOM inspection cuts expensive multi-turn LLM round-trips during frontend polish.
* Automatic console/build-error feedback inside a live preview eliminates manual DevTools copy-pasting.

### How Sharbh Outperforms or Uses It
* **Framework-agnostic local preview inspector:** Sharbh clean-room delivers visual DOM selection, live preview, and console-error capture inside the unlockable *Design/Game* preset of `srx-ui` over open `MCP`/Playwright/CDP adapters, mapping selected elements to local source spans via `tree-sitter` and `ast-grep-core`—supporting React, Vue, Svelte, Leptos/Dioxus, and native stacks alike.
* **Batched AST edits in `srx-editor` + `srx-agent`:** Collects multiple point-and-click inspector changes into a single typed batch patch applied atomically in-process or forwarded in one LLM turn rather than N sequential prompts.
* **Local-first DB & backend parity:** Uses optional `DbBranchProvider` interop (`Dolt`/`DoltgreSQL`, `Supabase`, `Neon`) and local Tier 1/2 sandboxes instead of locking projects to proprietary hosted BaaS platforms.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary SaaS hosting lock-in, non-commercial WebContainer clauses, or mandatory Supabase Cloud coupling.
* Single-framework (React/Next.js-only) assumptions that break systems, backend, mobile, and Rust frontend workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
