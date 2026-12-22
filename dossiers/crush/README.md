# Crush (`charmbracelet/crush`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [charmbracelet/crush](https://github.com/charmbracelet/crush)
* **Access & License:** Source-available, non-OSI **FSL-1.1-MIT** (Functional Source License 1.1; prohibits competing commercial products or services; each release converts to MIT 2 years after release)
* **Language / Stack:** Go single binary (`Bubble Tea`, `Bubbles`, `Lip Gloss`, `Glamour`); continuation of the archived original Go `opencode-ai/opencode` repository after its mid-2025 transition to Charm
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crush** (`charmbracelet/crush`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `charmbracelet/crush` | SPDX `NOASSERTION` | release `v1.1.0` | stars `29,800` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single Go binary supporting interactive launch, config flags, and `--yolo` bypass mode. |
| **TUI** | Full | Flagship `Bubble Tea`, `Bubbles`, `Lip Gloss`, and `Glamour` multi-session terminal interface. |
| **Desktop GUI** | None | Terminal-only client; no native desktop GUI app. |
| **IDE** | Partial | Integrates with language servers as an `LSP` client; no official VS Code or JetBrains extension. |
| **Web** | None | No hosted or local browser workspace UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auto-approval flag:** `--yolo` skips interactive edit and shell permission prompts during autonomous runs.
* **Transport config keys:** Local JSON settings declare `MCP` servers across `stdio`, `http`, and `sse` transports alongside `OAuth` credentials.
* **ACP feature gap:** Existing dossier records track open upstream requests (`#990`, `#2091`) for unimplemented native `ACP` server and client modes.
* **Lineage split:** Distinct from the separate TypeScript/Bun `opencode` fork created after the original Go repository moved to Charm in mid-2025.

---

## Core Concepts & Technical Mechanisms

Crush (`v1.1.0`) is Charmbracelet's Go terminal coding agent built on `Bubble Tea`, `Bubbles`, `Lip Gloss`, and `Glamour`, carrying forward the original Go `opencode-ai/opencode` lineage under **FSL-1.1-MIT** terms.

* **Multi-session Go TUI:** Renders reactive terminal panes, syntax-highlighted Markdown (`Glamour`), and switchable coding sessions inside one `Go` binary (`Bubble Tea`).
* **Granular interactive permission prompts:** Prompts users before shell commands or file edits, with optional allowlists and `--yolo` auto-approval bypass flags.
* **Multi-transport `MCP` client:** Connects to external `MCP` servers over `stdio`, `HTTP`, and `SSE` with `OAuth` support and `Docker MCP Catalog` integration.
* **Push `Channels` (experimental):** Lets `MCP` servers and webhooks push `CI` failures or external events directly into active agent sessions without manual prompt entry.
* **Integrated `LSP` context:** Attaches language servers to retrieve diagnostics, definitions, symbols, and references inside the coding loop.
* **`SKILL.md` Agent Skills:** Loads structured reusable skill packages alongside workspace context rules.
* **Multi-provider model configuration:** Switches between hosted and `OpenAI`-compatible LLM endpoints through local `JSON` config files.
* **Original Go lineage:** Continues the archived Go `opencode-ai/opencode` codebase after its mid-2025 transition to Charm.
* **Missing native `ACP` framing:** Tracks open requests (`#990`, `#2091`) for standardized `ACP` stdio server and client modes.
* **License conversion window:** Each `FSL-1.1-MIT` release restricts competing commercial use for 2 years before converting automatically to `MIT`.

```mermaid
flowchart LR
  User["Terminal User"] --> TUI["Crush Go TUI (Bubble Tea / Glamour)"]
  TUI --> Loop["Go Agent Loop + Interactive Prompts"]
  Loop --> MCP["MCP (stdio / HTTP / SSE / Channels)"]
  Loop --> LSP["External LSP Clients"]
  Loop --> License["FSL-1.1-MIT (Disqualified from Sharbh Core)"]
```

---

## Release Notes and Feature Evolution

* **Mid-2025 lineage shift:** Original Go `opencode-ai/opencode` repository transitioned to Charmbracelet as `charmbracelet/crush` under `FSL-1.1-MIT`.
* **`v1.1.0` (verified `2026-12-20`, `29,787` stars):** Active release pushed `2026-12-20` shipping multi-session `Bubble Tea` TUI, `LSP` client, multi-transport `MCP` with `OAuth`, `SKILL.md` packs, and experimental push `Channels`.
* **Sharbh intake status:** Permanently `Disqualified` from code, prompt, and runtime reuse during the 2-year non-compete `FSL-1.1-MIT` window.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--yolo` | CLI flag | Bypasses interactive edit and shell prompts | Fail-closed `Cedar` policy (`srx-policy`) |
| `JSON` config file | Config | Declares model providers and `MCP` endpoints | `.srx/` YAML config + OS keychain |
| `stdio` / `http` / `sse` | `MCP` transport | Connects external `MCP` servers + `OAuth` | Pure-Rust `rmcp` client/server |
| Push `Channels` | Experimental | Pushes `CI`/webhook events into live context | `srx-kernel` sanitized `EventBus` |
| `LSP` server config | IDE context | External diagnostics and symbol lookups | LRU-bounded `srx-index` (`LSP` + `SCIP`) |
| `SKILL.md` | Skills | Reusable workspace agent skill packs | Native `SKILL.md` loader in `srx` |

---

## Developer Workflow Analysis

1. **Launch:** Developer runs the single `Go` binary inside a repository to open the multi-session `Bubble Tea` TUI.
2. **Attach context:** Crush loads `JSON` provider settings, `SKILL.md` files, `LSP` servers, and `MCP` tools (`stdio`/`HTTP`/`SSE`).
3. **Approve actions:** User approves edits and shell commands interactively or disables checks with `--yolo`.
4. **Sharbh approach:** Delivers `Ratatui` TUI and native desktop surfaces over `srxd`, `rmcp`, `ACP` v2 framing, `Cedar` policy gating, and `srx-sandbox` OS isolation strictly under `MIT`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `29,787` GitHub stars, release `v1.1.0`, pushed `2026-12-20`, SPDX `NOASSERTION` (`charmbracelet/crush`, `FSL-1.1-MIT` custom license text).
* **Runtime class:** Single compiled `Go` binary with garbage-collected terminal state and external `LSP`/`MCP` subprocesses.
* **Benchmark note:** Sharbh holds no measured idle-RSS or frame-latency comparison between Crush's `Bubble Tea` TUI and Sharbh's `Ratatui` TUI (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Non-OSI `FSL-1.1-MIT` restriction:** Blocks permissive redistribution, code reuse, and product embedding inside Sharbh's `MIT` codebase for 2 years after each release.
* **Prompt-only permission boundary (pain point):** Interactive confirmations (`--yolo` bypassable) lack kernel-level `Landlock`, `seccomp`, or microVM confinement.
* **Push `Channels` injection surface:** Delivering external `CI` or webhook events into live agent context expands indirect prompt-injection risk without strict policy filtering.
* **Missing native `ACP` stdio framing (pain point):** Prevents standardized external orchestration attachment without fragile PTY scraping (`#990`, `#2091`).
* **Go binary and GC mismatch:** Cannot link into Sharbh's pure-Rust crate graph or meet zero-GC daemon invariants.
* **CVEs and advisories:** No specific NVD CVE assignments verified for `charmbracelet/crush` `v1.1.0` as of `2026-12-20` (`Unmeasured` external audit).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Polished `Bubble Tea` TUI ergonomics (`29,787` stars, `v1.1.0`); multi-transport `MCP` with `OAuth` and `Docker MCP Catalog`; `LSP` context and `SKILL.md` support. |
| **Weaknesses** | Non-OSI `FSL-1.1-MIT` blocks competing commercial use for 2 years; prompt-only permissions (`--yolo`); missing native `ACP` (`#990`, `#2091`); `Go` GC runtime. |
| **Opportunities** | Clean-room study of multi-session TUI UX and event-push channels to build stronger `MIT` pure-Rust `Ratatui` + `EventBus` equivalents. |
| **Threats** | Accidental license contamination from `FSL-1.1-MIT` code/templates and indirect prompt injection via unauthenticated push `Channels`. |

### Strategic Takeaways

* **SO:** Ship single-binary `MIT` pure-Rust `Ratatui` TUI + `rmcp` + `ACP` v2 + `SKILL.md` parity with zero non-compete restrictions (`FF-AGT-001`).
* **WO:** Back interactive approvals with kernel-level `srx-sandbox` isolation and fail-closed `Cedar` policy evaluation.
* **ST:** Keep `charmbracelet/crush` strictly out of Sharbh's Cargo graph, prompts, and templates (`ADR-0001`, `ADR-0006`).
* **WT:** Sanitize and taint-tag external webhook push events inside `srx-kernel` `EventBus` before touching LLM context.

---

## Competitive Positioning and TCO

| Dimension | `Crush` (`FSL-1.1-MIT`) | `opencode` (TS Fork) | `Sharbh` (`srx` TUI) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `FSL-1.1-MIT` (2-yr restriction) | Open-source TS fork | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | Single `Go` GC binary | Bun / TS runtime | `<50 MB` local `srxd` | Zero GC daemon |
| **Offline / Air-Gap** | With local OpenAI-compat URL | With local endpoint | Full `AirgapLocal` default | Local-first |
| **Sandbox Boundary** | Interactive prompt / `--yolo` | Prompt-based | `Cedar` + `srx-sandbox` | Kernel-enforced |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Developer** | Run fast multi-session coding agents. | Missing `ACP` (`#990`); prompt-only safety. | Low; swap single binary + config. | `Ratatui` TUI + `ACP` v2 + `Cedar`. |
| **Commercial ADE Builder** | Embed agent tooling permissively. | `FSL-1.1-MIT` blocks competing products. | Zero; never enters Cargo graph. | Unrestricted `MIT` pure-Rust core. |
| **Security Engineer** | Block webhook prompt injection. | Push `Channels` enter live LLM context. | Low; enforce policy gateway. | Taint-tagged `srx-kernel` `EventBus`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged webhook event enters push `Channels`. | External `MCP` auth only. | Signed origin + `TrustRank` on `EventBus`. |
| **Tampering** | `--yolo` mode mutates critical repo configs. | User avoids flag manually. | Kernel `srx-sandbox` + immutable holdouts. |
| **Repudiation** | Disputed shell edit during autonomous run. | Session terminal history. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | Prompt injection leaks env keys via `HTTP`. | Manual review prompts. | Host credential-injecting egress proxy. |
| **Denial of Service** | Flooded `CI` push channel stalls agent loop. | Experimental opt-in only. | Broker rate limits + SQLite circuit breakers. |
| **Elevation of Privilege** | Bypassed prompt runs arbitrary host shell. | Interactive confirmation. | Fail-closed `Cedar` + `Landlock`/`Seatbelt`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`FSL-1.1-MIT` contamination in `MIT` core** | Critical | Low | Commercial license breach | `cargo-deny` / review | Keep clean-room boundary; reject PR. |
| **Webhook prompt injection via `Channels`** | Critical | Medium | Exfiltrated secrets or bad edits | Taint policy block | Isolate inbound events at low `TrustRank`. |
| **Unsafe `--yolo` destructive command** | High | Medium | Corrupted working tree | User review after fact | CoW worktrees + `srx-sandbox` defaults. |
| **No `ACP` orchestration interop** | Medium | High | Fragile PTY scraping wrappers | Integration failures | Native `ACP` v2 framing in `srxd`. |
| **Expired `MCP` `OAuth` token stalls run** | Low | Medium | External tool call fails | Auth error | Out-of-process reconnect + circuit breaker. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual terminal developers and small engineering teams who adopt multi-session `Go` TUI coding agents over `JSON` configs. Commercial ADE vendors remain blocked by `FSL-1.1-MIT`. |
| **Positioning & Messaging** | Frames `Crush` (`v1.1.0`) as Charmbracelet's ergonomic `Bubble Tea` continuation of Go `opencode-ai/opencode` with `LSP`, `SKILL.md`, and push `Channels`. |
| **Distribution & Acquisition Channels** | Organic GitHub distribution (`29,800` stars snapshot), single `Go` binary installs, `Docker MCP Catalog` integrations, and Charm ecosystem visibility. |
| **Pricing, Packaging & Monetization** | Free binary under non-OSI `FSL-1.1-MIT` with a 2-year non-compete delay before conversion to `MIT`; commercial SaaS or enterprise pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-signup CLI/TUI bottom-up loop: install single binary, attach `JSON` LLM providers and `MCP` servers (`stdio`/`http`/`sse`), then add `--yolo` or push `Channels`. |
| **Ecosystem, Partnerships & Moats** | Deep `Bubble Tea`, `Bubbles`, `Lip Gloss`, and `Glamour` brand loyalty plus `OAuth` `MCP` and `Docker MCP Catalog` reach; lacks native `ACP` (`#990`, `#2091`). |
| **Retention, Expansion & Risks** | Retains terminal power users through multi-session UX, yet loses commercial builders to `FSL-1.1-MIT` and security teams to prompt-only `--yolo` bypasses. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target commercial ADE teams and security leads blocked by `FSL-1.1-MIT` non-compete terms, `Go` GC coupling, and prompt-only `--yolo` permissions in `charmbracelet/crush`.
* **Pure-Rust `MIT` migration path:** Replace `Crush` cleanly with `Ratatui` TUI, `rmcp`, `ACP` v2 framing, `SKILL.md` parity, LRU-bounded `srx-index`, and sanitized `srx-kernel` `EventBus` channels (`FF-AGT-001`, `ADR-0001`, `ADR-0006`).
* **Governance counter-messaging:** Guarantee permanent `MIT` licensing with zero 2-year delay, kernel-backed `srx-sandbox` isolation, fail-closed `Cedar` policies, and host credential-injecting egress proxies (`ADR-0003`, `ADR-0005`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Polished `Go` `Bubble Tea` terminal ergonomics combining multi-session management, `LSP` context, `MCP` `OAuth`/Catalog support, experimental push `Channels`, and `SKILL.md` packs.
* Fast single-binary `Go` install UX with clean Markdown rendering inside terminal panes.

### How Sharbh Outperforms or Uses It

* **Verdict (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, prompts, templates, and optional `Interop` list due to non-OSI **FSL-1.1-MIT** licensing (`ADR-0001`, `ADR-0006`).
* **Clean-room pure-Rust replacement:** Sharbh ships native `Ratatui` TUI and GPU desktop surfaces, `rmcp` `MCP` client/server, `ACP` v2 framing, `SKILL.md` stubs, LRU-bounded `LSP` indexing (`srx-index`), and `srx-kernel` push `EventBus` channels strictly under `MIT` (`ADR-0002`, `ADR-0004`, `FF-AGT-001`).
* **Kernel-backed confinement:** Replaces bypassable interactive confirmations with fail-closed `Cedar` policies, OS-level `srx-sandbox` isolation, and a host credential-injecting egress proxy (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No source-available non-compete license (`FSL-1.1-MIT`) restricting open redistribution or derivative tooling.
* No interactive-only permission prompts unbacked by OS-level sandboxing or immutable policy evaluation.
* No unauthenticated external webhook push into active LLM context without policy sanitization.

---

## Primary Sources

* [charmbracelet/crush GitHub repository](https://github.com/charmbracelet/crush)
* [FSL-1.1-MIT license reference](https://fsl.software/)
* [Crush overview on The AI Agent Index](https://theaiagentindex.com/agents/crush)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
