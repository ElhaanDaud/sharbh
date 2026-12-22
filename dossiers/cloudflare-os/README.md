# Cloudflare OS

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [cloudflare/cloudflare-os](https://github.com/cloudflare/cloudflare-os)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript**, **Cloudflare Workers**, **Durable Objects**, **Dynamic Workers**, and **Cloudflare Containers** microVMs (`@cloudflare/sandbox`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cloudflare OS** (`cloudflare/cloudflare-os`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloudflare/cloudflare-os` | SPDX `Apache-2.0` | stars `12,144` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Deployment and Worker management through standard Cloudflare CLI tooling (`wrangler`). |
| **TUI** | None | No terminal UI ships upstream. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No IDE plugin ships upstream. |
| **Web** | Native | Self-hostable chat workspace and dynamic micro-app ("Gadget") UI running on Cloudflare Workers. |
| **Mobile** | Partial | Responsive browser access through the Worker web UI. |
| **Tablet** | Partial | Responsive browser access through the Worker web UI. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Gatekeepers ("device drivers" for APIs):** Service-specific Workers mediate OAuth credentials, enforce least-privilege API verbs, rate-limit actions, and log calls instead of handing raw tokens to agents.
* **Dynamic Workers & Facets:** Generates isolated runtime Workers on demand executing untrusted JS, Python, or Wasm with global outbound networking disabled by default.
* **Blueprints & Gadgets:** Packages user-generated per-user SQLite micro-apps ("Gadgets") into shareable org-wide **Blueprints**.
* **`@cloudflare/sandbox` Containers:** Escalates heavy builds and untrusted system commands into isolated Linux microVMs running dedicated kernels.

---

## Core Concepts & Technical Mechanisms

Cloudflare OS is an `Apache-2.0` serverless AI agent and micro-app workspace built natively on Cloudflare Workers—reimagining Sandstorm.io's capability-isolation model for enterprise AI workflows.

* **Durable Objects (state & identity):** Anchors every user workspace or sandboxed session to a strongly consistent `DurableObject` actor owning lifecycle, routing, and `SQLite` persistence (`wrangler.toml` bindings).
* **Dynamic Workers (lightweight app code):** Spins up ephemeral `WorkerEntrypoint` isolates executing agent-generated `JavaScript`, `Python`, or `WebAssembly` completely decoupled behind typed `RPC` boundaries and `ServiceBinding` interfaces.
* **Cloudflare Containers / microVMs:** Handles shell commands, code interpreters, and heavy builds via `@cloudflare/sandbox` Linux microVMs with dedicated kernels, `ext4` roots, and virtual network stacks.
* **Zero outbound networking by default:** Disables global `fetch` outbound internet egress inside `Dynamic Worker` isolates so untrusted code cannot exfiltrate data directly.
* **Gatekeepers (API capability proxies):** Sits between agents and external SaaS APIs (`GitHub`, `CRM`, `Slack`), holding `OAuth` credentials, enforcing least-privilege `Fetcher` verbs, and logging every call.
* **AI Gateway central routing:** Funnels all LLM inference through `AI Gateway` for per-user, per-team, and per-Gadget cost telemetry, caching, and rate limiting.
* **Gadgets (per-user micro-apps):** Creates isolated full-stack apps with dedicated `SQLite` states directly through natural-language conversation (`@cloudflare/os` runtime).
* **Blueprints (shareable templates):** Exports vetted `Gadget` manifests into reusable organizational templates without sharing underlying user `SQLite` data.
* **Preloaded company context:** Injects shared org knowledge and `MCP` tool routes into agent sessions at workspace launch.
* **Vendor edge coupling:** Relies deeply on Cloudflare `DurableObject`, `Dynamic Worker`, `Containers`, and `AI Gateway` primitives rather than local-first laptops (`ADR-0007` local sandbox baseline).

```mermaid
flowchart LR
    User["Browser User"] --> DO["Durable Object (Workspace State + Identity)"]
    DO --> DW["Dynamic Worker (Gadget, No Global Egress)"]
    DO --> VM["Cloudflare Container MicroVM (@cloudflare/sandbox)"]
    DW --> GK["Gatekeeper Worker (Scoped OAuth Proxy + Audit)"]
    VM --> GK
    DO --> AIG["AI Gateway (Cost + Rate Limits)"]
    Local["Sharbh Local-First (srx-remote Opt-In)"] -.dispatches when non-AirgapLocal.-> DO
```

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `12,118` stars):** Rapidly gaining traction under `Apache-2.0` as an open-source reference for capability-isolated cloud agent workspaces.
* **Three-tier isolation synthesis:** Combined Durable Objects (state), Dynamic Workers (ephemeral JS/Python/Wasm), and Containers microVMs (`@cloudflare/sandbox`) into one cohesive OS stack.
* **Gatekeeper + Blueprint pattern:** Formalized least-privilege API mediation and reusable per-user micro-app packaging.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Durable Object binding | Worker config | One stateful actor per workspace | Local `srx-kernel.db` actor + `srxd` |
| Dynamic Worker egress | Runtime default | Global outbound internet **disabled** | Default `AirgapLocal` inside `srx-sandbox` |
| Gatekeeper policy | Worker service | Scoped least-privilege OAuth proxy | Host credential-injecting egress proxy + `Cedar` |
| `@cloudflare/sandbox` | SDK | Spawns Linux microVM for shell/builds | Local Tier 1 `Firecracker` / `apple/containerization` |
| AI Gateway route | Edge proxy | Central LLM rate-limit and cost logs | Local `srx-llm` 5-breaker cost ledger |
| Blueprints manifest | Template | Shares Gadget definition without data | CAS-pinned `SKILL.md` / `WASI 0.3` apps |

