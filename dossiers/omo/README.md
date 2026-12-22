# OmO / Oh My OpenAgent (`code-yeongyu/oh-my-openagent`) and `senpi`

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies and Planning Harnesses (`senpi` tracked in Track 4 as `Interop`)
* **Source Repository:** External GitHub repository `https://github.com/code-yeongyu/oh-my-openagent` (formerly *Oh My OpenCode*; v5.x standalone `omo` CLI on `senpi`, fork of `badlogic/pi-mono`)
* **Access & License:**
  * **`oh-my-openagent` / `OmO` (including `Kibitzer` memory core):** Source-available **Sustainable Use License 1.0 (`SUL-1.0`)** — allows internal personal or non-commercial use and **bars commercial redistribution**. **Clean-room boundary: zero code, prompt, or persona text copied into `MIT` Sharbh.**
  * **`senpi` (runtime fork of `pi-mono`):** Open-source, **MIT** (tracked separately as `Interop`).
* **Language / Stack:** TypeScript / Bun (`omo-ai` / `oh-my-openagent` npm packages); standalone `omo` CLI on `senpi`, plus OpenCode and Codex plugins
* **Sharbh Verdict:** **Supersede** (clean-room pure-Rust reimplementation inside `srx-agent`, `srx-kernel`, `srx-llm`, `srx-index`, and Apache-2.0 `EGM`; zero `SUL-1.0` code bundled)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `code-yeongyu/oh-my-openagent` | SPDX `NOASSERTION` | release `v5.1.164` | stars `71,615` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Primary Sources

