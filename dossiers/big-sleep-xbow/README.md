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
| **IDE** | None | Zero editor plugin or LSP integration. |
| **Web** | Partial | XBOW provides a proprietary enterprise SaaS portal; Big Sleep has no public product UI. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Big Sleep toolset (formerly Project Naptime):** Public Project Zero writeups document giving the LLM agent an interactive debugger, code-browser navigation, and crash-reproduction harness rather than single-pass static prompting.
* **Real-world zero-day discoveries:** Project Zero publicly reported Big Sleep catching memory-safety bugs (such as a SQLite stack buffer underflow and WebKit defects) before active exploitation.
* **XBOW autonomous validation:** Launches ephemeral cloud swarms to test web/API targets and emit non-destructive verified proof-of-exploit reports rather than speculative scanner warnings.
* **Disqualification rationale:** Neither system publishes reusable open source, local binaries, or permissive specs — zero runtime integration is possible inside a local-first `MIT` ADE.

---

## Core Concepts and Technical Mechanisms

* **Debugger-in-the-loop discovery (`Big Sleep`):** Lets an agent inspect live memory, step through stack frames, test hypotheses against real crashes, and verify root causes semantically beyond heuristic fuzzing.
* **Exploit-verified findings (`XBOW`):** Cuts false positives drastically by requiring automated proof-of-vulnerability verification before reporting an alert to humans.
* **Machine-speed security economics:** Shifts vulnerability discovery from weeks of manual triage toward continuous automated hypothesis testing.

```mermaid
flowchart LR
    Target["Target Codebase / Web API"] --> Tools["Code Browser + Debugger + Crash Repro"]
    Tools --> BigSleep["Big Sleep (Internal Google Research)"]
    Target --> Swarm["XBOW Ephemeral Offensive Swarm (SaaS)"]
    BigSleep --> Pov["Verified Zero-Day / Repro"]
    Swarm --> Pov
```

---

## Empirical Metrics and Benchmarks

* **Public vulnerability disclosures:** Google Project Zero reported Big Sleep preempting real-world zero-day memory flaws (including SQLite); exact total private finding counts remain `Undisclosed`.
* **Local reproducibility:** `0%` reproducible locally via Big Sleep or XBOW binaries because neither ships open-source or self-hosted tooling.
* **XBOW pricing and compute:** Commercial enterprise engagement pricing and swarm sizes remain `Undisclosed` outside vendor contracts.

---

## Security Posture, CVEs, and User Pain Points

* **Zero auditability or local access:** Closed internal research systems (`Big Sleep`) and managed offensive SaaS (`XBOW`) cannot run under `Airgap-Local` egress policies.
* **High offensive blast radius:** Autonomous exploit swarms require strict scope authorization, rate caps, and non-destructive validation gates to avoid service disruption.
* **Cloud data exposure:** Enterprise offensive SaaS engagements require exposing staging or production targets and findings to third-party platforms.
* **No IDE feedback loop:** Operates far downstream of developer edits instead of catching bugs inside local worktree commits.

---

## Architectural Trade-offs and Limitations

* **Inaccessible runtime:** Cannot embed, bundle, or call locally from `srx` / `srxd`.
* **Cloud-only economics (`XBOW`):** Usage-based managed swarms fall outside solo-developer open-source ADE budgets.
* **Missing defensive patch gate:** Requires pairing discovery findings with deterministic regression verification before merge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Public Big Sleep writeups validate one concrete engineering principle: equipping security agents with interactive debuggers, crash repros, and semantic code navigation beats single-pass static prompting.
* XBOW confirms proof-of-vulnerability verification slashes false-positive noise.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Zero runtime linkage, bundling, or SaaS dependency on closed internal/enterprise offensive systems (`ADR-0001`, `ADR-0006`).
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
