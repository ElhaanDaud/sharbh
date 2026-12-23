# Chef by Convex

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [convex/chef](https://github.com/convex/chef) *(transferred from `get-convex/chef`; `chef.convex.dev`)*
* **Access & License:** Open-source, **Apache-2.0** *(root `LICENSE`; `package.json` still lists `"license": "MIT"` from `bolt.diy` fork lineage)*
* **Language / Stack:** **TypeScript** full-stack app builder (Remix, Vite, `chef-agent`, `iframe-worker`, `chefshot`, Convex backend)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Chef by Convex** (`convex/chef`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `convex/chef` | SPDX `Apache-2.0` | release `prompts-v0.0.1` | stars `4,599` | pushed `2026-12-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local dev scripts (`pnpm i`, `npx convex dev --once`, `buildSystemPrompts.ts`, `chefshot`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Browser web app only. |
| **IDE** | None | No native IDE plugin. |
| **Web** | Full | Hosted app at `chef.convex.dev` and self-run Remix/Vite UI with live `iframe-worker` preview. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Fork of `bolt.diy`:** Root README explicitly notes Chef is a fork of the `stable` branch of `stackblitz-labs/bolt.diy` tailored around Convex's reactive database APIs.
* **License metadata mismatch:** Root `LICENSE` is `Apache-2.0`, while `package.json` retains `"license": "MIT"` inherited from upstream `bolt.diy`.
* **System prompt release artifact:** Publishes system prompts separately under release tag `prompts-v0.0.1` via `buildSystemPrompts.ts`.
* **Hosted control-plane dependency:** Even local dev runs depend on Convex's hosted control plane and require creating an OAuth application in `dashboard.convex.dev` (`VITE_CONVEX_URL`, `.env.local`).

---

## Core Concepts and Technical Mechanisms

* **Backend-aware app builder:** Pairs AI code generation with a reactive database, auth, file uploads, real-time UI updates, and background workflows on Convex.
* **Fork lineage from `bolt.diy`:** Builds on the `stable` branch of `stackblitz-labs/bolt.diy` and adapts the Remix and Vite stack for `convex/chef`.
* **Constrained target framework:** Focuses code generation on typed TypeScript `convex/` backend functions and schemas instead of arbitrary server stacks.
* **Core agent package:** Isolates prompt assembly, tool definitions, and generation loops inside `chef-agent/` separately from the Remix web shell in `app/`.
* **Published system prompts:** Compiles and packages prompt definitions with `buildSystemPrompts.ts` (`build:system-prompts`) for the `prompts-v0.0.1` release artifact.
* **Browser preview worker:** Uses `iframe-worker/` and `make-bootstrap-snapshot.js` to bundle and render generated full-stack web apps inside an isolated browser frame.
* **Evaluation harness:** Ships `chefshot/` as an automated verification and snapshot test package for generated Convex projects.
* **Hosted OAuth provisioning:** Requires a `dashboard.convex.dev` OAuth application and `VITE_CONVEX_URL` in `.env.local` even for local `dev` runs.
* **Build and dependency tooling:** Defines `remix vite:build`, `build:proxy`, and `update-env` scripts alongside `depscheck.mjs`, `knip.jsonc`, `eslint-rules/`, and `patches/`.
* **Local CLI bootstrap:** Relies on `nvm`, `pnpm i`, and `npx convex dev --once` to push generated schemas to a Convex team deployment.
* **Why Sharbh supersedes it:** Sharbh keeps generation local-first inside `srx-orch`, `srx-sandbox`, and `srx-ui` (`ADR-0007`) against portable `SQLite` and `Postgres` targets without hosted OAuth lock-in.

```mermaid
flowchart LR
    Prompt["User App Prompt"] --> Agent["chef-agent (Remix + Vite)"]
    Agent --> Prompts["buildSystemPrompts.ts"]
    Agent --> Convex["Hosted Convex Control Plane (OAuth)"]
    Agent --> Preview["iframe-worker Live Preview"]
    Convex --> App["Full-Stack Reactive Web App"]
```

---

## Release Notes and Feature Evolution

* **`prompts-v0.0.1` (`2025-09-11`, pushed `2026-12-01`, `4,599` stars, `918` forks, `Apache-2.0`):** Active Convex-maintained `bolt.diy` derivative adding backend-aware codegen, `chef-agent`, `chefshot` testing utilities, and published system prompt artifacts.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `app/`, `chef-agent/`, `chefshot/`, `convex/`, `iframe-worker/`, `eslint-rules/`, `patches/`, `buildSystemPrompts.ts`, `make-bootstrap-snapshot.js`, `depscheck.mjs`, and `knip.jsonc`.
* **Runtime scripts:** `package.json` (`version: 0.0.7`, `private: true`) defines `build` (`remix vite:build`), `build:proxy`, `build:system-prompts`, `dev`, and `update-env`.

---

## Developer Workflow Analysis

1. **Access hosted or local UI:** Developer opens `chef.convex.dev` or clones `convex/chef` with `nvm` and `pnpm`.
2. **Create OAuth app:** Local self-runners register an OAuth application on `dashboard.convex.dev` tied to one Convex team.
3. **Bootstrap project:** Developer sets `VITE_CONVEX_URL` in `.env.local` and runs `npx convex dev --once`.
4. **Generate full-stack app:** `chef-agent` generates frontend UI plus Convex schema/functions and previews them in `iframe-worker`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Remix/Vite Node toolchain plus browser `iframe-worker` preview).
* **GitHub traction:** `4,599` stars, `918` forks, and `37` open issues on `convex/chef` (`Apache-2.0`), release `prompts-v0.0.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Hosted control-plane coupling:** Local runs still provision projects against Convex's cloud control plane; the README explicitly warns forks to replace the internal authentication system before redistribution.
* **Single-team local OAuth constraint:** Local OAuth setup binds authentication to one Convex team account.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `nvm`-based macOS/Linux setup friction (Windows requires alternatives); mandatory cloud account even for local evaluation; license metadata discrepancy between root `LICENSE` (`Apache-2.0`) and `package.json` (`MIT`).

---

## SWOT Analysis

* **Strengths:** Solves the hardest AI-app-builder gap (real backend, database, auth, uploads) by constraining codegen to Convex (`4,599` stars, `Apache-2.0`); publishes prompt artifacts openly.
* **Weaknesses:** Hard vendor coupling to Convex's hosted control plane, no offline mode, Node/Remix/`iframe-worker` footprint, and `nvm` platform friction on Windows.
* **Opportunities:** Validates keeping target-stack schemas narrow and machine-checkable so agents generate working backends on the first pass.
* **Threats:** Backend-agnostic local coding ADEs (`srx`) paired with portable database/migration adapters (`Postgres`, `SQLite`) avoid vendor lock-in.

---

## Competitive Positioning and TCO

| Dimension | Chef by Convex (`prompts-v0.0.1`) | Sharbh `srx-orch` + `srx-ui` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` *(root)* / `MIT` *(pkg.json)* | Clean-room `MIT` core |
| Runtime stack | TypeScript (Remix + Vite + Node) | Pure-Rust static binary + native `srx-ui` |
| Backend target | Locked to Convex reactive DB | Backend-agnostic (`SQLite`, `Postgres`, `Interop`) |
| Offline mode | None (needs Convex control plane) | Full offline local workspace default |
| Preview sandbox | Browser `iframe-worker` | Isolated `srx-sandbox` process + preview |
| Auth custody | Convex OAuth control plane | Local OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Avoiding mandatory hosted backend accounts cuts ongoing SaaS lock-in and lets teams own generated backend schemas in standard Git repositories.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend / product engineer:** Wants to go from prompt to working full-stack prototype with auth and storage without manually wiring infrastructure.
* **Startup founder:** Wants rapid vertical-slice web apps generated reliably around a reactive backend.
* **Enterprise platform team:** Wants backend-agnostic full-stack generation that runs offline and targets existing databases without vendor lock-in.
* **Switching costs:** High once production apps rely on proprietary Convex runtime semantics; low during prototyping when targeting open `SQLite`/`Postgres` schemas in Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Chef by Convex (`prompts-v0.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured local OAuth redirect or client ID | Require local IPC tokens; zero mandatory cloud OAuth |
| **Tampering** | Generated app runs unsafe code inside `iframe-worker` | Enforce OS-level `srx-sandbox` isolation |
| **Repudiation** | Prompt updates outside git hide generation origin | Commit prompt versions and receipts in `srx-audit.db` |
| **Information Disclosure** | `.env.local` and `vercel env pull` leak secrets | Keep secrets inside OS keyring (`ByoProxyInjected`) |
| **Denial of Service** | Unbounded codegen loop or cloud quota exhaustion | Cap token budgets and step limits inside `srxd` |
| **Elevation of Privilege** | Generated backend function omits auth guard | Run `Cedar`/static policy checks before deploy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Cloud control plane unreachable | Local dev cannot provision app | High | Connection check | Keep local backend templates offline-first |
| License metadata mismatch in downstream fork | Compliance ambiguity | Medium | SPDX scan | Audit root `LICENSE` vs manifest before reuse |
| Windows developer lacks `nvm` | Setup failure | Low | Platform matrix test | Ship single cross-platform Rust binary |
| Generated schema drifts from auth rules | Data exposure | High | Policy lint gate | Validate generated routes against fail-closed rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Product engineers and startup founders build full-stack reactive web prototypes from natural-language prompts. Buyers adopt Convex cloud teams and skip manual database, auth, and upload setup. |
| **Positioning & Messaging** | Chef by Convex markets backend-aware AI app generation that succeeds on first pass through strict Convex API targets. Open system prompts (`prompts-v0.0.1`) signal transparency over black-box builders. |
| **Distribution & Acquisition Channels** | Acquisition flows through the hosted `chef.convex.dev` app and the open `convex/chef` GitHub repository (`4,599` stars, `918` forks). Forks of `bolt.diy` extend community visibility across TypeScript builders. |
| **Pricing, Packaging & Monetization** | The `convex/chef` codebase ships free under `Apache-2.0` (`package.json` retains `MIT` from `bolt.diy`). Hosted `chef.convex.dev` and Convex team backend pricing remain `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Developers test `chef.convex.dev` in browser or clone the Remix/Vite repo with `pnpm` and `nvm`. Local runs require a `dashboard.convex.dev` OAuth app (`VITE_CONVEX_URL`), which funnels users into Convex cloud teams. |
| **Ecosystem, Partnerships & Moats** | Deep coupling to Convex reactive databases, file storage, auth, and `iframe-worker` live previews creates a sticky vertical stack. Public `buildSystemPrompts.ts` prompt releases encourage ecosystem tuning around Convex schemas. |
| **Retention, Expansion & Risks** | Retention grows once generated apps rely on Convex runtime semantics and `.env.local` team credentials. Risks include zero offline mode, Windows `nvm` friction, single-team OAuth lock-in, and `Apache-2.0`/`MIT` metadata drift. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams blocked by mandatory `dashboard.convex.dev` OAuth logins, zero offline capability, or proprietary Convex runtime lock-in during prototype-to-production handoff.
* **Migration & proof-of-value motion:** Generate equivalent full-stack apps offline inside `srx-orch` and `srx-ui` that target portable `SQLite` or `Postgres` schemas with `srx-sandbox` isolation (`ADR-0007`) and `srx-audit.db` prompt receipts.
* **Counter-messaging:** Keep narrow, machine-checkable backend contracts without a single hosted SaaS control plane, database lock-in, or ambiguous license metadata across `MIT` core crates.

---

## How Sharbh Surpasses or Uses This

### What Makes Chef by Convex Effective Today

* Proves that AI app builders succeed far more reliably when paired with a strongly typed backend, database, auth, and reactive API contract (`4,599` stars, `Apache-2.0`), while openly sharing system prompt releases.

### How Sharbh Outperforms or Uses It

* **Backend-agnostic full-stack templates:** Applies Chef's narrow-contract insight to portable open stacks (`SQLite`, `Postgres`, REST/gRPC) without locking users into one hosted database vendor.
* **Offline-first pure-Rust runtime:** Replaces Node/Remix/`iframe-worker` and hosted OAuth provisioning with local-first `srx-orch`, `srx-sandbox`, and `srx-ui`.
* **Clean license hygiene:** Maintains unambiguous single-SPDX `MIT` core licensing across every manifest.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory hosted control-plane authentication for local development runs.
* Vendor lock-in to one proprietary backend ecosystem.
* `bolt.diy` fork lineage license-field drift (`Apache-2.0` root vs `MIT` `package.json`).

---

## Primary Sources

* [convex/chef Repository (Apache-2.0)](https://github.com/convex/chef)
* [convex/chef Releases](https://github.com/convex/chef/releases)
* [Chef by Convex Documentation](https://docs.convex.dev/chef)
* [Chef Hosted Web App](https://chef.convex.dev)

---

## Cross-References

* [bolt.diy Dossier](../bolt-diy/README.md)
* [Dyad Dossier](../dyad/README.md)
* [Replit Dossier](../replit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
