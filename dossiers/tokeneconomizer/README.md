# TokenEconomizer

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [microsoft/TokenEconomizer](https://github.com/microsoft/TokenEconomizer)
* **Access & License:** Open-source, **MIT** (Microsoft Research, Microsoft Security, and UC Berkeley)
* **Language / Stack:** **Python** research plugin and black-box external control plane for `Claude Code`, `GitHub Copilot CLI`, `Codex CLI`, and `Pi`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **TokenEconomizer** (`microsoft/TokenEconomizer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/TokenEconomizer` | SPDX `MIT` | release `v0.1.0` | stars `9,559` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Attaches as an external plugin and lifecycle hook layer around supported CLI coding agents. |
| **TUI** | None | No interactive terminal UI for reviewing or signing extracted micro-skills. |
| **Desktop GUI** | None | No standalone desktop interface. |
| **IDE** | None | No IDE extension or visual budget HUD. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No native mobile client. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Periodic micro-skill review (`k=3` sessions):** Reviews recent sessions periodically to validate recurring repo facts and drop contradicted entries dynamically.
* **Unused tool pruning thresholds (`p`, `m`, `s`):** Omits tool schemas unused across `p` prompts / `m` sessions / `s` consecutive sessions with single-command restore.
* **Real-time loop guard:** Monitors trajectory errors and pauses/reroutes recursive edit-and-fail loops before draining budgets.
* **Zero-modification wrapper:** Operates strictly as a black-box plugin without altering model weights or agent source code.

---

## Core Concepts & Technical Mechanisms

`TokenEconomizer` (`microsoft/TokenEconomizer`) is an `MIT` experience-driven, black-box cost-control plane from Microsoft Research, Microsoft Security, and UC Berkeley that lowers repeated coding-agent token bills across long-lived repos.

* **Black-box control plane:** Requires zero model fine-tuning and zero changes to host agent source (`Claude Code`, `Codex CLI`, `Copilot CLI`, `Pi`).
* **Cross-session memory (`Micro-Skills`):** Extracts repo-specific build scripts, test commands, and env hints from completed sessions and injects them at session start.
* **Dynamic fact eviction:** Reviews sessions periodically (`k=3`) and drops micro-skills that contradict newer repository reality.
* **Unused tool pruning:** Measures per-repo tool utilization and drops uncalled tool definitions past `(p, m, s)` thresholds to shrink prompt size.
* **One-command tool restore:** Lets developers re-enable pruned tool schemas quickly when an edge-case task needs them.
* **Failure-loop intervention:** Watches active trajectories for repetitive edit-and-fail cycles and injects corrective nudges or pauses runaway loops.
* **Reported `SWE-Bench` savings:** Evaluations on `277` tasks report `18.4%` to `30.9%` lower mean token cost with broadly stable `Pass@1` success.
* **KV-cache prefix conflict:** Mutating injected micro-skills or tool lists dynamically invalidates provider `KV-cache` prefixes, risking higher input-token costs on cached APIs.
* **Stored-injection hazard:** Auto-extracted persistent micro-skills create durable cross-session prompt-injection vectors if fed untrusted files or outputs.
* **Brittle hook dependency:** Black-box plugin hooks break whenever host CLIs change lifecycle hook contracts or log formats.

```mermaid
flowchart LR
    Past["Completed Agent Sessions"] --> Extract["Micro-Skill Extractor (k=3 Review)"]
    Extract --> Prefix["Prompt Prefix (Micro-Skills + Pruned Tools)"]
    Prefix -.KV-cache invalidation risk.-> CLI["Host CLI (Claude / Codex / Copilot / Pi)"]
    CLI --> Guard["Real-Time Failure-Loop Intervention"]
    Sharbh["Sharbh srx-router (Immutable Prefix) + srx-memory (Signed Gate)"] -.supersedes.-> Prefix
```

---

## Release Notes and Feature Evolution

* **`v0.1.0` (verified `2026-12-20`, `9,508` stars):** Initial public `MIT` research release spanning `Claude Code`, `GitHub Copilot CLI`, `Codex CLI`, and `Pi`.
* **Evaluation publication (`277` `SWE-Bench` tasks):** Reported `18.4%–30.9%` lower mean token costs across every evaluated repository cell with stable `Pass@1` rates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Review interval (`k=3`) | Control plane | Audits recent sessions for recurring repo facts | `srx-dream` periodic review with `TrustRank` |
| Prune thresholds (`p`, `m`, `s`) | Tool manager | Drops unused tool schemas after idle window | On-demand `MCP` tool discovery (cache-safe) |
| Restore command | CLI | Re-enables a pruned tool schema | Automatic capability lookup in `srx-agent` |
| Loop guard | Runtime hook | Pauses/reroutes repeated failure loops | Hash-based Rust circuit breaker (`0` LLM tokens) |
| `Micro-Skills` store | Local file | Persists repo hints injected at start | Quarantined `srx-memory` pending approval |
| Supported hosts | Adapters | `Claude Code`, `Codex`, `Copilot CLI`, `Pi` | First-party `srx-agent` + `ACP` `Interop` |

---

## Developer Workflow Analysis

1. **Session observation:** Plugin captures completed trajectories, errors, and tool-call counts across repeated tasks in one repository.
2. **Fact & tool distillation:** Every `k=3` sessions, controller promotes recurring repo hints into micro-skills and prunes uncalled tool schemas past thresholds.
3. **Runtime guard:** During active runs, loop intervention interrupts repetitive error spirals before token bills explode.
4. **Sharbh upgrade:** `srx-router` keeps system prompts and core tool lists immutable for `KV-cache` stability, gates promoted facts behind `srx-oracle` / operator sign-off, and halts loops in pure Rust with zero extra LLM calls.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,508` GitHub stars on `microsoft/TokenEconomizer`, release `v0.1.0`, pushed `2026-12-18`, SPDX `MIT`.
* **Upstream-reported `SWE-Bench` results (`277` tasks, `Unmeasured` independently in Sharbh):**
  * Mean token cost reduction: `18.4%` to `30.9%` across tested agent-model pairs.
  * Cost dropped across every evaluated repository while `Pass@1` remained broadly stable.
* **Cache-prefix penalty:** Net savings under aggressive Anthropic/OpenAI `KV-cache` warm-prefix billing inside Sharbh remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Stored prompt-injection risk (pain point):** Automatically persisting micro-skills extracted from untrusted repo files or tool output lets one poisoned session steer all future sessions.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `microsoft/TokenEconomizer` `v0.1.0` as of `2026-12-20`; track stored-injection and lifecycle-hook security tightly.
* **`KV-cache` invalidation (pain point):** Mutating prompt prefixes with changing micro-skills or pruned tools busts cached prefixes, raising costs on high-cache-hit providers.
* **Blind tool removal (pain point):** Pruning rarely used recovery or security tools hides them precisely during rare incident responses.
* **Zero provenance review UI (pain point):** Lacks a visual diff/approval UI to inspect, sign, or revoke learned micro-skills.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong Microsoft Research / UC Berkeley pedigree (`9,508` stars, `MIT`); black-box zero-weight-change design; `18.4%–30.9%` reported `SWE-Bench` cost savings; clear 3-pillar decomposition (micro-skills, pruning, loop guard). |
| **Weaknesses** | Dynamic prefix edits invalidate provider `KV-cache`; auto-extracted micro-skills risk durable stored prompt injection; blind pruning hides rare safety tools; brittle CLI hook coupling; no review/approval UI. |
| **Opportunities** | Combining Sharbh's immutable `KV-cache` prefix discipline, `srx-memory` human/oracle approval gates, and zero-token Rust loop breakers captures equal savings safely. |
| **Threats** | Upstream CLI hook changes breaking plugins; real-world cached-billing regressions offsetting naive prompt-size cuts. |

### Strategic Takeaways

* **SO:** Preserve immutable system/tool prefixes inside `srx-router` and append variable repo facts strictly after cache breakpoints (`ADR-0006`).
* **WO:** Quarantine auto-extracted repo facts in untrusted `srx-memory` storage until verified by `srx-oracle` or signed human approval.
* **ST:** Keep rare security/recovery tools discoverable via on-demand `MCP` loading instead of blind deletion.
* **WT:** Run loop circuit breakers deterministically in pure Rust (hashing edit-and-fail states) with zero extra LLM calls.

---

## Competitive Positioning and TCO

| Dimension | `TokenEconomizer` (`v0.1.0`) | `LLMLingua` / Compression | `srx-router` + `srx-memory` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API | `MIT` (`$0`) + compute | `MIT` (`$0`) | `MIT` core, cache-safe |
| **Idle Footprint** | Hook plugin around CLIs | Local transformer model | In-process Rust inside `srxd` | Zero extra daemon/model |
| **Offline / Air-Gap** | Needs host CLI | Local model weights | Fully offline | `AirgapLocal` default |
| **KV-Cache Hygiene** | Dynamic prefix churn risk | Alters prompt tokens | Immutable prefix + breakpoints | Maximum cache hit rate |
| **Memory Trust** | Auto-extracted unreviewed | N/A | Quarantined + oracle/human gate | Zero stored injection |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **FinOps / Eng Manager** | Cut recurring agent token spend without lowering `Pass@1`. | Agents rediscover build/test cmds and loop on failures. | Low; `MIT` control-plane concepts. | Built-in `srx-router` cache stability + 5-breaker caps. |
| **Security Engineer** | Prevent persistent cross-session prompt-injection poisoning. | Unreviewed micro-skills persist tainted repo hints. | Low; add `TrustRank` quarantine gate. | Signed `srx-memory` approval UI + `TrustRank`. |
| **Coding Agent User** | Keep rare recovery/security tools available during incidents. | Aggressive pruning removes tools right when needed. | Zero; on-demand `MCP` catalog. | Capability-aware lazy tool discovery. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Poisoned repo README plants fake test command as micro-skill. | Periodic `k=3` validation drops contradictions. | Attacker-controlled repo persists false facts across runs. |
| **Tampering** | Compromised session injects malicious instruction into memory store. | None beyond periodic contradiction checks. | Needs `TrustRank` quarantine + human/`srx-oracle` gate. |
| **Repudiation** | Silent micro-skill edit alters future runs with no diff trail. | Local file state only. | Needs versioned, reviewable `srx-audit.db` promotion logs. |
| **Information Disclosure** | Extracted micro-skill copies env secret into persistent store. | General repo facts targeted. | Run Sharbh linear-time secret matcher before persisting. |
| **Denial of Service** | Prefix mutation busts `KV-cache`, spiking input-token cost. | Shrinks raw prompt token count. | Must benchmark net cost under warm `KV-cache` billing. |
| **Elevation of Privilege** | Pruned safety tool bypassed or poisoned hint weakens policy. | Restore command recovers pruned tools. | Keep `Cedar` `AgentPolicyGate` non-prunable. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stored prompt injection in micro-skills** | Critical | Medium | Persistent poisoned behavior across sessions | `TrustRank` review UI | Quarantine hints; require signed promotion. |
| **KV-cache bust raises net token bill** | Medium | High | Higher input spend on cached providers | Cache-hit telemetry | Freeze prefix; append dynamic hints after breakpoint. |
| **Safety/recovery tool pruned blindly** | High | Medium | Agent stalls or skips check on rare error | Tool-miss diagnostic | Never prune security tools; load others on demand. |
| **Host CLI hook API change breaks plugin** | Medium | High | Silent loss of cost control | Hook error log | Build cost/loop control natively inside `srxd`. |
| **False-positive loop guard stops valid fix** | Low | Medium | Extra manual resume step | Guard event receipt | Hash exact edit-and-fail tuples; allow operator override. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets FinOps leads, AI engineering managers, and CLI agent users cutting recurring token bills on long-lived repositories without fine-tuning models. |
| **Positioning & Messaging** | Positions as an `MIT` black-box cost-control plane (`v0.1.0`, `9,559` stars) from `Microsoft Research`, `Microsoft Security`, and `UC Berkeley` cutting `SWE-Bench` token spend `18.4%` to `30.9%`. |
| **Distribution & Acquisition Channels** | Distributes via `microsoft/TokenEconomizer` on `GitHub`, `Microsoft Research` publications, and lifecycle plugin hooks for `Claude Code`, `Codex CLI`, `GitHub Copilot CLI`, and `Pi`. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT` (`$0` research plugin; `Undisclosed` commercial plans while users save directly on external provider token bills). |
| **Sales Motion & Adoption Loop** | Developers attach the zero-modification `Python` hook, distill repo facts every `k=3` sessions, prune unused tools at `(p, m, s)`, and trigger loop guards. |
| **Ecosystem, Partnerships & Moats** | Built on empirical `277`-task `SWE-Bench` evidence and drop-in black-box compatibility across four major terminal coding CLIs. |
| **Retention, Expansion & Risks** | Expands via cross-session micro-skills; risks include `KV-cache` prefix invalidation under cached billing, stored cross-session prompt injection, blind safety-tool pruning, and brittle host CLI hooks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Capture cost-focused teams hitting `KV-cache` prefix busts, stored prompt-injection exposure in unreviewed micro-skills, or broken `Python` lifecycle hooks across external CLIs.
* **Migration & proof-of-value:** Replace external hooks with `srx-router` immutable `KV-cache` prefixes (`ADR-0006`) and `TrustRank`-quarantined `srx-memory` gated by `srx-oracle`. Add lazy `srx-mcp` discovery and zero-token `srx-kernel` hash loop breakers.
* **Counter-messaging:** Match `TokenEconomizer` cost reductions natively inside `MIT` `srxd` with zero extra `Python` hook fragility, non-prunable `Cedar` `AgentPolicyGate` tools, and full diff/revoke audit trails in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes TokenEconomizer Effective Today

* Proves repeatable black-box token cost drops (`18.4%–30.9%` reported on `277` `SWE-Bench` tasks) via micro-skills, unused-tool pruning, and loop intervention without modifying model weights (`9,508` stars, `MIT`).

### How Sharbh Outperforms or Uses It

* **Cache-stable prefix discipline (`srx-router`):** Keeps system prompts and core tool lists immutable to maximize provider `KV-cache` hits, appending variable context strictly after cache breakpoints.
* **Quarantined signed memory (`srx-memory`):** Holds extracted repo facts untrusted until human approval or deterministic `srx-oracle` checks promote them, with full diff/revoke UI.
* **Zero-token Rust loop breaker:** Hashes edit-and-fail trajectories in `srx-kernel` and halts stalled workers with zero extra LLM calls.
* **Capability-aware tool loading:** Keeps base schemas compact via lazy `MCP` discovery without blindly deleting security tools.

### Structural Weaknesses Sharbh Refuses to Inherit

* Dynamic prompt-prefix mutations that break provider `KV-cache` economics.
* Unreviewed auto-persisted micro-skills creating stored prompt-injection paths.
* Brittle black-box CLI hook wrappers lacking deterministic loop detection or approval UI.

---

## Primary Sources

* [microsoft/TokenEconomizer GitHub repository](https://github.com/microsoft/TokenEconomizer)
* [Microsoft Research — TokenEconomizer Announcement](https://www.microsoft.com/en-us/research/)
* [TokenEconomizer Releases (`v0.1.0`)](https://github.com/microsoft/TokenEconomizer/releases)

---

## Cross-References

* [LLMLingua Dossier](../llmlingua/README.md)
* [Manifest Dossier](../manifest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
