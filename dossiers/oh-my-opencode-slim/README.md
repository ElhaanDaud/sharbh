# oh-my-opencode-slim (`alvinunreal/oh-my-opencode-slim`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies and Planning Harnesses
* **Source Repository:** External GitHub repository `https://github.com/alvinunreal/oh-my-opencode-slim`
* **Access & License:** Open-source, **MIT** (clean-room concept reference; Sharbh builds a pure-Rust `MIT` runtime)
* **Language / Stack:** TypeScript / Bun (OpenCode plugin) plus optional Rust companion monitor (`oh-my-opencode-companion`)
* **Sharbh Verdict:** **Supersede** (clean-room pure-Rust reimplementation inside `srx-agent`, `srx-kernel`, `srx-llm`, and `srx-index`; zero Bun or TypeScript runtime dependency)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `alvinunreal/oh-my-opencode-slim` | SPDX `MIT` | release `v3.0.9` | stars `10,620` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Primary Sources

* [alvinunreal/oh-my-opencode-slim repository](https://github.com/alvinunreal/oh-my-opencode-slim) — Upstream source, README, role definitions, and configuration documentation.
* [oh-my-opencode-slim releases](https://github.com/alvinunreal/oh-my-opencode-slim/releases) — Upstream release history and migration notes.
* [OpenCode plugin documentation](https://opencode.ai/docs/plugins/) — Host plugin interface used by OpenCode extensions.
* [OmO / Oh My OpenAgent repository](https://github.com/code-yeongyu/oh-my-openagent) — Lineage project whose 13-persona roster `oh-my-opencode-slim` compresses.

---

## Surface Audit

| Surface | Status | Implementation Detail |
| :--- | :--- | :--- |
| **CLI** | Supported (host) | Runs inside the OpenCode CLI process via plugin commands (`/interview`, `/preset`, council commands). |
| **TUI** | Supported (host) | Renders role status inside the OpenCode TUI; optional Rust `oh-my-opencode-companion` provides external monitoring. |
| **Desktop GUI** | Unsupported | Ships no native desktop shell beyond host OpenCode desktop compatibility. |
| **IDE** | Unsupported | Ships no standalone VS Code or JetBrains extension. |
| **Web** | Unsupported | Ships no hosted web UI or browser control plane. |
| **Mobile** | Unsupported | Ships no iOS or Android client. |
| **Tablet** | Unsupported | Ships no tablet-adapted layout. |
| **TV** | Unsupported | Ships no TV focus interface. |

### Hidden Flags, Environment Variables, and Community Wrappers

* **Environment variables:** Inherits OpenCode provider credentials and plugin config paths (`OPENCODE_CONFIG_DIR`, `~/.config/opencode/`).
* **Companion wrapper:** Pairs with the optional Rust `oh-my-opencode-companion` process for sidecar session inspection.
* **Dynamic seats:** Spawns named `councillor-*` subagent roles from JSON configuration without modifying compiled plugin code.

---

## Core Concepts & Technical Mechanisms

* **Compressed `6+2` functional role roster:** Replaces OmO's 13 mythological personas with focused functional roles: `Orchestrator`, `Explorer`, `Librarian`, `Oracle`, `Fixer`, and `Designer`, plus optional `Observer` (vision) and dynamic `councillor-*` debate seats.
* **Ordered `_modelArray` fallback chains:** Configures each role with an ordered array of model identifiers so provider rate limits or transient outages advance cleanly to the next model tier.
* **Interactive `/interview` command:** Clarifies scope, constraints, and acceptance checks before the orchestrator starts code edits.
* **Named `/preset` profiles:** Switches model-to-role assignments across local, balanced, and deep-reasoning profiles from user-local config.
* **Repository `codemap.md` summaries:** Generates compact codebase maps to lower repeated exploration tokens across subagents.
* **Multi-seat council mode:** Runs configured `councillor-*` agents in parallel to compare competing plans before execution.
* **Rust companion monitor:** Uses `oh-my-opencode-companion` to observe active sessions without adding UI code to the TypeScript plugin loop.

```mermaid
flowchart LR
    User["Operator Prompt"] --> Orch["Orchestrator (OpenCode Plugin)"]
    Orch --> Interview["/interview and /preset"]
    Orch --> Map["codemap.md Context"]
    Orch --> Exp["Explorer and Librarian"]
    Orch --> Ora["Oracle (Advisor)"]
    Orch --> Fix["Fixer and Designer"]
    Orch --> Obs["Observer (Opt-In Vision)"]
    Orch --> Council["councillor-* Seats"]
    Orch --> Chain["_modelArray Fallback Chain"]
    Orch -.-> Comp["oh-my-opencode-companion (Rust)"]
```

---

## Release Notes and Feature Evolution

* **Role compression over `OmO`:** Removes overlapping mythological prompt personas (`Sisyphus-Junior`, `Atlas`, `Metis`, `Momus`, `Kibitzer`) while keeping functional routing boundaries clear.
* **Model array fallbacks:** Introduces `_modelArray` fallback definitions and `/preset` switching for mixed remote and local setups.
* **Council and vision additions:** Adds dynamic `councillor-*` seats and opt-in `Observer` support for multimodal checks.
* **Companion monitoring:** Splits out `oh-my-opencode-companion` in Rust to track active agent runs externally.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration file:** Reads JSON plugin configuration under `~/.config/opencode/` alongside OpenCode host settings.
* **Role model mapping:** Assigns each role (`orchestrator`, `explorer`, `librarian`, `oracle`, `fixer`, `designer`, `observer`) either a single model string or an ordered `_modelArray` list.
* **Preset profiles:** Stores named preset blocks activated through `/preset` without editing repository files.
* **Keybindings:** Inherits OpenCode host keybindings; defines no standalone global hotkey daemon.

---

## Developer Workflow Analysis

1. The developer configures model presets in user-local OpenCode config and enables the plugin.
2. For ambiguous work, the developer runs `/interview` to align scope and constraints.
3. The `Orchestrator` dispatches `Explorer` and `Librarian` workers against repository files and `codemap.md`.
4. Complex decisions optionally invoke `Oracle` or `councillor-*` seats to compare trade-offs.
5. `Fixer` and `Designer` apply edits inside the shared working tree under OpenCode host permissions.
6. Provider errors rotate through `_modelArray` entries automatically.

---

## Empirical Metrics and Benchmarks

* **Upstream idle RSS and latency:** Unmeasured in published upstream benchmarks; inherits the Bun/TypeScript runtime footprint of the host OpenCode process.
* **Token overhead:** Role compression cuts prompt ambiguity compared with 13 overlapping personas, though generated `codemap.md` files still enter prompt context when invoked.
* **Sharbh comparison target:** Pure-Rust `srxd` targets `< 50 MB` idle RSS and `<= 1,500` inline tokens for `/map` (`CodeGraphResponse`) with zero `AGENTS.md` or `codemap.md` churn.

---

## Security Posture, CVEs, and User Pain Points

* **Published CVEs and GHSAs:** Zero CVEs or GHSAs disclosed for `alvinunreal/oh-my-opencode-slim` as of `2026-12-21`.
* **Runtime confinement gap:** Runs inside the unsandboxed host OpenCode process with zero OS `Landlock`, `Seatbelt`, or `AppContainer` boundaries.
* **Policy and taint gap:** Lacks fail-closed `Cedar` policy invariants, Lane-C external web quarantine, and `TrustRank` declassification gates.
* **Spend and loop pain points:** Multi-seat council fan-out and fallback retries lack persistent SQLite spend reservations, `AttemptCap` breakers, and blind holdout verification.
* **Tracked file churn:** Generating repository `codemap.md` files risks stale documentation drift inside Git history.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license, compact `6+2` functional role taxonomy, `_modelArray` fallback chains, named `/preset` switching, and optional Rust monitor.
* **Weaknesses:** Bound to OpenCode TypeScript/Bun host runtime, lacks OS sandboxing, lacks durable spend circuit breakers, and lacks blind holdout verification.
* **Opportunities:** Clean-room design validates compact functional role compression for Sharbh's `6+2` runtime roster and `UserGlobal` `ModelIntent` presets.
* **Threats:** Upstream OpenCode plugin API churn, runaway multi-seat token costs, and prompt-injection exposure from external documentation scouts.

---

## STRIDE Threat Model

| Threat Category | Attack Vector | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged plugin or subagent identity over shared host process | Wrong tool grants | Ephemeral capability tokens and OS peer creds on `srxd` sockets (`ADR-0006`). |
| **Tampering** | Untrusted repository config widens model/preset or tool rules | Privilege escalation | `ConfigLayer::UserGlobal` `[presets]`/`[aliases]` and `ConfigWeakenDenied` (`K-INV-13`). |
| **Repudiation** | Unlogged council or fallback model invocations | No cost/audit trail | Append-only hash-chained `srx-audit.db` (`7` tables, `14` triggers). |
| **Information Disclosure** | External scout URLs leak repository symbols or secrets | Data exfiltration | Lane-C `srx-proxy` quarantine, zero private context on External Scouts, and `K-INV-12`. |
| **Denial of Service** | Unbounded `councillor-*` fan-out or local VRAM thrash | Budget drain or swap | `spend_reservations`, `30%` Cold Audit reserve, and `LocalPrivate` serial clamp (`<= 2` seats). |
| **Elevation of Privilege** | External tool output mutates `plan/**` or writes code in plan mode | Unauthorized edits | `Cedar` Invariant `9b` (`Long` `actionRisk`) and `DeclassificationReceipt`. |

---

## Competitive Positioning and TCO

| Dimension | `oh-my-opencode-slim` | `OmO` (`oh-my-openagent`) | Sharbh (Pure Rust Target) |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` | `SUL-1.0` (non-OSI ban) | `MIT` core |
| **Runtime Footprint (RSS)** | Host OpenCode (Bun/TS, unmeasured) | Standalone Bun/`senpi` (unmeasured) | `srxd` `< 50 MB` idle RSS target |
| **Air-Gap Offline Posture** | Depends on host provider setup | Depends on provider setup | Default `AirgapLocal` with `AvailabilityHold` |
| **Cost Controls** | `_modelArray` fallback only | Manual profiles | Persistent SQLite `spend_reservations` and breakers |
| **Sandbox Confinement** | None (host process) | None (host process) | `Landlock`, `Seatbelt`, `AppContainer`, `Cedar` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Solo engineer (JTBD: fast multi-model routing without persona bloat):** Wants compact functional roles and instant preset switching; faces low switching friction moving from JSON presets to `~/.config/srx/config.toml` `[presets.<name>]`.
* **Security-conscious team lead (JTBD: safe multi-agent planning):** Cannot adopt unsandboxed plugins due to data-exfiltration and spend risks; switching to Sharbh removes migration blockers via `Cedar` Invariant `9b`, `AirgapLocal`, and `srx-audit.db`.
* **Local-first developer (JTBD: 16 GB laptop operation):** Needs serial local turns and cache-safe one-shots; Sharbh avoids VRAM thrash with `CacheRetention::None` and `<= 2` local council seats.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery and Mitigation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Council seats exhaust budget before audit | High | Medium | Run stops with zero audit | `spend_reservations` gate | Reserve `30%` budget and time for Stage 2 Cold Audit. |
| Provider outage mid-workflow | Medium | High | Stalled task | `srx-llm` health check | Rotate ordered `ModelIntent` preset chain automatically. |
| Prompt injection via web scout | High | Medium | Tainted `plan/**` draft | `SecretMatcher` and `TrustRank` | Quarantine bytes in Lane C; require `DeclassificationReceipt`. |
| Stale `codemap.md` misleads scouts | Medium | High | Wasted edits | `indexed_tree_oid` mismatch | Serve `/map` from `srx-index` (`0F`) with zero tracked doc files. |
| Local `16 GB` VRAM exhaustion | High | Medium | Swap stall or timeout | `ResourceLeaseBroker` | Serialize `--council` turns on one resident model (`V-LLM-12`). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `OpenCode` CLI and TUI developers, solo builders, and cost-conscious engineers that want `OmO`-style orchestration without `13` personas or `SUL-1.0` commercial bans. |
| **Positioning & Messaging** | Competes as the clean `MIT` `6+2` functional compression of `OmO` (`Orchestrator`, `Explorer`, `Librarian`, `Oracle`, `Fixer`, `Designer`, `Observer`, `councillor-*`) with `_modelArray` fallbacks, `/interview`, and `/preset`. |
| **Distribution & Acquisition Channels** | Distributed via `alvinunreal/oh-my-opencode-slim` GitHub (`10,620` stars, `v3.0.9`), `OpenCode` plugin installs under `~/.config/opencode/`, and the optional Rust `oh-my-opencode-companion` monitor. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open source at `$0` with `None` disclosed commercial plans; users pay external LLM API providers or run local models mapped in `_modelArray`. |
| **Sales Motion & Adoption Loop** | Self-serve plugin setup via `/interview` and `/preset` profile switching plus generated `codemap.md` summaries; reach stays bounded to `OpenCode` CLI and TUI surfaces. |
| **Ecosystem, Partnerships & Moats** | Permissive `MIT` license vs `SUL-1.0` `OmO`, straightforward JSON role-to-model arrays, and external Rust companion monitoring create strong `OpenCode` community loyalty. |
| **Retention, Expansion & Risks** | `OpenCode` plugin API churn, `Bun`/TypeScript host overhead, zero OS sandboxes or `Cedar` rules, `codemap.md` Git churn, and `councillor-*` token burn limit team scale. |

### Sharbh Counter-GTM Playbook

* **Sandboxed & hardware-aware displacement wedge:** Capture `OpenCode` users hit by `Bun` memory tax, `16 GB` laptop VRAM thrashing on council runs, stale `codemap.md` commits, or absent OS sandboxes.
* **Direct preset & role migration path:** Port JSON `/preset` blocks into `~/.config/srx/config.toml` `[presets.<name>]` (`UserGlobal`) and map `6+2` roles into `srx-agent` (`FF-134`, `FF-136`). Replace `codemap.md` with `srx-index` `/map` (`0x0800..=0x08FF`) and enforce `srx-store` `spend_reservations` plus `srx-sandbox` (`ADR-0006`, `ADR-0007`, `FF-132`, `FF-133`, `FF-135`).
* **Crisp counter-messaging:** Present `oh-my-opencode-slim` as the right `6+2` functional model trapped in an unsandboxed `Bun` plugin. `MIT` Sharbh compiles it inside `<50 MB` `srxd` with `Cedar` Invariant `9b` and `AirgapLocal`.

---

## How Sharbh Surpasses or Uses This

### What Makes oh-my-opencode-slim Effective Today
* Proves that `OmO`'s 13 overlapping personas compress cleanly into `6+2` functional roles (`Orchestrator`, `Explorer`, `Librarian`, `Oracle`, `Fixer`, `Designer`, opt-in `Observer`, and dynamic `councillor-*` seats).
* Pairs simple `/interview` and `/preset` ergonomics with ordered `_modelArray` fallback chains and an external Rust monitor (`oh-my-opencode-companion`).

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Native `6+2` runtime roster (`srx-agent`):** Implements `Session Root / Conductor`, `Planner`, `Scout`, `Auditor`, `Builder`, and `Advisory Sidecar` plus disabled-by-default `Observer` and `v0.2.0` `Council` seats (`0` `Zone 0` tokens when off; `FF-134`, `FF-136`).
* **Deterministic Rust Task DAG and IPC (`srx-kernel`, `srx-proto`, `srxd`):** Replaces host plugin loops with `PlanProposalBatch` (`0x0133`), single-active leases (`UNIQUE WHERE released_ns IS NULL`), and `srx-index` `/map` over IPC (`0x0800..=0x08FF`; `ADR-0006`, `FF-133`).
* **Fail-closed security and spend control (`srx-policy`, `srx-sandbox`, `srx-store`):** Enforces `Cedar` Invariant `9b`, OS sandboxes, Lane-C taint quarantine, and durable SQLite `spend_reservations` (`ADR-0007`).
* **Clean-room `MIT` core:** Reimplements concepts natively in pure Rust with zero TypeScript/Bun runtime dependency (`FF-132`, `FF-135`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Unsandboxed host plugin execution with zero `Cedar` policy gates.
* Missing persistent spend reservations, attempt breakers, and blind holdout verification.
* Tracked `codemap.md` file churn inside Git repositories.
* Unbounded multi-seat fan-out without local VRAM serialization or Cold Audit budget reserves.

---

## Cross-References

* [OmO / Oh My OpenAgent Dossier](../omo/README.md)
* [OpenCode Core Dossier](../opencode/README.md)
* [Swarm Lifecycle Architecture](../../design/swarm.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Concept Brief](../../design/sharbh.md)
* [Dossier Catalog](../README.md)