---

## Developer Workflow Analysis

1. **Workspace launch:** User opens the web OS; Cloudflare routes the session to a dedicated Durable Object preloaded with organizational context.
2. **Ephemeral execution:** Agent generates or runs JS/Python/Wasm inside a Dynamic Worker (no global egress) or executes raw commands inside a `@cloudflare/sandbox` microVM.
3. **Mediated API access:** Any call to GitHub, Slack, or CRM passes through a scoped Gatekeeper Worker that injects OAuth tokens and logs the request.
4. **Sharbh `Interop` boundary:** When teams opt out of `AirgapLocal`, `srx-remote` can dispatch remote workloads to Cloudflare Workers after `EgressTier` and `Cedar` approval gates.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `12,118` GitHub stars on `cloudflare/cloudflare-os`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Isolation density:** Dynamic Workers eliminate Docker daemon overhead for JS/Python/Wasm isolates, reserving Containers microVMs strictly for heavy Linux workloads.
* **Latency & billing TCO:** Exact Durable Object/Container cold-start times and per-seat Cloudflare Workers billing inside enterprise deployments remain `Unmeasured` / `Undisclosed` in Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Strong capability model:** Zero default outbound egress and Gatekeeper OAuth mediation follow strict zero-trust design.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `cloudflare/cloudflare-os` as of `2026-12-20`; track Worker isolate, V8, and Container microVM advisories.
* **Single-cloud vendor lock-in (pain point):** Architecture binds tightly to proprietary Cloudflare edge primitives (Durable Objects, Dynamic Workers, Containers, AI Gateway).
* **Incompatible with `AirgapLocal` (pain point):** Cloud-hosted organizational context and SaaS APIs fail offline laptop or air-gapped requirements.
* **No local ADE surfaces (pain point):** Omits native code editor, GPU terminal, offline Git/CoW worktrees, and local `srx-oracle` verification.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Official Cloudflare `Apache-2.0` backing (`12,118` stars); crisp capability isolation (zero-egress Dynamic Workers + Gatekeepers + Containers microVMs); AI Gateway telemetry; Gadget/Blueprint UX. |
| **Weaknesses** | Tight Cloudflare cloud lock-in; cannot run air-gapped on laptops; no native editor, GPU terminal, TUI, mobile C-ABI, or local Git/CoW worktrees. |
| **Opportunities** | Adopting Cloudflare OS's Gatekeeper and zero-egress mental model locally inside `srx-sandbox` + `srx-wasm` (`WASI 0.3`), while offering `srx-remote` cloud dispatch as optional `Interop`. |
| **Threats** | Enterprises resisting single-cloud data residency for source code; local-first pure-Rust ADEs removing the need for browser-only cloud workspaces. |

