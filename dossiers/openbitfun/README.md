# OpenBitFun

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [openBitFun/OpenBitFun](https://github.com/openBitFun/OpenBitFun) | [openbitfun.com](https://openbitfun.com) *(renamed from `GCWing/BitFun`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** core agent engine with unified Desktop, CLI, Mobile, and Browser surfaces (`Cargo.toml`, `pnpm run desktop:dev`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenBitFun** (`openBitFun/OpenBitFun`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openBitFun/OpenBitFun` | SPDX `MIT` | release `v2.0.0-preview` | stars `4,838` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships CLI mode alongside Desktop and Mobile in the source workspace. |
| **TUI** | Partial | Runs headless or terminal workflows driven by the shared Rust agent engine. |
| **Desktop GUI** | Full | Native desktop workspace launched via `pnpm run desktop:dev` with Rust backend. |
| **IDE** | Partial | Includes a built-in Code Agent able to inspect and modify workspace code. |
| **Web** | Full | Shares the same real-time synced interface across desktop, mobile, and browser. |
| **Mobile** | Full | Supports live mobile companion access synced to active desktop sessions. |
| **Tablet** | Partial | Responsive browser and mobile UI supports tablet viewports. |
| **TV** | None | No 10-foot wallboard display documented in the root README. |

### Hidden Flags, Environment Variables, and Wrappers

* **One-click rival import:** Imports existing configs and session histories from `Claude Code`, `Codex`, and `OpenCode` in one action.
* **Mini App marketplace:** Stores prompt-generated tools under `MiniApp/` and publishes them at `market.openbitfun.com/miniapp/`.
* **Self-extension loop:** Invokes the built-in Code Agent directly against OpenBitFun's own source tree to add features.

---

## Core Concepts and Technical Mechanisms

* **Rust core agent engine:** Executes long-horizon sessions in a `Rust` Cargo workspace configured through `Cargo.toml`, `Cargo.lock`, and `.cargo/`.
* **Unified multi-device UI sync:** Shares one real-time synced interface across `Desktop`, `CLI`, `Mobile`, and `Web` surfaces over a `pnpm` frontend build.
* **Desktop development workflow:** Launches the native desktop workspace via `pnpm install` and `pnpm run desktop:dev` atop the `Rust` engine.
* **Multi-host tab switching:** Lets operators switch among connected machines like browser tabs while active agent context stays intact.
* **Four modes with `Ultimate`:** Scales from single-task flows up to `Ultimate` mode, which decomposes complex problems across parallel agents.
* **Built-in `Code Agent` self-extension:** Invokes the internal `Code Agent` directly against the `openBitFun/OpenBitFun` source tree to add new features.
* **One-prompt `MiniApp/` tools:** Packages single-prompt utilities under `MiniApp/` for distribution on `market.openbitfun.com/miniapp/`.
* **Specialist Agents and `MCP`:** Bundles custom role, model, and tool profiles with external `MCP` servers, reusable `Skills`, `Hooks`, and scheduled `Routines`.
* **Cross-harness session import:** Imports existing configurations and conversation histories from `Claude Code`, `Codex`, and `OpenCode` in one action.
* **Repository governance and notices:** Ships root `AGENTS.md`, `SECURITY.md`, `SECURITY_CN.md`, and `THIRD_PARTY_NOTICES` files under the `MIT` license.

```mermaid
flowchart LR
    Desk["Desktop UI"] --> Sync["Real-Time Multi-Device Sync"]
    Mob["Mobile UI"] --> Sync
    Web["Browser UI"] --> Sync
    Sync --> Eng["Rust Core Agent Engine"]
    Eng --> Modes["4 Modes (incl. Ultimate Multi-Agent)"]
    Eng --> Ext["MCP / Skills / Hooks / Routines / MiniApps"]
    Eng --> Imp["Import: Claude Code / Codex / OpenCode"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.0-preview` (`2026-12-17`, pushed `2026-12-21`, `4,838` stars, `341` forks, `MIT`):** Renamed from `GCWing/BitFun` to `openBitFun/OpenBitFun`. Introduced unified Desktop/Mobile/Browser real-time sync, multi-computer tab switching, `Ultimate` multi-agent decomposition mode, prompt-generated Mini Apps, Specialist Agents, scheduled Routines, and one-click `Claude Code`/`Codex`/`OpenCode` import.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace toolchain:** Pairs a Rust Cargo workspace (`Cargo.toml`, `Cargo.lock`, `.cargo/`) with Node/`pnpm` UI scripts (`pnpm install`, `pnpm run desktop:dev`).
* **External config import:** Reads rival config formats from `Claude Code`, `Codex`, and `OpenCode` through one-click onboarding.
* **Security and notices:** Publishes root `SECURITY.md`, `SECURITY_CN.md`, and `THIRD_PARTY_NOTICES` files alongside `AGENTS.md`.
* **Extensibility layout:** Separates `MiniApp/` tools, Specialist Agents, MCP servers, Skills, Hooks, and scheduled Routines.

---

## Developer Workflow Analysis

1. **Install and start:** Developer clones the repo, runs `pnpm install`, and launches `pnpm run desktop:dev` (or builds Desktop/CLI/Mobile binaries).
2. **Import rival setup:** Operator imports existing `Claude Code`, `Codex`, or `OpenCode` configs and sessions in one click.
3. **Select work mode:** Developer picks a mode up to `Ultimate` to split hard tasks across Specialist Agents.
4. **Automate workflows:** Operator attaches MCP servers, Skills, Hooks, and scheduled Routines, or generates a reusable Mini App.
5. **Continue across devices:** Operator monitors or steers the same active session from a phone or browser tab.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (README reports low memory usage qualitatively across busy sessions).
* **GitHub traction:** `4,838` stars and `341` forks on `openBitFun/OpenBitFun` (`MIT`), release `v2.0.0-preview` (`2026-12-17`).

---

## Security Posture, CVEs, and User Pain Points

* **Cross-device sync trust boundary:** Real-time syncing across computers, phones, and browsers expands authentication and relay attack surfaces without documented E2EE protocol proofs in the root README.
* **Mini App execution risk:** Installing community Mini Apps from a marketplace introduces supply-chain and sandboxing hazards if execution is not capability-gated.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `v2.0.0-preview` carries preview churn (`132` open issues) and couples UI builds to `pnpm` rather than a zero-JS pure-Rust GUI stack.

---

## Architectural Trade-offs and Limitations

* **Hybrid Rust + JS UI stack:** Uses `pnpm` frontend tooling over a Rust engine instead of a single pure-Rust GPU-rendered binary.
* **Self-modification exposure:** Encouraging the built-in Code Agent to edit the host ADE blurs the boundary between untrusted workspace tasks and runtime binaries.
* **No formal `Refinery` merge gate:** Emphasizes Specialist Agents and multi-device UX over CoW Git worktrees, deterministic CI gates, and sealed blind oracle verification.

---

## SWOT Analysis

* **Strengths:** Active `MIT` Rust core engine, true multi-surface parity (Desktop, CLI, Mobile, Browser), multi-host tab switching, `Ultimate` multi-agent mode, Mini Apps, and one-click rival import (`4,838` stars).
* **Weaknesses:** Preview-stage churn (`v2.0.0-preview`), `pnpm` frontend build dependency, unverified uniform OS sandbox defaults, and missing CoW worktree `Refinery` gates.
* **Opportunities:** Validates multi-device continuity, multi-host tab switching, and zero-friction rival session import inside Sharbh (`ADR-0001`, `ADR-0006`).
* **Threats:** Third-party Mini App marketplaces and self-modifying agent loops create high supply-chain and privilege-escalation risk if shipped without strict isolation.

---

## Competitive Positioning and TCO

| Dimension | OpenBitFun (`v2.0.0-preview`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Core engine | Rust | Pure Rust (`srxd` target `<15 MB` RSS) |
| Multi-device sync | Desktop, Mobile, Browser relay | Zero-SaaS `iroh` E2EE relay (`ADR-0001`) |
| Extension model | Prompt-generated `MiniApp` market | Capability-scoped `WASI 0.3` + `Cedar` |
| Config import | One-click rival import | Read-only import into isolated `.srx/` |
| Verification gate | Specialist Agents + Hooks | CoW worktrees + `Refinery` + `Blind Oracle` |

* **Operational TCO:** Eliminating `pnpm`/webview memory and adding E2EE `iroh` pairing cuts both runtime RSS and cloud relay overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-device developer:** Wants to start a long task on a desktop and monitor or steer it from a phone or browser tab.
* **Rival-ADE switcher:** Wants one-click import of `Claude Code`, `Codex`, and `OpenCode` sessions without losing history.
* **Multi-host operator:** Wants browser-tab switching across local laptops and remote build servers.
* **Switching costs:** Low; rival session import concepts map directly to Sharbh's read-only importer (`transcript_imports`).

---

## STRIDE Threat Model

| Category | Risk in OpenBitFun (`v2.0.0-preview`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Remote host tab impersonation on sync relay | Mutual Ed25519 identity via `iroh` |
| **Tampering** | Self-modifying Code Agent alters host ADE | Immutable signed `srx` binary outside worktree |
| **Repudiation** | Multi-device actions lack signed approvals | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Rival config import exposes plaintext secrets | Read-only import strips keys into OS keyring |
| **Denial of Service** | Scheduled Routines spawn runaway agents | Hard token/CPU budgets inside `srxd` |
| **Elevation of Privilege** | Marketplace Mini Apps run with host rights | Default-deny `WASI 0.3` + `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Compromised Mini App executes shell | Host secret or code theft | High | `Cedar` capability denial | Sandbox every extension in `WASI 0.3` |
| Rival import copies untrusted hooks | Unwanted tool auto-execution | High | Trust-tier scan on import | Import history read-only; disable hooks |
| Sync relay outage drops mobile steering | Delayed approvals | Medium | Connection health badge | Local queue + direct `iroh` peer fallback |
| Self-edit breaks host ADE binary | Total workspace outage | High | Integrity hash check | Isolate self-hosting inside CoW worktrees |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-device developers, multi-host operators, and rival-ADE switchers (`Claude Code`, `Codex`, `OpenCode`) that want synced Desktop, CLI, Mobile, and Browser sessions in one Rust-backed workspace. |
| **Positioning & Messaging** | Markets unified multi-computer tab control (`v2.0.0-preview`, `4,838` stars, `341` forks) with `Ultimate` multi-agent mode, one-prompt `MiniApps`, Specialist Agents, Routines, and one-click rival config import. |
| **Distribution & Acquisition Channels** | Distributed via `openBitFun/OpenBitFun` GitHub (`4,838` stars, renamed from `GCWing/BitFun`), `openbitfun.com`, `market.openbitfun.com/miniapp/`, and `pnpm run desktop:dev` source builds. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` at `$0` with `None` disclosed commercial cloud tiers; user spend flows to configured external LLM providers while `MiniApp` marketplace monetization remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Frictionless onboarding via one-click import of `Claude Code`, `Codex`, and `OpenCode` histories, followed by sticky cross-device browser/mobile steering and prompt-generated `MiniApps`. |
| **Ecosystem, Partnerships & Moats** | Multi-host tab UX, cross-harness session import, and community `MiniApp/` extensions build fast early adoption despite preview status. |
| **Retention, Expansion & Risks** | `v2.0.0-preview` churn (`132` open issues), hybrid `pnpm` UI coupling, unverified sync-relay E2EE proofs, self-edit host ADE exposure, and un-sandboxed `MiniApp` supply-chain risk threaten enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Supply-chain & pure-Rust UI displacement wedge:** Win multi-device developers drawn to `OpenBitFun` continuity yet wary of `v2.0.0-preview` churn, `pnpm` UI coupling, unverified sync relays, self-edit host risks, or un-sandboxed marketplace `MiniApps`.
* **Read-only import & `iroh` migration path:** Adopt read-only rival session import (`transcript_imports`) into `.srx/`, strip plaintext keys into the OS keyring, and disable untrusted hooks. Deliver Desktop, CLI, TUI, Web, and Mobile parity over `iroh` E2EE (`ADR-0001`), and replace `MiniApps` with `WASI 0.3`, `Cedar`, CoW worktrees, `Refinery`, and `Blind Oracle` (`ADR-0005`, `ADR-0006`, `ADR-0007`).
* **Crisp counter-messaging:** Frame `OpenBitFun` as a hybrid Rust-plus-`pnpm` preview with ambient extension trust. `MIT` Sharbh ships an immutable pure-Rust runtime, zero-SaaS `iroh` sync, and signed `srx-audit.db` approvals.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenBitFun Effective Today

* Proves strong developer appetite for a fast Rust agent engine synced across Desktop, CLI, Mobile, and Browser with multi-computer tab switching.
* Lowers switching friction dramatically via one-click import of `Claude Code`, `Codex`, and `OpenCode` configs and sessions.

### How Sharbh Outperforms or Uses It

* **Zero-SaaS E2EE multi-device parity:** Delivers Desktop, CLI, TUI, Web, and Mobile continuity directly over `iroh` E2EE without hosted relay lock-in (`ADR-0001`).
* **Read-only rival import into `.srx/`:** Adopts frictionless session import while stripping plaintext keys and refusing to auto-enable untrusted hooks (`ADR-0006`).
* **Capability-gated extensions and `Refinery`:** Replaces unverified Mini Apps and self-modifying host edits with `WASI 0.3`, `Cedar` policies, CoW worktrees, and deterministic `Refinery` gates (`ADR-0005`, `ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hybrid `pnpm`/frontend build coupling instead of a pure-Rust runtime.
* Letting marketplace Mini Apps or workspace agents alter the host ADE binary directly.
* Unverified trust boundaries on multi-device sync relays.

---

## Primary Sources

* [openBitFun/OpenBitFun Repository (MIT)](https://github.com/openBitFun/OpenBitFun)
* [OpenBitFun Official Site](https://openbitfun.com)
* [openBitFun/OpenBitFun Releases](https://github.com/openBitFun/OpenBitFun/releases)

---

## Cross-References

* [Moltis Dossier](../moltis/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [Omnara Dossier](../omnara/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
