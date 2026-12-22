# v0 / Bolt.new / Lovable

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [v0 (Vercel)](https://v0.dev) / [Bolt.new](https://bolt.new) / [Lovable](https://lovable.dev)
* **Access & License:** **Proprietary** commercial SaaS platforms (`v0.app` / Vercel; `bolt.new` / StackBlitz commercial WebContainer terms; `lovable.dev` / GPT Engineer)
* **Language / Stack:** v0 (Vercel AI Gateway + Vercel Sandbox on Firecracker microVMs, Next.js/React/Tailwind/`shadcn/ui`); Bolt.new (browser WASM WebContainers Node.js runtime, Vite/Next.js, optional Supabase); Lovable (cloud sandbox + in-browser AST compilation, React/TypeScript/Tailwind + Supabase Cloud)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **v0 / Bolt.new / Lovable**
<!-- srx:research:start -->
* **Verified Snapshot:** source `v0.dev` / `bolt.new` / `lovable.dev` | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Core generation loops run inside hosted browser studios rather than native offline CLIs. |
| **TUI** | None | Visual preview workflows target graphical web browsers only. |
| **Desktop GUI** | None | No standalone offline desktop ADE ships; platforms run in hosted web tabs. |
| **IDE** | Partial | Exports code to GitHub repositories or StackBlitz browser editors for follow-on manual edits. |
| **Web** | Full | Primary surface across all three tools: prompt input, live preview iframe, AST visual inspector, and cloud deploy. |
| **Mobile** | Partial | Responsive preview and light prompt monitoring via mobile browsers; no native mobile ADE. |
| **Tablet** | Partial | Usable through browser tabs with limited devtools ergonomics. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **v0 Design Mode:** Maps rendered DOM selections back to React/JSX AST nodes inside Vercel Sandbox Firecracker microVMs.
* **Bolt.new Inspector + WebContainers:** Executes Node.js, npm, and Vite inside an in-browser WASM operating sandbox that isolates host machines from direct server-side RCE.
* **Lovable Visual Edits + Supabase Cloud:** Couples React/Tailwind generation directly to automated Supabase Postgres schemas, Auth, RLS, Storage, and Edge Functions.
* **Historical CVE note (`CVE-2025-48757`):** Public security write-ups cite prompt-injection and misconfigured-backend hazards across AI full-stack builders including Lovable; verify advisory status directly before any production deployment.

---

## Core Concepts and Technical Mechanisms

* **AST-mapped visual inspection:** Clicking a rendered DOM element locates the owning JSX/TSX AST node so style, copy, and layout tweaks apply cleanly or batch into one LLM round-trip.
* **Live preview error feedback:** Streams dev-server stdout, build failures, and browser console errors back into the repair loop automatically.
* **Managed backend scaffolding:** Pairs frontend generation with automated GitHub branch/PR sync and hosted database/auth provisioning (`Vercel Preview`, `Supabase Cloud`).
* **Browser-resident vs. microVM execution:** Contrasts client-side WASM isolation (`Bolt.new` WebContainers) against server-side Firecracker microVMs (`v0` Vercel Sandbox).
* **`v0` Design Mode:** Maps clicked `DOM` elements back to `React`/`JSX` `AST` nodes inside `Vercel Sandbox` `Firecracker` microVMs.
* **`Bolt.new` WebContainers:** Runs `Node.js`, `npm`, and `Vite` inside in-browser `WASM` sandboxes to shield host machines from direct server RCE.
* **`Lovable` Supabase wiring:** Couples `React`/`Tailwind` apps to automated `Supabase Cloud` `Postgres`, `Auth`, `RLS`, `Storage`, and `Edge Functions`.
* **Advisory context (`CVE-2025-48757`):** Public security reports flag misconfigured backends and indirect prompt-injection hazards in AI full-stack builders.
* **Framework-neutral Sharbh upgrade:** Uses `tree-sitter`/`ast-grep-core` Design Mode (`srx-ui`, `FF-UI-003`), `VerifyLane 0`, `osv-scanner`/`rustsec`, and `DbBranchProvider` (`MIT`).

```mermaid
flowchart LR
    Prompt["User Prompt or Visual Click"] --> Ast["AST Node Mapper (Inspector)"]
    Ast --> Batch["Batched Edit or Single LLM Turn"]
    Batch --> Runtime["WebContainers (WASM) or Firecracker Sandbox"]
    Runtime --> Preview["Live Browser Preview + Console"]
    Preview --> AutoFix["Console / Build Error Loop"]
    AutoFix --> Batch
    Runtime --> BaaS["GitHub Sync / Supabase Cloud"]
```

---

## Release Notes and Feature Evolution

* **2026 visual builder baseline:** Covers **v0 Design Mode** (Vercel Sandbox Firecracker microVMs), **Bolt.new Inspector** (StackBlitz commercial WASM WebContainers), and **Lovable Visual Edits** (automated Supabase Cloud Postgres/Auth/RLS/Edge Functions; historical `CVE-2025-48757` advisory reference).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Product Feature | Default / Architecture | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Visual AST edit** | v0 Design Mode / Bolt.new Inspector | Clicks DOM nodes mapped to JSX/TSX AST spans | Framework-agnostic `srx-ui` Design Mode |
| **Execution sandbox** | WebContainers (WASM) vs. Vercel Firecracker | Client browser sandbox vs. cloud microVM | Local Tier 2 OS / Tier 1 microVM |
| **Managed backend** | Lovable Supabase Cloud sync | Scaffolds Postgres, Auth, RLS, Storage, Edge Functions | Optional `DbBranchProvider` (`Interop`) |
| **Git export** | GitHub branch/PR sync | Exports prototype code for manual review | Direct local CoW worktrees |

---

## Developer Workflow Analysis

1. **Prompt initial UI:** Developer generates a React/Tailwind prototype inside a hosted browser studio.
2. **Batched visual edits:** Developer clicks rendered DOM nodes in Design Mode or Inspector to apply style and copy tweaks in one turn.
3. **Auto-repair loop:** Dev-server stdout and browser console errors stream back into the generator automatically.
4. **Security audit before deploy:** Team exports to GitHub and audits generated RLS policies, auth checks, and client-bundle env vars before production.

---

## Empirical Metrics and Benchmarks

* **Security defect rates:** Independent comparative scans across AI-generated apps repeatedly flag missing server-side auth, open RLS tables, and leaked client-bundle secrets; exact standardized 2026 failure percentages vary by dataset (`Unmeasured` inside Sharbh harnesses).
* **Visual edit round-trip latency:** Batched inspector edits cut turn counts versus N sequential chat prompts; exact end-to-end millisecond budgets remain `Undisclosed`.
* **WebContainer toolchain ceiling:** Exact memory and compilation ceilings for large non-trivial JS/WASM builds depend on browser heap limits (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Broken access control and open RLS:** Automated full-stack generators (notably Lovable paired with Supabase) frequently initialize tables with overly permissive `anon` policies unless manually audited before launch.
* **Client-bundle secret leakage:** AI builders often place private service keys or Stripe/OpenAI tokens inside public frontend environment variables.
* **Supply-chain npm bloat:** Automated installs inside WebContainers pull unvetted public npm packages without pinned provenance checks.
* **Frontend-only security gap (`v0`):** Omitting default backend/auth logic avoids database leaks during prototyping but defers authorization, CORS, and input sanitization entirely to the developer.
* **Secondary prompt injection:** AI-generated parsers and MCP-enabled builder loops (such as `CVE-2025-48757` references) expose indirect prompt-injection paths when untrusted inputs are not sanitized.

---

## Architectural Trade-offs and Limitations

* **Strict React/Next.js bias:** Optimized for TypeScript web prototypes rather than Rust, Go, C++, mobile native, or embedded repositories.
* **Closed SaaS and WebContainer lock-in:** StackBlitz commercial terms restrict self-hosted competing WebContainer backends; Vercel and Lovable tie deployments to hosted clouds.
* **No local daemon or database toolchain:** Browser WASM sandboxes cannot run native PostgreSQL, Docker, or platform compilers offline.
* **Unverified "vibe-coded" output:** Generates runnable demos without `srx-oracle` blind holdouts, `Cedar` authorization checks, or `rustsec`/`osv-scanner` gates.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Fast prompt-to-preview web studios, batched `DOM`-to-`AST` visual inspection (`v0`, `Bolt.new`, `Lovable`), automatic build/console error loops, and `Firecracker`/WASM sandbox execution. |
| **Weaknesses** | Proprietary SaaS and `WebContainer` commercial terms, `React`/`Next.js` bias, no offline native daemon/compilers, and frequent unverified auth/RLS or secret-leak defects. |
| **Opportunities** | Deliver framework-agnostic local `srx-ui` Design Mode (`FF-UI-003`) over `MCP`/`Playwright`/`CDP` + `tree-sitter` with `VerifyLane 0` security gates and optional `DbBranchProvider`. |
| **Threats** | Open `RLS` `anon` policies, leaked client-bundle env secrets, unvetted `npm` supply chains, and indirect prompt injection (`CVE-2025-48757` reference). |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`v0` / `Bolt.new` / `Lovable`** | Proprietary SaaS (exact live tier prices `Undisclosed` in dossier; commercial `WebContainer` terms) | Rapid hosted `React`/`Next.js`/`Tailwind` prototyping with live previews. | Cloud lock-in, JS-only focus, and manual security hardening. |
| **`Sharbh srx-ui` Design Mode** | `MIT` (`$0` core software) | Local framework-neutral visual edits (`React`, `Vue`, `Svelte`, `Leptos`, `Dioxus`) + `VerifyLane 0`. | Pairs with optional `DbBranchProvider` (`Dolt`, `Supabase`, `Neon`). |
| **Self-hosted local stacks** | Permissive OSS (`$0` software) | Full offline compiler, `Docker`, and database control. | Require manual wiring unless unified in Sharbh. |

* **Operational TCO:** Live per-seat/credit prices remain `Undisclosed` in the dossier. Exact defect percentages, visual edit latency, and `WebContainer` memory ceilings remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Product Designer / Prototyper Persona:** Generates an initial `React`/`Tailwind` UI and batches copy/layout tweaks directly via visual clicks.
* **Full-Stack Builder:** Connects live preview errors into auto-repair loops and exports to `GitHub` for manual security review.
* **Production Engineering Team:** Moves prototypes off proprietary cloud studios to local `MIT` `srx-ui` Design Mode with `VerifyLane 0` and `srx-oracle`.
* **Switching costs:** Low for exported `React`/`Next.js` Git repositories; moderate when unwinding `Supabase Cloud` RLS/Edge Functions or `StackBlitz` `WebContainer` configs.

---

## STRIDE Threat Model

| Threat | Mechanism in `v0 / Bolt.new / Lovable` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Missing server-side auth checks in generated apps allow forged access. | Run deterministic authorization audits and `srx-oracle` checks before merge. |
| **Tampering** | Indirect prompt injection (`CVE-2025-48757` reference) alters generated logic or parsers. | Sanitize untrusted inputs and isolate agent edits inside CoW worktrees. |
| **Repudiation** | Unaudited "vibe-coded" outputs lack `ChangeId` provenance or test holdouts. | Record `VerificationEnvelope` gates and `ChangeId` diffs for every patch. |
| **Information Disclosure** | Open `RLS` `anon` policies or client-bundle service keys expose private data. | Enforce `VerifyLane 0` secret scanning and fail-closed schema audits (`ADR-0004`). |
| **Denial of Service** | Heavy builds hit browser `WebContainer` heap limits and stall previews. | Execute native compilers locally inside Tier 1/2 sandboxes (`ADR-0005`, `ADR-0006`). |
| **Elevation of Privilege** | Unvetted `npm` installs inside builders pull compromised supply-chain packages. | Gate dependencies through `osv-scanner`/`rustsec` checks before merge (`ADR-0007`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Open `RLS` `anon` table exposes DB records** | High | High | Schema / auth audit failure | Block merge until fail-closed auth and RLS policies pass review. |
| **Private API key leaked in frontend bundle** | High | High | `VerifyLane 0` secret scanner | Keep service keys out of client bundles and host-proxy secrets. |
| **Non-React repo unsupported by studio** | Medium | High | Missing stack template | Use `tree-sitter`/`ast-grep-core` Design Mode (`FF-UI-003`). |
| **`WebContainer` hits browser heap limit** | Medium | Medium | Preview build OOM crash | Run builds locally via native toolchains and Tier 1/2 sandboxes. |
| **Unpinned vulnerable `npm` dependency added** | High | Medium | `osv-scanner` / `rustsec` alert | Verify supply-chain advisories before accepting generated manifests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Product designers, founders, and full-stack builders who prompt `React`/`Next.js`/`Tailwind` prototypes in browser studios and export to GitHub. |
| **Positioning & Messaging** | Prompt-to-preview cloud web builders (`v0`, `Bolt.new`, `Lovable`) that unite live iframes, batched `DOM`-to-`AST` visual clicks, and auto-repair loops. |
| **Distribution & Acquisition Channels** | Self-serve SaaS portals (`v0.dev`, `bolt.new`, `lovable.dev`), social UI demos, Vercel/StackBlitz funnels, and GitHub repository export flows. |
| **Pricing, Packaging & Monetization** | Proprietary SaaS plans and usage credits (`Undisclosed` exact live tier prices), plus commercial `WebContainer` and `Supabase Cloud` backend terms. |
| **Sales Motion & Adoption Loop** | Zero-setup browser prompts convert builders fast into recurring credit subscriptions and hosted `Vercel` or `Supabase` deployments. |
| **Ecosystem, Partnerships & Moats** | Vertical stacks: `v0` `Firecracker` sandboxes, `Bolt.new` browser WASM `WebContainers`, and `Lovable` automated `Supabase Cloud` Postgres/Auth/RLS/Edge Functions. |
| **Retention, Expansion & Risks** | Sticky previews face `React`/`Next.js` lock-in, browser heap caps, open `RLS` `anon` table leaks, client-bundle secrets, and `CVE-2025-48757` risks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams that export "vibe-coded" prototypes off cloud studios after `WebContainer` license limits, non-React stack needs, open `RLS` policies, or leaked-secret blocks.
* **Concrete migration & proof-of-value motion:** Move to local `srx-ui` Design Mode (`FF-UI-003`, `ADR-0001`) over `MCP`/`Playwright`/`CDP` + `tree-sitter`/`ast-grep-core` (`ADR-0002`). Batch edits in `srx-editor` (`ADR-0003`), run `VerifyLane 0` security gates (`ADR-0004`, `ADR-0007`), and wire optional `DbBranchProvider` (`ADR-0005`, `ADR-0006`).
* **Crisp counter-messaging:** Keep batched visual `AST` edits local, offline, `MIT`-licensed, and framework-agnostic across `React`, `Vue`, `Svelte`, `Leptos`, and `Dioxus` with fail-closed `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Batched AST-mapped visual inspection removes repetitive multi-turn prompts during frontend polish.
* Automatic capture of dev-server and console errors speeds tight UI repair loops.

### How Sharbh Outperforms or Uses It

* **Framework-agnostic local inspector (`srx-ui` Design Mode):** Delivers point-and-click DOM selection, live preview, and console capture over open MCP, Playwright, and CDP adapters, mapping elements to source spans via `tree-sitter` and `ast-grep-core` across React, Vue, Svelte, Leptos, Dioxus, and native stacks (`ADR-0001`, `ADR-0002`, `FF-UI-003`).
* **Batched atomic AST edits (`srx-editor` + `srx-agent`):** Aggregates multiple visual tweaks into one typed batch patch applied atomically in-process or sent in one LLM turn (`ADR-0003`).
* **Security gates by default:** Runs `VerifyLane 0` secret scanning, `osv-scanner`/`rustsec` checks, and deterministic authorization audits before merging UI or backend changes (`ADR-0004`, `ADR-0007`).
* **Local-first DB and sandbox parity:** Uses optional `DbBranchProvider` interop (`Dolt`, `DoltgreSQL`, `Supabase`, `Neon`) and local Tier 1/2 sandboxes instead of proprietary hosted BaaS lock-in (`ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never lock visual editing, previewing, or deployment to proprietary SaaS clouds or non-commercial WebContainer clauses.
* Never ship unverified generated schemas with open RLS defaults or leaked client-side secrets.
* Never assume every software repository targets React/Next.js only.

---

## Primary Sources

* [Vercel v0 Official Site](https://v0.dev)
* [StackBlitz Bolt.new Official Site](https://bolt.new)
* [Lovable Official Site](https://lovable.dev)
* [NVD Entry: CVE-2025-48757](https://nvd.nist.gov/vuln/detail/CVE-2025-48757)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