### Strategic Takeaways

* **SO:** Support Cloudflare Workers strictly as an optional `srx-remote` `Interop` target when operators explicitly opt out of `AirgapLocal`.
* **WO:** Keep `srxd`, `srx-sandbox`, and `srx-wasm` (`WASI 0.3`) primary locally so developers work offline on macOS, Linux, and Windows.
* **ST:** Mirror Cloudflare's Gatekeeper design inside Sharbh's host credential-injecting egress proxy + `Cedar` policy gate.
* **WT:** Require `EgressTier` and `Cedar` taint approval before any repository context leaves the local workstation for cloud Workers.

---

## Competitive Positioning and TCO

| Dimension | `Cloudflare OS` | `Firecracker` (Local) | `Daytona` / Cloud Sandboxes | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` + CF usage billing | `Apache-2.0` (`$0`) | SaaS / self-host | `MIT` core + optional `srx-remote` |
| **Idle Footprint** | Edge serverless (cloud-billed) | Local microVM RAM | Cloud VM pool | `<50 MB` `srxd` + lazy local workers |
| **Offline / Air-Gap** | Blocked (edge cloud) | Fully offline | Needs cluster | `AirgapLocal` default |
| **Extensibility** | Dynamic Workers + Gatekeepers | Guest images + REST API | Devcontainer/Docker | `WASI 0.3` + `MCP` + `Cedar` |
| **Governance / Lock-In** | Cloudflare platform lock-in | Vendor-neutral | Container-neutral | Local-first, zero vendor lock-in |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cloud / Edge Team** | Run shared company AI tools with zero raw API tokens. | Rolling custom OAuth proxies and sandbox layers is hard. | High; Durable Objects / Gatekeepers tie to Cloudflare. | Clean `srx-remote` `Interop` + matching local `Cedar` proxy. |
| **Enterprise SecOps** | Block untrusted agent-generated code from calling internet. | Docker defaults leave wide outbound egress open. | Low with zero-egress mental model. | `AirgapLocal` default in `srx-sandbox` + `WASI 0.3`. |
| **Systems Developer** | Edit, compile, debug, and run tests offline on a laptop. | Browser-only cloud OS lacks native IDE/terminal/Xcode. | Low; keep local-first primary workflow. | Full 6-surface pure-Rust ADE with optional cloud burst. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Generated Gadget impersonates core OS auth screen. | Separate Durable Object identity and RPC boundaries. | Requires trusted browser origin / chrome isolation. |
| **Tampering** | Untrusted Gadget code mutates shared org Blueprint. | Per-user isolated SQLite state and Blueprint separation. | Supply-chain review needed on shared Blueprints. |
| **Repudiation** | Agent calls external SaaS API without audit log. | Gatekeeper Workers log mediated API actions. | Export receipts into local `srx-audit.db` on `Interop`. |
| **Information Disclosure** | Preloaded company context leaks across users or prompts. | Per-user Durable Object + zero default egress. | Cloud storage violates strict local-only `AirgapLocal`. |
| **Denial of Service** | Runaway Gadget or microVM spikes Cloudflare usage bill. | AI Gateway rate limits and Worker caps. | Set hard spend breakers before remote dispatch. |
| **Elevation of Privilege** | V8 isolate or container escape reaches host infra. | Dedicated microVM kernels in `@cloudflare/sandbox`. | Still trust Cloudflare multi-tenant cloud perimeter. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Accidental repo upload past `AirgapLocal`** | Critical | Low | Proprietary code leaves workstation | `EgressTier` + `Cedar` gate | Block remote dispatch unless explicitly approved. |
| **Cloudflare outage halts workspaces** | High | Low | Total loss of remote Gadgets/agents | Edge status / timeout | Keep local-first `srxd` + `srx-wasm` primary. |
| **Over-broad Gatekeeper OAuth scope** | High | Medium | Excess write access to GitHub/CRM | Gatekeeper policy audit | Apply least-privilege per-verb allowlists. |
| **Runaway remote microVM / AI bill** | Medium | Medium | Budget overrun on edge billing | AI Gateway telemetry | Enforce hard spend caps on `srx-remote`. |
| **Incompatible macOS/Xcode build target** | Low | High | Linux Containers cannot compile iOS | Target capability probe | Execute native builds locally on workstation. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native engineering teams and Cloudflare Workers organizations that build browser AI workspaces and internal micro-app Gadgets. |
| **Positioning & Messaging** | Serverless Sandstorm-inspired OS unites Durable Objects, zero-egress Dynamic Workers, Gatekeeper OAuth drivers, and `@cloudflare/sandbox` microVMs. |
| **Distribution & Acquisition Channels** | Official `cloudflare/cloudflare-os` `Apache-2.0` repository (`12,144` stars), `wrangler` CLI templates, and Cloudflare developer docs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` template repo (`$0`) tied directly to metered Workers, Durable Objects, Containers, and AI Gateway billing (`Undisclosed` enterprise rates). |
| **Sales Motion & Adoption Loop** | Teams deploy with `wrangler`, generate conversational SQLite Gadgets, and standardize shareable Blueprints across company accounts. |
| **Ecosystem, Partnerships & Moats** | Vertical coupling across Workers, V8 isolates, `@cloudflare/sandbox`, and AI Gateway creates strong single-cloud platform lock-in. |
| **Retention, Expansion & Risks** | Org-wide Blueprints and Gatekeeper API drivers deepen retention; edge lock-in, cloud data residency, and `0%` offline support limit local devs. |