* [code-yeongyu/oh-my-openagent repository](https://github.com/code-yeongyu/oh-my-openagent) — Upstream source, `SUL-1.0` license notice, and agent architecture documentation.
* [oh-my-openagent releases](https://github.com/code-yeongyu/oh-my-openagent/releases) — Standalone `omo` v5.x release notes (`v5.1.164`).
* [code-yeongyu/senpi repository](https://github.com/code-yeongyu/senpi) — `MIT` fork of `badlogic/pi-mono` used as the standalone `omo` runtime.
* [alvinunreal/oh-my-opencode-slim repository](https://github.com/alvinunreal/oh-my-opencode-slim) — `MIT` derivative that compresses the 13-persona roster.

---

## Surface Audit

| Surface | Status | Implementation Detail |
| :--- | :--- | :--- |
| **CLI** | Supported | Standalone `omo` CLI on `senpi` plus OpenCode and Codex plugin commands (`ulw`, `mass ulw`, `/hyperplan`). |
| **TUI** | Supported | Interactive terminal UI with `OmO Herdr DAG` live task graph view. |
| **Desktop GUI** | Unsupported | No native desktop application shell. |
| **IDE** | Partial (via host) | Works only through OpenCode or Codex IDE integrations. |
| **Web** | Unsupported | No standalone hosted web control plane. |
| **Mobile** | Unsupported | No native iOS or Android client. |
| **Tablet** | Unsupported | No tablet-adapted layout. |
| **TV** | Unsupported | No TV focus interface. |

### Hidden Flags, Environment Variables, and Community Wrappers

* **CLI shortcuts:** Exposes `ulw` (`ultrawork`) and `mass ulw` shorthand workflows; Sharbh excludes rival `SUL-1.0` mnemonics from repository code and documentation.
* **Runtime wrappers:** Plugin editions run inside OpenCode and Codex; v5.x treats standalone `omo` on `senpi` as primary.
* **Community derivative:** `oh-my-opencode-slim` (`MIT`) compresses OmO's 13 personas into a smaller functional roster.

---

## Core Concepts & Technical Mechanisms

### Fork Evolution: Plugin to Standalone `omo` on `senpi`
* Originally shipped as *Oh My OpenCode* (an OpenCode plugin). Version v5.x migrated to the standalone `omo` harness atop **`senpi`** (`MIT` fork of `badlogic/pi-mono`) while retaining OpenCode and Codex plugin compatibility.

### Complete 13-Agent Roster and Clean-Room Sharbh Mapping

| # | `OmO` Agent Persona | Primary Responsibility in `OmO` | Sharbh Functional Role (`design/swarm.md`) |
| ---: | :--- | :--- | :--- |
| 1 | `Sisyphus` | Main session orchestrator and task dispatcher | **Session Root / Conductor** |
| 2 | `Atlas` | Long-horizon multi-step plan conductor | **Session Root / Conductor** (`srx-kernel` DAG) |
| 3 | `Sisyphus-Junior` | Focused leaf implementation worker | **Builder (`Quick`)** |
| 4 | `Hephaestus` | Deep autonomous engineering worker | **Builder (`Deep`)** |
| 5 | `Frontend-UI-UX-Engineer` | UI layout and styling specialist | **Builder** plus `.srx/rules/*.md` and `brand/tokens.toml` |
| 6 | `Prometheus` | Interactive planning and interview agent | **Planner** |
| 7 | `Metis` | Pre-plan gap and ambiguity scout | **Scout (`Local`)** |
| 8 | `Momus` | Adversarial plan critic | **Auditor** (Cold `Verify`) |
| 9 | `Oracle` | Read-only architecture advisor | **Auditor** (Advisor) |
| 10 | `Explore` | Fast local codebase search scout | **Scout (`Local`)** / zero-LLM `srx-index` `/map` |
| 11 | `Librarian` | External documentation and RFC lookup scout | **Scout (`Lane-C External`)** |
| 12 | `Multimodal-Looker` | Screenshot and visual artifact inspector | **Observer** *(opt-in, `0` tokens when off)* |
| 13 | `Kibitzer` | Read-only sidecar memory nudge agent | **Advisory Sidecar** (`TrustRank`-clamped) |

### Core Orchestration Mechanisms
* **`ultrawork` (`ulw`) and `mass ulw`:** One prompt decomposes goals, explores the repository, dispatches parallel worker agents, and runs checks until done.
* **Multi-model fallback chains:** Maps task intents to ordered model chains so rate limits switch to the next provider without aborting the run.
* **`/hyperplan`:** Multi-persona cross-critique (`deep`, `ultrabrain`, `artistry`) checks plans before execution.
* **`Kibitzer` sidecar memory:** Read-only sidecar recalls past session context and warns before repeated errors.
* **`OmO Herdr DAG`:** Live visual Directed Acyclic Graph displays parallel agent tasks, dependencies, and status.

```mermaid
flowchart LR
    User["Operator Prompt"] --> Root["Sisyphus and Atlas"]
    Root --> Plan["Prometheus, Metis, Momus"]
    Root --> Search["Explore and Librarian"]
    Root --> Build["Sisyphus-Junior, Hephaestus, Frontend"]
    Root --> Adv["Oracle and Multimodal-Looker"]
    Root -.-> Kib["Kibitzer Sidecar"]
    Root --> DAG["OmO Herdr DAG"]
    Root --> Senpi["senpi Runtime (TS/Bun)"]
```

---

## Release Notes and Feature Evolution

* **Plugin to standalone `v5.x` (`v5.1.164`):** Decoupled from OpenCode plugin limits by running directly on `senpi` (`MIT` `pi-mono` fork).
* **Multi-agent expansion:** Grew from a small worker set to 13 named mythological personas plus `/hyperplan` cross-critique and `Kibitzer` memory.
* **Live DAG telemetry:** Added `OmO Herdr DAG` visualization for parallel execution graphs.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration scope:** Uses JSON configuration for agent-to-model assignment, fallback chains, and plugin hooks.
* **Role routing:** Binds individual named personas (`sisyphus`, `hephaestus`, `prometheus`, `oracle`, and others) to model IDs.
* **Keybindings:** Operates inside terminal/TUI command shortcuts with no OS-wide sandbox policy schema.

---

## Developer Workflow Analysis

1. The operator submits a goal prompt through `omo`, `ulw`, or `/hyperplan`.
2. `Prometheus`, `Metis`, and `Momus` draft and critique the plan using separate prompt personas.
3. `Explore` and `Librarian` gather local and external context.
4. `Sisyphus` and `Atlas` dispatch `Sisyphus-Junior`, `Hephaestus`, and `Frontend-UI-UX-Engineer` workers.
5. `Kibitzer` monitors session patterns read-only and emits advisory warnings.
6. `Herdr DAG` renders execution progress while workers share the unsandboxed host runtime.

---

## Empirical Metrics and Benchmarks

* **Upstream idle RSS and latency:** Unmeasured in published official benchmarks; inherits Bun/TypeScript process memory overhead.
* **Adoption snapshot:** `71,603` GitHub stars as of `2026-12-20` (`v5.1.164`).
* **Token cost exposure:** Parallel multi-persona fan-out across frontier models risks rapid spend without persistent SQLite reservations (`TaskUsdCap` = `` `$5.00` `` in Sharbh).

---

## Security Posture, CVEs, and User Pain Points

* **Published CVEs and GHSAs:** Zero CVEs or GHSAs disclosed for `code-yeongyu/oh-my-openagent` as of `2026-12-20`.
* **License pain point (`SUL-1.0`):** Non-OSI commercial redistribution ban bars bundling, linking, or copying OmO code or prompts into `MIT` Sharbh.
* **Runtime confinement gap:** Zero `Landlock`, `Seatbelt`, or `AppContainer` sandboxing and zero `Cedar` policy invariants.
* **Prompt-persona overlap:** Splitting routing across 13 personas increases prompt bloat and ambiguous delegation (`Sisyphus` vs `Atlas` vs `Sisyphus-Junior`; `Prometheus` vs `Metis` vs `Momus`).
* **Spend control gap:** Parallel `mass ulw` runs lack durable SQLite spend reservations, `AttemptCap` breakers, and blind holdout airlocks.

---

## SWOT Analysis

* **Strengths:** High developer adoption (`71,603` stars), rich multi-agent workflow ideas (`ulw`, `/hyperplan`, `Kibitzer`, `Herdr DAG`), and ordered fallback chains.
* **Weaknesses:** Restrictive `SUL-1.0` license, TypeScript/Bun overhead, 13 overlapping prompt personas, zero OS sandboxing, and no durable spend breakers.
* **Opportunities:** Clean-room reimplementation in pure Rust preserves strong workflow patterns while adding `Cedar` safety, `MIT` licensing, and compact `6+2` roles.
* **Threats:** License contamination if prompt text or schemas are copied, runaway multi-agent API bills, and prompt injection through external docs scouts.

---

## STRIDE Threat Model

| Threat Category | Attack Vector | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Worker impersonates orchestrator on shared host runtime | Unauthorized edits | Capability tokens and OS peer creds on `srxd` sockets (`ADR-0006`). |
| **Tampering** | Repo config weakens autonomy or model safety | Policy bypass | `ConfigLayer::UserGlobal` and `ConfigWeakenDenied` (`K-INV-13`). |
| **Repudiation** | Unrecorded parallel worker actions | Missing audit trail | Append-only hash-chained `srx-audit.db` (`7` tables, `14` triggers). |
| **Information Disclosure** | External `Librarian` scout leaks repo symbols or keys | Secret exfiltration | Lane-C `srx-proxy`, zero private context on External Scouts, and `K-INV-12`. |
| **Denial of Service** | Unbounded `mass ulw` fan-out or loop retries | API bill spike or hang | `spend_reservations`, `AttemptCap = 3`, and `V01_GOAL_MAX_STALLS = 3`. |
| **Elevation of Privilege** | `Kibitzer` memory or web text escalates tool grants | Tainted `plan/**` write | `TrustRank` non-amplification and `DeclassificationReceipt`. |

---

## Competitive Positioning and TCO

| Dimension | `OmO` (`oh-my-openagent`) | `oh-my-opencode-slim` | Sharbh (Pure Rust Target) |
| :--- | :--- | :--- | :--- |
| **License** | `SUL-1.0` (commercial ban) | `MIT` | `MIT` core |
| **Role Count** | 13 named personas | `6+2` compressed roles | `6+2` functional roles (zero idle tokens on opt-ins) |
| **Runtime Footprint (RSS)** | Bun/`senpi` (unmeasured) | Host OpenCode Bun/TS (unmeasured) | `srxd` `< 50 MB` idle RSS target |
| **Air-Gap Offline Posture** | Provider-dependent | Provider-dependent | Default `AirgapLocal` with `AvailabilityHold` |
| **Cost Controls** | Prompt/profile hints | `_modelArray` fallback | Persistent SQLite `spend_reservations` and breakers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Power user (JTBD: one-prompt multi-agent planning and execution):** Likes `ulw` and `/hyperplan` ergonomics; Sharbh delivers clean-room `/hyperplan`, `/brainstorm`, `/map`, `/work`, and `/loop` with zero `SUL-1.0` lock-in.
* **Enterprise engineer (JTBD: commercial-safe `MIT` stack with auditability):** Blocked by `SUL-1.0` redistribution limits and missing sandboxes; switching to Sharbh unblocks commercial use and compliance.
* **Cost-sensitive developer (JTBD: predictable multi-agent spend):** Switching friction drops through generic `UserGlobal` `[aliases]` and named `[presets.<name>]` profiles (`~/.config/srx/config.toml`).

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery and Mitigation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `SUL-1.0` text accidentally copied | Critical | Low | License violation | Clean-room EGM review | Zero `SUL-1.0` code, prompts, or rival mnemonics in Sharbh. |
| Overlapping persona misrouting | Medium | High | Duplicate or wasted calls | `srx-agent` role logs | Compress 13 personas into 6+2 functional roles (`FF-134`). |
| Unbounded `mass ulw` token spend | High | High | Budget overrun | `spend_reservations` | Cap `TaskUsdCap` and reserve `30%` for Stage 2 Cold Audit. |
| Advisory memory poisons worker | High | Medium | Repeated bad action | `TrustRank` check | Clamp Advisory Sidecar to read-only, zero write/net authority. |
| Prompt injection via `Librarian` | High | Medium | Malicious plan task | `SecretMatcher` | Lane-C quarantine and human `DeclassificationReceipt`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power users of `OpenCode`, `Codex`, and standalone `omo` CLI (`v5.1.164`, `71,615` stars) that want single-prompt multi-model planning (`ulw`, `/hyperplan`) and `Herdr DAG` TUI telemetry. |
| **Positioning & Messaging** | Leads as the flagship `13`-persona multi-agent harness (`Sisyphus` through `Kibitzer`) running standalone on `MIT` `senpi` (`pi-mono` fork) with model fallback chains and read-only sidecar warnings. |
| **Distribution & Acquisition Channels** | Viral GitHub adoption (`code-yeongyu/oh-my-openagent`, `71,615` stars), `omo-ai`/`oh-my-openagent` `npm` releases, standalone `omo` CLI on `senpi`, and `OpenCode`/`Codex` plugin channels. |
| **Pricing, Packaging & Monetization** | Source-available `SUL-1.0` (`NOASSERTION` on GitHub) allows personal or non-commercial internal use at `$0` but bars commercial redistribution. `senpi` is `MIT`, while `mass ulw` drives high API spend. |
| **Sales Motion & Adoption Loop** | Bottom-up developer virality powered by `ulw` shortcuts, `/hyperplan` critique, and `Herdr DAG` progress views; `MIT` derivatives such as `oh-my-opencode-slim` amplify awareness. |
| **Ecosystem, Partnerships & Moats** | `71,615`-star community scale, `senpi` runtime decoupling from `OpenCode`, and memorable persona workflows (`Kibitzer`, `Herdr DAG`) establish strong category mindshare. |
| **Retention, Expansion & Risks** | Non-OSI `SUL-1.0` restrictions block commercial bundling, and `13` personas inflate prompt tokens. `Bun`/TS runtime overhead plus absent sandboxes or SQLite breakers risk runaway bills. |

### Sharbh Counter-GTM Playbook

* **License & budget-safety displacement wedge:** Target commercial engineering teams blocked by `SUL-1.0` redistribution bans and power users frustrated by `13`-persona prompt overlap or uncapped `mass ulw` token spend.
* **Clean-room pure-Rust migration path:** Port workflows into `UserGlobal` `[aliases]` and `[presets.<name>]` (`~/.config/srx/config.toml`), and compress `13` personas into `6+2` roles (`srx-agent`, `FF-134`). Move `Herdr DAG` to `srx-kernel` plus `srx-store` (`OSC 7501`, `AdeSpanEvent`, `FF-135`), run two-stage `/hyperplan` (`Apache-2.0` `EGM`, `FF-132`, `FF-133`, `FF-136`), clamp Advisory Sidecar via `TrustRank`, and cap `TaskUsdCap` (`$5.00`) in `srx-llm` plus `srx-audit.db` (`ADR-0006`, `ADR-0007`).
* **Crisp counter-messaging:** State clearly that `MIT` Sharbh copies zero `SUL-1.0` code or prompts. It delivers commercial-safe, sandboxed, pure-Rust multi-agent orchestration inside `<50 MB` idle `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes OmO Effective Today
* Validated workflow ideas for single-prompt multi-model work: parallel DAG fan-out, provider rate-limit fallback chains, `/hyperplan` critique, `Kibitzer` read-only mistake warnings, and `Herdr` live DAG views.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Deterministic Rust Task DAG IR (`srx-kernel`, `srx-store`):** Supersedes `mass ulw` and `Herdr DAG` with SQLite-backed DAG IR enforcing single-active leases (`UNIQUE WHERE released_ns IS NULL`), `ChangeId`-keyed checkpoints, and push DAG views over `OSC 7501` and `AdeSpanEvent` (`ADR-0006`, `FF-135`).
* **Multi-model fallback chains inside `srx-llm`:** Routes `ModelIntent` presets across local (`mistral.rs`, `llama-server`, `mlx-lm`, `Exo`) and remote providers with automatic rate-limit fallback and persistent `spend_reservations` — without Bun overhead.
* **Clean-room two-stage `/hyperplan` (`srx-agent`, Apache-2.0 `EGM`):** Replaces persona-heavy `/hyperplan` with Stage 1 parallel scouts and Stage 2 blind cold audit (opt-in `--council` firewall in `v0.2.0`; `FF-132`, `FF-133`, `FF-136`).
* **Native read-only Advisory Sidecar (`srx-agent`, `srx-index`):** Queries `srx-index` and `srx-audit.db` read-only with zero write or network access and `TrustRank` non-amplification (`ADR-0007`, `FF-134`).
* **Strict `MIT` distribution:** Zero `SUL-1.0` code, prompts, or personas copied.

### Structural Weaknesses Sharbh Refuses to Inherit
* `SUL-1.0` non-OSI commercial redistribution restrictions.
* Bun/TypeScript runtime overhead and unsandboxed multi-agent execution.
* 13 overlapping mythological prompt personas instead of compiled Rust subsystems.
* Unbounded parallel token spend lacking persistent SQLite circuit breakers and blind holdout isolation.

---

## Cross-References

* [oh-my-opencode-slim Dossier](../oh-my-opencode-slim/README.md)
* [OpenCode Core Dossier](../opencode/README.md)
* [OpenCode Auth Rotation Plugins](../opencode-auth-plugins/README.md)
* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Swarm Lifecycle Architecture](../../design/swarm.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Concept Brief](../../design/sharbh.md)
* [Dossier Catalog](../README.md)
