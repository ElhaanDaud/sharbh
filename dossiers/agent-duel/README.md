# Agent Duel

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [bottomless/agent-duel](https://github.com/bottomless/agent-duel)
* **Access & License:** Open-source copyleft, **AGPL-3.0-or-later** *(verified via GitHub `/license` API; flagged `NOASSERTION` by classifier; clean-room reference only — excluded from Sharbh core)*
* **Language / Stack:** **TypeScript** desktop app running blind A/B model duels in separate Git worktrees over bundled `OpenCode`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Agent Duel** (`bottomless/agent-duel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bottomless/agent-duel` | SPDX `NOASSERTION` | release `v0.4.0-beta.33` | stars `112` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-driven GUI workflow rather than a headless CLI evaluation runner. |
| **TUI** | None | No interactive terminal UI ships upstream. |
| **Desktop GUI** | Native | Side-by-side blind A/B comparison app masking model names until after voting. |
| **IDE** | None | No IDE extension ships upstream. |
| **Web** | Partial | Aggregated crowdsourced votes feed an external public leaderboard (`agentduel.com`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Head-to-head & single-agent modes:** Supports two-agent blind battles plus standard single-agent coding continuation.
* **Vote-before-reveal lock:** Hides model and provider identities until the developer casts a preference vote.
* **Free inference options:** Bundles hosted/free inference tiers alongside standard cloud models via `OpenCode`.
* **Winning-worktree continuation:** Promotes the chosen patch worktree directly into active development rather than discarding duel output.

---

## Core Concepts & Technical Mechanisms

Agent Duel (`bottomless/agent-duel`) is an `AGPL-3.0-or-later` TypeScript desktop application for blind side-by-side coding-agent evaluations running inside isolated Git worktrees.

* **Blind A/B worktree duels:** Dispatches one prompt to two masked models inside separate Git worktrees so reviewers judge diffs free of brand bias.
* **Vote-before-reveal UX:** Locks model names behind anonymous labels until the user selects a winner.
* **Direct winner continuation:** Keeps the winning Git worktree intact so development continues directly from the chosen patch.
* **Bundled `OpenCode` runner:** Relies on `OpenCode` for model execution rather than an engine-agnostic pure-Rust daemon.
* **External public leaderboard:** Sends anonymized vote outcomes upward to `agentduel.com` rankings.
* **Dual execution modes:** Switches between blind head-to-head battles and single-agent task execution.
* **`AGPL-3.0-or-later` boundary:** Strong network copyleft bars reusing any code, prompts, or schemas inside `MIT` Sharbh.
* **Human-only preference gap:** Records subjective votes without deterministic `VerifyLane::Lane0` checks or blind `srx-oracle` holdout scores.
* **Local privacy conflict:** Default leaderboard telemetry conflicts with strict `AirgapLocal` development policies.
* **Beta churn (`v0.4.0-beta.33`):** Rapid pre-1.0 iteration across a small contributor base (`112` stars).

```mermaid
flowchart LR
    Prompt["Task Prompt"] --> W1["Worktree A (Masked Agent 1)"]
    Prompt --> W2["Worktree B (Masked Agent 2)"]
    W1 --> Blind["Blind Side-by-Side Diff + Lane0 / srx-oracle Evidence"]
    W2 --> Blind
    Blind --> Vote["Vote-Before-Reveal (Local srx-kernel.db)"]
    Vote --> Keep["Promote Winning CoW Worktree"]
```

---

## Release Notes and Feature Evolution

* **`v0.4.0-beta.33` (verified `2026-12-20`, `112` stars):** Active beta TypeScript desktop releases under `AGPL-3.0-or-later` (GitHub classifier reports `NOASSERTION`).
* **Leaderboard integration:** Connected local duel votes to public crowdsourced rankings on `agentduel.com`.
* **Worktree continuation:** Enabled carrying winning duel patches straight forward inside active repos.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Head-to-head mode | Duel UI | Runs 2 masked agents in parallel worktrees | Built-in `srx duel` (`v0.2.0`) |
| Single-agent mode | UI toggle | Runs 1 agent without battle UI | Standard `srx-agent` session |
| Vote-before-reveal | Review gate | Masks model IDs until vote cast | Preserved in `srx duel` diff UI |
| Leaderboard upload | Telemetry | Sends anonymized votes externally | **Off** by default (`AirgapLocal` SQLite) |
| Bundled `OpenCode` | Runtime | Executes cloud model loops | Model-agnostic `srx-llm` + `ACP` |
| Winning worktree | Git state | Keeps winner branch, drops loser | Instant CoW worktree promotion (`srx-vcs`) |

---

## Developer Workflow Analysis

1. **Task launch:** Developer submits one coding task to Agent Duel; app spawns two isolated Git worktrees running masked models via `OpenCode`.
2. **Blind diff inspection:** Reviewer evaluates both patches side by side without seeing model or vendor labels.
3. **Vote & reveal:** After casting a vote, identities reveal and the winning worktree continues directly forward.
4. **Sharbh upgrade (`srx duel`):** Pairs blind diff review with deterministic `VerifyLane::Lane0` and `srx-oracle` scores, stores ratings strictly locally inside `srx-kernel.db`, and runs local weights or BYOK under `srx-sandbox`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `112` GitHub stars on `bottomless/agent-duel`, release `v0.4.0-beta.33`, pushed `2026-12-19`, SPDX `NOASSERTION` (`AGPL-3.0-or-later`).
* **Double-run cost multiplier:** Running two agents per task doubles inference spend and CPU/worktree load unless using local weights or free tiers.
* **Win-rate accuracy & RSS:** Exact desktop RSS and correlation between blind human votes and `srx-oracle` pass rates remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0-or-later` copyleft (pain point):** Strong network copyleft prohibits copying code, prompts, or UI schemas into `MIT` Sharbh.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `bottomless/agent-duel` `v0.4.0-beta.33` as of `2026-12-20`; track `OpenCode` and Electron/desktop dependency CVEs.
* **Telemetry upload clash (pain point):** External public leaderboard reporting clashes with `AirgapLocal` enterprise confidentiality.
* **Single-engine coupling (pain point):** Bundling `OpenCode` limits local-weight, `srx-sandbox`, and BYO-CLI comparisons.
* **Subjective-only scoring (pain point):** Human preference votes can reward plausible-looking patches that fail hidden unit tests.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Crisp vote-before-reveal blind A/B UX eliminating brand bias; promotes winning worktree directly; dual head-to-head and single-agent modes. |
| **Weaknesses** | `AGPL-3.0-or-later` bars reuse inside `MIT` Sharbh; small beta ecosystem (`112` stars); bundled `OpenCode` coupling; external leaderboard telemetry clashes with `AirgapLocal`; lacks objective test-oracle scoring. |
| **Opportunities** | Built-in `MIT` `srx duel` (`v0.2.0`) combines blind diff voting with `VerifyLane::Lane0` and `srx-oracle` evidence plus local-only ratings inside `srx-kernel.db`. |
| **Threats** | Double inference spend discouraging routine duel use unless paired with local quantized models or `srx-llm` budget caps. |

### Strategic Takeaways

* **SO:** Ship native `MIT` `srx duel` atop `srx-vcs` CoW worktrees and `srx-ui` diff views with zero `AGPL-3.0` code reuse.
* **WO:** Attach objective `VerifyLane::Lane0` and `srx-oracle` pass/fail badges to blind duel cards before revealing model names.
* **ST:** Store duel votes and Elo ratings strictly locally inside `srx-kernel.db` with zero default external upload.
* **WT:** Guard double-run token costs via `srx-llm` budget breakers and support local quantized weights head-to-head.

---

## Competitive Positioning and TCO

| Dimension | `Agent Duel` (`v0.4.0-beta.33`) | `SWE-Bench` / Static Evals | `srx duel` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0-or-later` + API | Open datasets + API | `MIT` (`$0`) + BYOK/local | `MIT` core, local-first |
| **Idle Footprint** | TS desktop + bundled `OpenCode` | Batch scripts | Built into `<50 MB` `srxd` | CoW worktree efficiency |
| **Offline / Air-Gap** | Leaderboard upload risk | Offline local harness | Fully local `srx-kernel.db` | Zero default egress |
| **Extensibility** | `OpenCode` only | Scripted harnesses | Local weights + BYOK + `ACP` | Model-agnostic |
| **Signal Quality** | Subjective human vote | Objective tests only | Blind vote + `srx-oracle` | Bias-free + verified |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Model Evaluator** | Compare two coding models on real repo tasks without brand bias. | Public benchmarks lag real codebase quirks. | Low; clean blind-diff workflow. | Native `srx duel` + `srx-oracle` hidden tests. |
| **Enterprise Developer** | Keep private eval telemetry strictly off public leaderboards. | External vote uploads breach NDA/privacy rules. | Zero; local SQLite storage only. | `AirgapLocal` local ratings in `srx-kernel.db`. |
| **ADE Maintainer** | Offer A/B model duels under permissive `MIT` licensing. | `AGPL-3.0-or-later` blocks embedding Agent Duel. | High legal risk if copying code. | Clean-room `MIT` Rust `srx duel`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Manipulated votes game public leaderboard rankings. | Hosted leaderboard moderation. | Local-only `srx duel` avoids Sybil leaderboard risk. |
| **Tampering** | Duel model edits shared repo files affecting opponent worktree. | Separate Git worktrees isolate edits. | Add `srx-sandbox` OS confinement per duel worker. |
| **Repudiation** | Disputed model choice lacks reproducible diff and test record. | Worktree history retains winner. | Log both masked receipts in `srx-audit.db`. |
| **Information Disclosure** | Anonymized vote payload leaks repo metadata or prompts externally. | External leaderboard claim. | Default off; never transmit eval data under `AirgapLocal`. |
| **Denial of Service** | Parallel duels double API bills and disk usage. | Manual user launch. | Gate via `srx-llm` cost caps and CoW worktrees (`srx-vcs`). |
| **Elevation of Privilege** | Free-tier remote proxy or bundled runner leaks host secrets. | Desktop runtime scoping. | Enforce host egress proxy with zero env secrets. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` contamination in `MIT` ADE** | Critical | Low | Legal release blocker | Clean-room / `cargo-deny` audit | Copy zero code, prompts, or schemas. |
| **Plausible-looking patch fails hidden tests** | High | High | Broken winner merged to branch | `srx-oracle` badge on blind card | Always run `Lane0` + `srx-oracle` before reveal. |
| **Private eval telemetry sent externally** | High | Medium | NDA/privacy breach | Egress proxy deny | Store all ratings strictly inside `srx-kernel.db`. |
| **Double-run cost spike** | Medium | High | 2× API spend per prompt | `srx-llm` budget breaker | Support local quantized contenders + spend caps. |
| **Disk bloat from unpruned loser worktrees** | Low | High | Wasted SSD space | Worktree GC monitor | Auto-reap losing CoW worktree post-vote. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Model evaluators, prompt engineers, and individual developers who compare coding models side by side without vendor brand bias. |
| **Positioning & Messaging** | Blind A/B Git-worktree coding arena (`v0.4.0-beta.33`) with vote-before-reveal diff UX and instant winning-worktree continuation. |
| **Distribution & Acquisition Channels** | GitHub (`bottomless/agent-duel`, `112` stars, pushed `2026-12-21`) paired with the public `agentduel.com` crowdsourced leaderboard. |
| **Pricing, Packaging & Monetization** | `$0` `AGPL-3.0-or-later` TypeScript desktop binary (`NOASSERTION` SPDX); users supply API keys or use bundled free/hosted inference via `OpenCode`. |
| **Sales Motion & Adoption Loop** | Download beta app, launch two masked `OpenCode` worktrees per prompt, cast a blind preference vote to unlock identities, and upload anonymized votes. |
| **Ecosystem, Partnerships & Moats** | Crowdsourced `agentduel.com` vote flywheel and `OpenCode` runner integration create community signal, yet lack enterprise `MIT` embeddability. |
| **Retention, Expansion & Risks** | Winning-worktree continuation drives repeat duels; `AGPL-3.0-or-later` copyleft, external leaderboard uploads, 2x token cost, and absent objective test checks block enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target privacy-bound teams and ADE maintainers blocked by `AGPL-3.0-or-later` obligations, `agentduel.com` telemetry uploads, or plausible patches that fail unit tests.
* **Migration & proof-of-value motion:** Move blind A/B workflows to `MIT` `srx duel` (`v0.2.0`) on `srx-vcs` CoW worktrees and `srx-ui` diff views (`ADR-0006`). Pair vote-before-reveal cards with `VerifyLane::Lane0`, `srx-oracle`, `srx-llm` budget caps, and local `srx-kernel.db` ratings.
* **Crisp counter-messaging:** Market `srx duel` as clean-room `MIT` blind evaluation—zero `AGPL-3.0` contamination, zero external uploads, and objective test verification before model reveal.

---

## How Sharbh Surpasses or Uses This

### What Makes Agent Duel Effective Today

* Solves reviewer confirmation bias cleanly with vote-before-reveal blind A/B Git worktree duels and direct winning-worktree continuation.

### How Sharbh Outperforms or Uses It

* **Built-in `MIT` `srx duel` (`v0.2.0`):** Delivers blind A/B comparisons directly inside `srx-vcs` CoW worktrees and `srx-ui` diff views with zero `AGPL-3.0` code reuse.
* **Evidence + blind vote:** Pairs masked diff review with deterministic `VerifyLane::Lane0` and `srx-oracle` scores prior to reveal (`ADR-0006`).
* **Local-first privacy & model breadth:** Stores ratings locally in `srx-kernel.db` (zero public leaderboard upload) across local weights, BYOK providers, and optional BYO CLIs inside `srx-sandbox`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0-or-later` copyleft licensing inside a core evaluation workflow.
* Uploading private repository evaluation telemetry to external leaderboards by default.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Agent Duel.

---

## Primary Sources

* [bottomless/agent-duel GitHub repository](https://github.com/bottomless/agent-duel)
* [Agent Duel Website](https://agentduel.com/)
* [Agent Duel Releases (`v0.4.0-beta.33`)](https://github.com/bottomless/agent-duel/releases)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
