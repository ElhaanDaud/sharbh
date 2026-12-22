# Google Big Sleep / XBOW

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Google Project Zero / Big Sleep](https://googleprojectzero.blogspot.com) | [XBOW](https://xbow.com)
* **Access & License:** **Proprietary / Closed** (Google Big Sleep, formerly Project Naptime: closed internal research agent; XBOW: proprietary managed enterprise offensive SaaS)
* **Language / Stack:** Closed cloud offensive vulnerability-discovery swarms (Big Sleep pairs LLM agents with debuggers and code browsers; XBOW orchestrates ephemeral cloud exploit-validation agents)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Big Sleep / XBOW**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `Google Big Sleep (internal Project Zero) + XBOW (managed SaaS)` | license `Proprietary / Closed` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Zero public local CLI or open-source runner ships for either system. |
| **TUI** | None | No terminal interface exists. |
| **Desktop GUI** | None | Not a workstation application. |
| **IDE** | None | Zero editor plugin or `LSP` integration. |
| **Web** | Partial | XBOW provides a proprietary enterprise SaaS portal; Big Sleep has no public product UI. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Big Sleep toolset (formerly Project Naptime):** Public Project Zero writeups document giving the LLM agent an interactive debugger, code-browser navigation, and crash-reproduction harness rather than single-pass static prompting.
* **Real-world zero-day discoveries:** Project Zero publicly reported Big Sleep catching memory-safety bugs (such as a SQLite stack buffer underflow and WebKit defects) before active exploitation.
* **XBOW autonomous validation:** Launches ephemeral cloud swarms to test web/API targets and emit non-destructive verified proof-of-exploit reports rather than speculative scanner warnings.
* **Disqualification rationale:** Neither system publishes reusable open source, local binaries, or permissive specs, so zero runtime integration is possible inside a local-first `MIT` ADE.

---

## Core Concepts & Technical Mechanisms

Google Big Sleep (internal Project Zero research) and XBOW (managed offensive SaaS) represent closed cloud vulnerability-discovery agents built around tool-grounded reproduction rather than static warning lists.

* **Debugger-in-the-loop discovery (`Big Sleep`):** Lets an agent inspect live memory, step through stack frames, test hypotheses against real crashes, and verify root causes semantically beyond heuristic fuzzing.
* **Code-browser grounding (`Project Naptime` lineage):** Replaces raw whole-repo dumps with targeted symbol navigation, call-site lookups, and cross-reference inspection.
* **Crash-reproduction harness:** Forces each candidate hypothesis through a repeatable crash test (`PoV` / stack trace) before escalating a defect.
* **Real-world memory-safety targets:** Public writeups cited catching a `SQLite` stack buffer underflow and `WebKit` defects ahead of active exploitation.
* **Exploit-verified findings (`XBOW`):** Cuts false-positive noise sharply by requiring automated `PoV` verification before reporting alerts to humans.
* **Ephemeral swarm orchestration:** Fans out isolated cloud offensive workers across `web` and `API` attack surfaces concurrently.
* **Machine-speed security economics:** Shifts vulnerability discovery from manual triage toward continuous automated hypothesis testing.
* **Closed distribution boundary:** Neither system publishes open weights, source code, local `CLI` runners, or self-hosted container images.
* **Missing pre-merge IDE loop:** Operates downstream of developer edits rather than inside local `git` worktrees or `CI` pull requests.
* **Clean-room defensive transfer (`srx-verify`):** Public writeups validate equipping local Sharbh agents with `DAP`, `SCIP`, `LSP`, `bolero`, `cargo-fuzz`, and `z3` inside `srx-sandbox` instead of static-only prompting.

```mermaid
flowchart LR
    Target["Target Codebase / Web API"] --> Tools["Code Browser + Debugger + Crash Repro"]
    Tools --> BigSleep["Big Sleep (Internal Google Research)"]
    Target --> Swarm["XBOW Ephemeral Offensive Swarm (SaaS)"]
    BigSleep --> Pov["Verified Zero-Day / Repro"]
    Swarm --> Pov
```

---

## Release Notes and Feature Evolution

* **Project Naptime -> Big Sleep:** Google Project Zero evolved its internal debugger-and-browser research framework into Big Sleep, reporting SQLite stack buffer underflow and WebKit defects ahead of active exploitation.
* **XBOW SaaS evolution:** Operates as a closed managed enterprise platform dispatching ephemeral exploit-validation swarms without public CLI/open-source releases.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from runtime integration; public design patterns inform local `MIT` `srx-verify` + `srx-oracle` lanes.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Capability | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Interactive debugger | Big Sleep | Internal debugger tool loop | Local `DAP` adapter inside `srx-verify` |
| Code browser | Big Sleep | Internal symbol navigation | `SCIP` + `LSP` + `tree-sitter` (`srx-index`) |
| Crash repro harness | Big Sleep | Reproducible crash check | Sandboxed `bolero` / `cargo-fuzz` + `z3` |
| `PoV` validation gate | XBOW | Verified exploit report required | Blind `srx-oracle` holdout test gate |
| Target scope controls | XBOW | Contracted SaaS engagement scope | Fail-closed `srx-sandbox` + `Cedar` policy |
| Local binary / CLI | Both | Unavailable (closed / SaaS) | Pure-Rust `MIT` local binary (`srx`) |

---

## Developer Workflow Analysis

1. **Research / engagement setup:** Internal Google researchers (Big Sleep) or enterprise buyers (XBOW) scope a target binary, repository, or web API.
2. **Hypothesis and probe loop:** Agents navigate code, inspect debugger state or HTTP responses, and test candidate defects inside cloud infrastructure.
3. **Proof validation:** Systems emit verified crash repros or non-destructive `PoV` reports rather than speculative static alerts.
4. **Sharbh approach:** Brings the debugger + symbol-graph + crash-repro loop directly into local CoW worktrees via `srx-verify` and `srx-oracle` before code merges.

---

## Empirical Metrics and Benchmarks

* **Public vulnerability disclosures:** Google Project Zero reported Big Sleep preempting real-world zero-day memory flaws (including SQLite and WebKit); exact total private finding counts remain `Undisclosed`.
* **Local reproducibility:** `0%` reproducible locally via Big Sleep or XBOW binaries because neither ships open-source or self-hosted tooling.
* **XBOW pricing and compute:** Commercial enterprise engagement pricing and swarm sizes remain `Undisclosed` outside vendor contracts.

---

## Security Posture, CVEs, and User Pain Points

* **Zero auditability or local access:** Closed internal research systems (`Big Sleep`) and managed offensive SaaS (`XBOW`) cannot run under `AirgapLocal` egress policies.
* **High offensive blast radius:** Autonomous exploit swarms require strict scope authorization, rate caps, and non-destructive validation gates to prevent service disruption.
* **Cloud data exposure:** Enterprise offensive SaaS engagements expose staging or production targets and findings to third-party platforms.
* **No IDE feedback loop (pain point):** Operates far downstream of developer edits instead of catching bugs inside local worktree commits.
* **CVEs and advisories:** Both systems discover upstream target CVEs rather than shipping public package advisories; internal platform CVE history is `Undisclosed`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Publicly validated debugger-in-the-loop discovery (SQLite, WebKit bugs); `PoV`-gated findings cut false-positive noise drastically; continuous machine-speed probing. |
| **Weaknesses** | Completely closed/proprietary with zero local binaries or open specs; XBOW requires cloud SaaS custody and enterprise contracts; absent from local IDE edit loops. |
| **Opportunities** | Applying the public debugger (`DAP`), symbol-graph (`SCIP`/`LSP`), and repro (`bolero`/`cargo-fuzz`/`z3`) pattern locally in `MIT` Rust inside `srx-verify`. |
| **Threats** | Offensive blast radius if automated probing runs outside strict authorization scopes, plus cloud data exposure on external targets. |

### Strategic Takeaways

* **SO:** Equip local `srx-verify` agents with structured `DAP`, `SCIP`/`LSP`, and sandboxed `bolero`/`cargo-fuzz`/`z3` tools (`FF-VRF-003`).
* **WO:** Gate security-fix merges with reproducible failing-test/repro checks inside blind `srx-oracle` holdouts.
* **ST:** Exclude closed offensive SaaS dependencies from Sharbh and preserve full `AirgapLocal` execution.
* **WT:** Never accept speculative static alerts when a local crash repro can verify defects deterministically.

---

## Competitive Positioning and TCO

| Dimension | `Big Sleep` (Internal) | `XBOW` (Enterprise SaaS) | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Closed / unavailable | Proprietary (`Undisclosed` pricing) | `MIT` core (`$0`) | Allowlisted only |
| **Idle Footprint** | Internal cloud cluster | Managed cloud swarms | Local `<50 MB` `srxd` | Zero SaaS fee |
| **Offline / Air-Gap** | `0%` external access | `0%` cloud SaaS only | Full `AirgapLocal` default | Local-first |
| **Feedback Loop** | Research-cycle offline | Post-deploy target scan | Pre-merge CoW worktree | Inner-loop speed |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Researcher** | Find real memory/logic flaws with repros. | Static scanners emit noisy false positives. | Big Sleep inaccessible; XBOW SaaS-only. | Local `DAP` + `SCIP` + `bolero`/`z3`. |
| **AppSec Lead** | Gate releases on verified security fixes. | Cloud pentests run too late in SDLC. | Contract lock-in on managed SaaS. | Pre-merge `srx-oracle` `PoV` gate. |
| **Air-Gapped Developer** | Audit private code without cloud upload. | Closed SaaS violates data residency. | Zero; Sharbh runs fully offline. | `AirgapLocal` sandboxed fuzz/repro. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized probe hits out-of-scope host. | Engagement contracts (XBOW). | Fail-closed network/target `Cedar` rules. |
| **Tampering** | Agent edits test harness to fake `PoV` pass. | Blind verification concept. | Immutable blind `srx-oracle` holdouts. |
| **Repudiation** | Disputed exploit reproduction or fix claim. | SaaS portal logs. | Signed `VerificationEnvelope` in `srx-audit.db`. |
| **Information Disclosure** | Source or zero-day leaks to third-party cloud. | Closed vendor SLA. | Local-only `AirgapLocal` execution. |
| **Denial of Service** | Aggressive exploit swarm degrades target API. | Non-destructive rate limits. | Local `srx-sandbox` CPU/RAM/network caps. |
| **Elevation of Privilege** | Repro payload escapes harness onto host OS. | Cloud VM isolation. | Tier 1/2 OS sandboxing inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Out-of-scope offensive traffic** | Critical | Medium | Production outage or legal breach | Network policy block | Enforce local sandbox + explicit allowlist. |
| **False-positive scanner alert fatigue** | Medium | High | Ignored real defects | Unreproducible finding | Require local crash/`PoV` repro before alert. |
| **Private zero-day leaked via cloud SaaS** | Critical | Low | Premature disclosure | Egress audit | Run discovery offline under `AirgapLocal`. |
| **Non-deterministic repro test** | High | Medium | Patch appears fixed without proof | Flaky holdout rerun | Pin inputs, seed fuzzers, isolate state. |
| **Vendor pricing or access cut-off** | Medium | Medium | Security pipeline stalls | Contract lapse | Keep core checks in `MIT` pure-Rust tools. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Big Sleep serves internal Google Project Zero security researchers exclusively. `XBOW` targets enterprise CISOs and AppSec teams buying autonomous cloud offensive penetration testing. |
| **Positioning & Messaging** | Tool-grounded vulnerability discovery pairing LLM agents with live debuggers (`Big Sleep`) or ephemeral exploit swarms (`XBOW`) to emit verified `PoV` findings instead of static noise. |
| **Distribution & Acquisition Channels** | Project Zero technical blog disclosures (`SQLite` and `WebKit` zero-days) build authority; `XBOW` sells directly via `xbow.com` enterprise SaaS onboarding with zero public CLI or OSS distribution. |
| **Pricing, Packaging & Monetization** | Big Sleep is non-commercial closed internal research. `XBOW` operates as proprietary managed enterprise SaaS with `Undisclosed` contract pricing and swarm compute rates. |
| **Sales Motion & Adoption Loop** | Enterprise buyers scope contracted web or API targets in `XBOW`'s portal, receive verified non-destructive `PoV` exploit reports, and renew recurring continuous-pentesting engagements. |
| **Ecosystem, Partnerships & Moats** | Google's private vulnerability research infrastructure and `XBOW`'s proprietary ephemeral swarm orchestration plus `PoV` validation loops limit direct self-hosted replication. |
| **Retention, Expansion & Risks** | Zero local `AirgapLocal` support, third-party SaaS custody of sensitive target findings, late post-deploy feedback outside Git worktrees, and complete absence of inspectable source code. |

### Sharbh Counter-GTM Playbook

* Disqualify both closed systems immediately. Remove opaque SaaS custody, contract lock-in, and `AirgapLocal` policy violations from developer security pipelines (`ADR-0001`, `ADR-0006`).
* Replicate the public debugger-and-browser discovery pattern natively in `MIT` pure-Rust `srx-verify` and `srx-oracle`. Combine `DAP`, `SCIP`/`LSP`/`tree-sitter` (`srx-index`), and sandboxed `bolero`/`cargo-fuzz`/`z3` (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-VRF-003`).
* Counter cloud pentest delays with pre-merge CoW worktree `PoV` verification. Record `VerificationEnvelope` receipts in `srx-audit.db` under fail-closed `Cedar` scope rules (`ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Public Big Sleep writeups validate one concrete engineering principle: equipping security agents with interactive debuggers, crash repros, and semantic code navigation beats single-pass static prompting.
* XBOW confirms proof-of-vulnerability verification slashes false-positive noise.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Zero runtime linkage, bundling, or SaaS dependency on closed internal or enterprise offensive systems (`ADR-0001`, `ADR-0006`).
* **Clean-room defensive insight (`srx-verify` + `srx-oracle`):** Applies the public debugger-and-browser lesson natively in `MIT` Rust by giving agents structured debugger (`DAP`), symbol-graph (`SCIP`/`LSP`), and sandboxed crash-repro tools (`bolero`/`cargo-fuzz`/`z3`) locally (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-VRF-003`).
* **PoV-gated merge safety:** Requires reproducible failing-test/repro verification inside `srx-oracle` blind holdouts before accepting security fixes (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on closed cloud offensive SaaS platforms or unavailable internal research agents.
* Never report speculative unverified scanner noise where local repro tests confirm defects deterministically.
* Never run offensive validation tools outside strict sandboxed authorization scopes.

---

## Primary Sources

* [Google Project Zero Blog (`Big Sleep` / `Project Naptime`)](https://googleprojectzero.blogspot.com)
* [XBOW Official Site](https://xbow.com)
* [Team Atlanta Atlantis Dossier](../atlantis/README.md)

---

## Cross-References

* [Team Atlanta Atlantis Dossier](../atlantis/README.md)
* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
