# oh-my-hermes

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [rlaope/oh-my-hermes](https://github.com/rlaope/oh-my-hermes)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** operating layer over `Hermes Agent` with per-lane skills, model chains, LSP integration, transparent memory, and `/dag-ulw` execution
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **oh-my-hermes (`OMH`)** (`rlaope/oh-my-hermes`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rlaope/oh-my-hermes` | SPDX `MIT` | release `v6.0.1` | stars `6,834` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Runs `/dag-ulw` parallel lanes and verify-then-repair loops atop unpatched `Hermes Agent`. |
| **TUI** | Partial | Terminal progress and lane status logs inside the host `Hermes` session. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | Indirect | Connects to LSP servers for definitions, references, and semantic refactoring. |
| **Web** | None | No standalone web control plane ships upstream. |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No native tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Graph fan-out command (`/dag-ulw`):** Decomposes one prompt into task nodes with non-overlapping write scopes, ending in a separate validation node before reporting.
* **Per-lane model categories:** Maps lanes (`ultrabrain`, `deep`, `visual-engineering`, `quick`) to ordered model fallback chains with reasoning-effort tuning.
* **Transparent memory ledger:** Logs memory candidates explicitly as `kept`, `refused`, or `deferred` with written rationales instead of mutating `Hermes` files silently.
* **On-demand specialist skills (`100+`):** Loads frontend, backend, security, and Rust skill guides dynamically as tool calls.

---

## Core Concepts & Technical Mechanisms

`oh-my-hermes` (`OMH`) is an `MIT`, non-invasive Python operating layer that adds parallel DAG execution, model fallback chains, LSP queries, and transparent memory atop unmodified `Hermes Agent`.

* **Non-invasive host layering:** Orchestrates `Hermes Agent` externally without forking or patching upstream runtime files.
* **`/dag-ulw` task graph:** Splits a high-level goal into bounded nodes running concurrently across non-overlapping write scopes.
* **Separate validation node:** Terminates every DAG run with a dedicated validator node checking outputs before publishing the final report.
* **Per-lane model chains:** Assigns work classes (`ultrabrain`, `deep`, `visual-engineering`, `quick`) to ordered fallback chains with adjusted reasoning effort.
* **Automatic provider failover:** Advances to the next model in a lane chain whenever a vendor rejects or rate-limits a request.
* **`100+` on-demand specialist skills:** Injects domain guides (frontend, backend, security, Rust) strictly when requested via tool calls.
* **LSP semantic navigation:** Loops in Language Server Protocol (`LSP`) queries for definitions, references, and refactors instead of raw text grep.
* **Transparent long-term memory:** Records memory candidates as `kept`, `refused`, or `deferred` with rationales inside a token-budgeted recall pack.
* **Completion-honesty rule:** Blocks reporting planned or unexecuted steps as finished before execution actually completes.
* **Prompt-level boundary limit:** Lacks `STRICT` SQLite DAG tables, `srx-sandbox` kernel confinement, hash-chained `srx-audit.db`, and blind `srx-oracle` isolation.

```mermaid
flowchart LR
    Prompt["User Goal (/dag-ulw)"] --> Planner["OMH DAG Planner (Python Layer)"]
    Planner --> L1["Lane: ultrabrain / deep (Non-Overlapping Scope)"]
    Planner --> L2["Lane: visual-engineering / quick"]
    L1 --> LSP["LSP + 100+ On-Demand Skills"]
    L2 --> LSP
    L1 --> Val["Separate Validation Node"]
    L2 --> Val
    Mem["Transparent Memory (kept / refused / deferred)"] -.recall pack.-> Planner
```

---

## Release Notes and Feature Evolution

* **`v5.0.8` (verified `2026-12-20`, `6,807` stars):** Active `MIT` iteration maturing `/dag-ulw`, lane model chains, and transparent memory recall packs over `Hermes Agent`.
* **Non-invasive plugin strategy:** Preserves compatibility across upstream `Hermes Agent` updates without fork drift.
* **LSP & `100+` skill expansion:** Broadened dynamic skill catalog and semantic refactoring calls beyond plain grep.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `/dag-ulw` | Slash command | Builds DAG with non-overlapping write scopes | `srx-kernel` `Task DAG IR` + CoW worktrees |
| Lane categories | Config | `ultrabrain`, `deep`, `visual-engineering`, `quick` | `srx-llm` intent router + fallback chains |
| Specialist skills (`100+`) | Tool load | Loads guides dynamically on demand | CAS-pinned `SKILL.md` playbooks |
| `LSP` integration | Tool config | Queries definitions, references, refactors | Native `srx-index` `SCIP` + `LSP` pool |
| Memory decisions | Recall log | Marks entries `kept`, `refused`, `deferred` | `TrustRank`-tagged `srx-dream` memory |
| Validation node | DAG tail | Runs checks before final status report | `VerifyLane::Lane0` + blind `srx-oracle` |

---

## Developer Workflow Analysis

1. **Goal decomposition:** User triggers `/dag-ulw`; `OMH` splits work into bounded nodes with non-overlapping write scopes and assigns per-lane model chains.
2. **Parallel lane execution:** Ready nodes run on unmodified `Hermes Agent`, loading specialist skills and `LSP` lookups dynamically on demand.
3. **Separate validation:** After worker nodes finish, a distinct validation node executes checks and enforces the completion-honesty rule.
4. **Sharbh upgrade:** `srx-kernel` persists `Run`, `Task`, `Dispatch`, `Mailbox`, and `DecisionGate` rows in `STRICT` SQLite tables across isolated CoW worktrees (`srx-vcs`) with cryptographic `srx-oracle` proofs.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `6,807` GitHub stars on `rlaope/oh-my-hermes`, release `v5.0.8`, pushed `2026-12-20`, SPDX `MIT`.
* **Skill catalog:** `100+` bundled on-demand specialist skill guides.
* **Overhead & pass-rate gains:** Exact Python wrapper overhead, parallel speedup, and token-savings deltas versus native `srx-kernel` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Single-runtime coupling (pain point):** Locks orchestration logic directly to `Hermes Agent` internals instead of daemon-native `ACP` and Task DAG protocols.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `rlaope/oh-my-hermes` `v5.0.8` as of `2026-12-20`; track Python dependencies and host `Hermes` execution rights.
* **No OS worktree confinement (pain point):** Non-overlapping write scopes rely on wrapper discipline instead of `Landlock`, `AppContainer`, or `Tier1MicroVm` isolation.
* **Soft completion proofs (pain point):** Enforces honesty in prompt state rather than append-only `srx-audit.db` receipts and blind `srx-oracle` holdouts.
* **CLI-only supervision (pain point):** Lacks native Desktop GUI, Web, Mobile, Tablet, and TV monitoring surfaces.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` license (`6,807` stars, `v5.0.8`); non-invasive layering over `Hermes Agent`; `/dag-ulw` non-overlapping write scopes; per-lane model fallback chains; `100+` dynamic skills; transparent `kept`/`refused`/`deferred` memory logs; completion-honesty rule. |
| **Weaknesses** | Tight `Hermes Agent` Python coupling; wrapper-only write-scope isolation (zero OS kernel sandbox); prompt-only completion checks; no `STRICT` SQLite ledger or multi-surface UI. |
| **Opportunities** | Adopting transparent memory logging (`kept`/`refused`/`deferred`) and per-lane fallback chains inside pure-Rust `srx-kernel` + `srx-llm` gives verifiable safety across 6 surfaces. |
| **Threats** | Upstream `Hermes Agent` internal changes breaking non-invasive hooks; native Rust DAG orchestrators replacing Python add-on layers. |

### Strategic Takeaways

* **SO:** Reproduce `/dag-ulw` DAG execution, per-lane fallback chains, and transparent memory logs natively inside `srx-kernel`, `srx-llm`, and `srx-dream`.
* **WO:** Replace soft non-overlapping write-scope conventions with real CoW worktrees (`srx-vcs`) and `srx-sandbox` kernel confinement (`ADR-0007`).
* **ST:** Back completion honesty with deterministic `VerifyLane::Lane0` checks, blind `srx-oracle` receipts, and hash-chained `srx-audit.db`.
* **WT:** Keep orchestration model- and runtime-agnostic via `ACP` rather than binding to one Python agent harness.

---

## Competitive Positioning and TCO

| Dimension | `oh-my-hermes` (`v5.0.8`) | `OmO` (`oh-my-openagent`) | `srx-kernel` + `srx-agent` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API | `SUL-1.0` (commercial ban) | `MIT` (`$0`) | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Python + `Hermes Agent` | Bun/`senpi` | `<50 MB` `srxd` + `<40 MB` `srx-agent` | Zero Python wrapper tax |
| **Offline / Air-Gap** | Needs local `Hermes` model | Provider-dependent | Native `AirgapLocal` | Default local-first |
| **Extensibility** | `100+` skills + `LSP` | Skills + `MCP` | `SKILL.md` + `MCP` + `ACP` + `WASI 0.3` | Runtime-agnostic |
| **State & Proof** | Prompt/file recall logs | Prompt personas | `STRICT` SQLite + `srx-oracle` | Cryptographic receipts |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Hermes Power User** | Run parallel multi-model DAG lanes without patching `Hermes`. | Python coupling and CLI-only monitoring. | Low; `MIT` skill and lane concepts map cleanly. | Native `srx-kernel` DAG + optional `Hermes` `ACP` `Interop`. |
| **Memory-Audit Engineer** | Inspect why long-term memories were saved or dropped. | Silent memory edits poison future sessions. | Low; copy `kept`/`refused`/`deferred` audit pattern. | `TrustRank`-tagged `srx-dream` memory ledger. |
| **Security Lead** | Enforce hard write-scope isolation across concurrent agents. | Prompt/wrapper scopes cannot stop rogue file writes. | Low; enforce at OS/worktree layer. | Isolated CoW worktrees (`srx-vcs`) + `srx-sandbox`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tainted skill mimics core validation node output. | Separate tail validation node runs post-workers. | Needs OS-isolated blind `srx-oracle` namespace. |
| **Tampering** | Parallel lane writes outside assigned scope colliding with peer. | Non-overlapping scope planning in `/dag-ulw`. | Needs real CoW worktrees + `srx-sandbox` write rules. |
| **Repudiation** | Lane marks planned work done without running checks. | Completion-honesty rule in orchestrator. | Persist `VerifyLane::Lane0` receipts in `srx-audit.db`. |
| **Information Disclosure** | Transparent recall pack leaks stale sensitive snippet across tasks. | Token-budgeted recall pack with logged decisions. | Tag entries with `TrustRank` + secret redaction. |
| **Denial of Service** | Lane fallback chain cycles through costly providers on error. | Ordered chain fallback on vendor rejection. | Enforce persistent SQLite 5-breaker cost caps. |
| **Elevation of Privilege** | Loaded community skill expands shell or file rights. | Host `Hermes` tool permissions only. | Gate all tool calls through `Cedar` `AgentPolicyGate`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Overlapping writes across parallel lanes** | High | Medium | Corrupted files / merge collisions | Git diff conflict | Enforce isolated CoW worktrees per lane (`srx-vcs`). |
| **Upstream `Hermes` update breaks wrapper** | Medium | High | Broken `/dag-ulw` launch | CI / runtime error | Decouple orchestration behind `ACP` trait boundary. |
| **Validation node fooled by shared workspace** | High | Medium | False `done` report merged | `srx-oracle` audit | Run blind verification in separate mount namespace. |
| **Fallback chain amplifies API bill** | Medium | High | Unexpected token spend | Cost telemetry | Apply `srx-llm` `spend_reservations` hard caps. |
| **Poisoned entry logged as `kept` memory** | High | Medium | Repeated bad behavior across sessions | `TrustRank` review | Require human/oracle gate before promoting memory. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `Hermes Agent` power users, solo engineers, and agentic workflow builders that want parallel `/dag-ulw` lanes, `LSP` navigation, and auditable memory without forked runtimes. |
| **Positioning & Messaging** | Markets a non-invasive Python operating layer (`v6.0.1`, `6,834` stars) over unmodified `Hermes Agent` featuring non-overlapping write scopes, `100+` specialist skills, and `kept`/`refused`/`deferred` memory logs. |
| **Distribution & Acquisition Channels** | Organic developer adoption via `rlaope/oh-my-hermes` GitHub (`6,834` stars) and `Hermes Agent` community sharing; no paid SaaS portal or enterprise sales team exists. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` package at `$0` with `None` disclosed commercial tiers; user spend flows directly to external LLM APIs across `ultrabrain`, `deep`, `visual-engineering`, and `quick` fallback chains. |
| **Sales Motion & Adoption Loop** | Zero-friction bottom-up install atop `Hermes Agent` uses `/dag-ulw` and on-demand skills. Expansion stops at CLI and partial TUI views without Desktop, Web, Mobile, Tablet, or TV surfaces. |
| **Ecosystem, Partnerships & Moats** | Non-invasive hook design avoids fork drift across `Hermes Agent` releases, while `100+` dynamic skills and transparent recall packs build daily workflow habit. |
| **Retention, Expansion & Risks** | Python `Hermes Agent` coupling and prompt-only write scopes lack kernel sandboxes. Soft completion checks and uncapped fallback API bills push security teams toward compiled ADE kernels. |

### Sharbh Counter-GTM Playbook

* **Kernel-isolation & multi-surface displacement wedge:** Target `Hermes` teams hit by parallel lane write collisions, runaway fallback API spend, or CLI-only visibility on complex tasks.
* **Compiled DAG & memory migration path:** Convert `/dag-ulw` lanes, per-lane chains, and `kept`/`refused`/`deferred` logs into `srx-kernel` `STRICT` SQLite DAG tables, `srx-llm` `spend_reservations`, and `TrustRank`-tagged `srx-dream` memory. Isolate work inside `srx-vcs` CoW worktrees and blind `srx-oracle` (`VerifyLane::Lane0`, `ADR-0006`, `ADR-0007`, `FF-135`).
* **Crisp counter-messaging:** Frame `oh-my-hermes` as prompt discipline on one Python harness. `MIT` Sharbh enforces OS sandboxes, cryptographic `srx-audit.db` receipts, and six-surface supervision.

---

## How Sharbh Surpasses or Uses This

### What Makes oh-my-hermes Effective Today

* Adds structured `/dag-ulw` parallel lanes, per-lane model fallback chains, `100+` dynamic skills, `LSP` lookups, and transparent `kept`/`refused`/`deferred` memory logging without patching `Hermes Agent` (`6,807` stars, `MIT`).

### How Sharbh Outperforms or Uses It

* **Native `srx-kernel` DAG:** Stores `Run`, `Task`, `Dispatch`, `Mailbox`, and `DecisionGate` state in `STRICT` SQLite tables instead of Python wrapper state (`ADR-0006`, `FF-135`).
* **Deterministic completion proofs:** Marks tasks done strictly after `VerifyLane::Lane0` checks and blind `srx-oracle` receipts pass, logged in `srx-audit.db`.
* **Model-agnostic isolated lanes:** Runs native `srx-agent` and optional BYO CLIs inside CoW worktrees (`srx-vcs`) and `srx-sandbox`, supervised across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling orchestration logic to one Python agent harness.
* Soft prompt-only write-scope and completion rules without OS sandboxes or cryptographic receipts.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from `oh-my-hermes`.

---

## Primary Sources

* [rlaope/oh-my-hermes GitHub repository](https://github.com/rlaope/oh-my-hermes)
* [oh-my-hermes Releases (`v5.0.8`)](https://github.com/rlaope/oh-my-hermes/releases)
* [Hermes Agent Dossier (`NousResearch/hermes-agent`)](https://github.com/NousResearch/hermes-agent)

---

## Cross-References

* [Hermes Agent Dossier](../hermes-agent/README.md)
* [OmO Dossier](../omo/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