### Sharbh Counter-GTM Playbook

* Position Cloudflare Workers strictly as an optional `srx-remote` `Interop` target when teams explicitly opt out of `AirgapLocal`.
* Deliver zero-egress `WASI 0.3` (`srx-wasm`), `srx-sandbox`, and Gatekeeper-style `Cedar` OAuth proxies completely offline inside `MIT` `srxd` (`ADR-0007`).
* Keep `Cloudflare OS` external and optional, and enforce `EgressTier` and `Cedar` taint approval before any repository context leaves the workstation.

---

## How Sharbh Surpasses or Uses This

### What Makes Cloudflare OS Effective Today

* Strong `Apache-2.0` vendor backing (`12,118` stars) uniting Durable Objects, zero-egress Dynamic Workers, Gatekeeper OAuth proxies, AI Gateway telemetry, and `@cloudflare/sandbox` microVMs in one clean architecture.

### How Sharbh Outperforms or Uses It

* **Optional remote `Interop` (`srx-remote`):** Teams opting out of `AirgapLocal` can dispatch cloud workloads to Cloudflare Workers after `EgressTier` and `Cedar` taint checks approve egress.
* **Local-first primary runtime:** `srxd`, `srx-sandbox`, and `srx-wasm` (`WASI 0.3`) deliver equivalent zero-egress isolation and Gatekeeper-style host credential injection completely offline on macOS, Linux, and Windows (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a single cloud vendor platform for everyday local coding.
* Storing sensitive repository prompts in remote SaaS state by default.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Cloudflare OS.

---

## Primary Sources

* [cloudflare/cloudflare-os GitHub repository](https://github.com/cloudflare/cloudflare-os)
* [Cloudflare Sandboxes Documentation](https://developers.cloudflare.com/sandbox/)
* [Cloudflare Workers & Durable Objects Docs](https://developers.cloudflare.com/workers/)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [Wasm / WASI Dossier](../wasm-wasi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
