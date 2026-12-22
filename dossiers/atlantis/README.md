# Team Atlanta Atlantis (DARPA AIxCC)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [DARPA AI Cyber Challenge (AIxCC)](https://aicyberchallenge.com) | [Team Atlanta](https://team-atlanta.github.io)
* **Access & License:** **Unspecified / mixed custom research licenses** across competition sub-repositories (`Team-Atlanta/aixcc-*-atlantis`; fails Sharbh strict `Cargo.toml` OSI allowlist)
* **Language / Stack:** **C / C++ / Python** distributed multi-language Cyber Reasoning System (`CRS`) combining fuzzing, symbolic/static analysis, and LLM patch synthesis on cluster infrastructure
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Atlantis** (`Team-Atlanta/aixcc-*-atlantis`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `Team-Atlanta/aixcc-*-atlantis` (DARPA AIxCC winner) | license `Mixed/Unspecified` (Disqualified) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Headless competition scripts drive fuzzing campaigns, crash triage, and patch submission. |
| **TUI** | None | Batch cluster orchestrator with zero interactive terminal UI. |
| **Desktop GUI** | None | No workstation GUI ships. |
| **IDE** | None | Operates outside developer editor workflows. |
| **Web** | None | Competition scoring dashboards belong to AIxCC organizers, not Atlantis itself. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Competition CRS pipeline:** Chains coverage-guided fuzzers, directed symbolic/static analysis, crash deduplication, and multi-model LLM patch synthesis against real-world C/C++/Java open-source benchmarks.
* **Sub-repository sprawl (`aixcc-*-atlantis`):** Distributes separate research components with inconsistent or unspecified custom licenses rather than one cohesive permissive SPDX tree.
* **Disqualification rationale:** Fails Sharbh's clean-room license boundary (ambiguous/mixed non-OSI licensing) and assumes cloud-cluster compute incompatible with solo macOS/Linux laptops.
* **Name disambiguation:** Unrelated to HashiCorp Terraform PR automation (`runatlantis/atlantis`).

---

## Core Concepts & Technical Mechanisms

Team Atlanta Atlantis (`Team-Atlanta/aixcc-*-atlantis`) won the DARPA AI Cyber Challenge (`AIxCC`) using a distributed C/C++/Python Cyber Reasoning System (`CRS`). It is `Disqualified` from Sharbh due to mixed/unspecified non-OSI research licensing and cluster-only compute assumptions.

* **Hybrid fuzz + static + LLM CRS:** Pairs deterministic bug-finding engines (fuzzers and static analyzers) with LLM patch synthesis.
* **Crash-to-patch closed loop:** Validates synthesized patches by re-running the triggering Proof of Vulnerability (`PoV`) exploit plus regression tests.
* **Coverage-guided fuzzing:** Discovers memory-safety and logic crashes automatically across large C/C++/Java open-source targets.
* **Directed symbolic/static analysis:** Narrows deep reachability paths where random fuzzing alone stalls.
* **Crash deduplication:** Groups noisy duplicate stack traces into actionable root-cause buckets ahead of LLM prompting.
* **Multi-model patch synthesis:** Routes triaged vulnerabilities across diverse models to improve valid patch yield.
* **Cluster worker orchestration:** Assumes large Linux container clusters far exceeding solo laptop RAM and CPU budgets.
* **Mixed/unspecified research licensing:** `aixcc-*-atlantis` sub-repos omit a uniform permissive OSI SPDX tree, failing Sharbh compliance.
* **Competition API bias:** Targets ephemeral `AIxCC` scoring APIs rather than continuous interactive ADE workflows.
* **Clean-room pure-Rust replacement:** `srx-verify` + `srx-oracle` rebuild the fuzz+static+patch loop cleanly using `z3`, `bolero`, `cargo-fuzz`, and `ast-grep-core` (`FF-VRF-003`).

```mermaid
flowchart LR
    Target["Multi-Language Source Repo (C / C++ / Java)"] --> Fuzz["Cluster Fuzzers + Static Analysis"]
    Fuzz --> Pov["Triggering Crash / PoV"]
    Pov --> Synth["LLM Patch Synthesis"]
    Synth --> Verify["Re-Run PoV + Regression Suite"]
    Verify --> Out["Verified Patch Submission"]
```

---

## Release Notes and Feature Evolution

* **DARPA `AIxCC` milestone:** Won the competition showing automated vulnerability discovery, `PoV` generation, and verified patching.
* **Public archival layout:** Distributed across separate `Team-Atlanta/aixcc-*-atlantis` research repositories with mixed/unspecified licenses.
* **Sharbh intake status:** `0%` eligible for direct crate or source reuse under Sharbh's strict permissive allowlist.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Stage | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Fuzzing campaign | Discovery | Cluster coverage-guided fuzzers | Local `bolero` / `cargo-fuzz` (+ `srx-cluster`) |
| Static/symbolic pass | Discovery | Directed reachability analysis | `ast-grep-core` + `z3` / `cvc5` |
| `PoV` verification | Gate | Re-runs crash exploit pre-submit | Blind `srx-oracle` Red-to-Green gate |
| LLM patch synthesis | Fix | Multi-model candidate patches | `srx-agent` + `srx-llm` router |
| `aixcc-*-atlantis` repos | License | Mixed / unspecified non-OSI | Excluded (`Disqualified`) |

---

## Developer Workflow Analysis

1. **Challenge ingestion:** Cluster scripts pull target C/C++/Java repositories and compile fuzzing harnesses.
2. **Automated triage:** Distributed fuzzers and static analyzers locate crashes, deduplicate traces, and produce `PoV` repros.
3. **Synthesize & verify:** LLM workers propose patches verified against both the triggering `PoV` and regression suites.
4. **Sharbh approach:** Delivers `<200 ms` local `VerifyLane 0` feedback first, escalates selectively to permissive `bolero`/`cargo-fuzz`/`z3`, and bursts heavy fuzzing only through optional `srx-cluster` (`FF-VRF-003`).

---

## Empirical Metrics and Benchmarks

* **DARPA AIxCC result:** Won the DARPA AI Cyber Challenge competition on automated vulnerability discovery and patching (`aicyberchallenge.com`).
* **Local workstation feasibility:** Cluster-scale fuzzing and symbolic execution exceed solo laptop RAM/CPU budgets (`Unmeasured` minimal-node footprint).
* **License audit coverage:** `0%` eligible for direct crate or source reuse due to mixed/unspecified SPDX headers.

---

## Security Posture, CVEs, and User Pain Points

* **Ambiguous / mixed license risk (pain point):** Copying code from sub-repositories lacking uniform permissive OSI licenses exposes `MIT` projects to copyright ambiguity.
* **CVEs and advisories:** Research competition artifacts carry no standard product NVD CVE stream as of `2026-12-20`.
* **Heavy C/C++/Python attack surface (pain point):** Executes untrusted `PoV` inputs and build scripts requiring strictly isolated Linux clusters.
* **Zero laptop/Windows/macOS parity (pain point):** Assumes Linux cluster nodes rather than everyday developer workstations.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proven DARPA `AIxCC` winner; validated fuzz + static/symbolic + LLM patch synthesis with `PoV`-verified regression loops. |
| **Weaknesses** | Mixed/unspecified non-OSI research licenses (`0%` reusable); heavy C/C++/Python cluster compute; competition API bias; no IDE/VCS/desktop UX. |
| **Opportunities** | Implementing the deterministic fuzz + static + `PoV`-gated patch pattern cleanly in `MIT` Rust (`srx-verify`, `srx-oracle`, `FF-VRF-003`). |
| **Threats** | License contamination from mixed research sub-repos; cluster-scale fuzz bills if run unbudgeted. |

### Strategic Takeaways

* **SO:** Require reproducible failing-test/`PoV` verification inside blind `srx-oracle` before accepting security patches (`FF-VRF-003`).
* **WO:** Keep everyday checks under `<200 ms` `VerifyLane 0` and burst heavy `bolero`/`cargo-fuzz` campaigns optionally onto `srx-cluster`.
* **ST:** Exclude every repository with mixed or unspecified SPDX licensing strictly from Cargo and release bundles.
* **WT:** Never confuse competition batch CRS tooling with interactive developer ADE workflows.

---

## Competitive Positioning and TCO

| Dimension | `Atlantis` (`AIxCC` CRS) | `Big Sleep / XBOW` | `Sharbh` (`srx-verify` + `srx-oracle`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Mixed/Unspecified (excluded) | Proprietary / Closed | `MIT` core (`$0`) | Allowlisted only |
| **Idle Footprint** | Multi-node Linux cluster | Cloud research / SaaS | `<200 ms` local Lane 0 | Laptop-first |
| **Offline / Air-Gap** | Needs cluster infra | `0%` local | Full `AirgapLocal` default | Zero cloud needed |
| **Target UX** | Batch competition CRS | Internal / offensive SaaS | Integrated IDE + `ChangeId` | Developer inner loop |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Researcher** | Confirm bugs with real `PoV` repros before patching. | Competition harness needs huge clusters. | Zero; clean-room pattern reuse. | Local `bolero`/`cargo-fuzz` + `srx-oracle`. |
| **Compliance Lead** | Prevent mixed-license research code entry. | Unclear SPDX across sub-repos. | Zero; zero code reused. | Strict `cargo-deny` allowlist. |
| **App Developer** | Catch security defects inside PR workflow. | Batch CRS sits far outside IDE/VCS. | Low; `SARIF` + `ChangeId`. | Inline `<200 ms` `VerifyLane 0`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | False `PoV` claims bug fixed prematurely. | Automated re-run harness. | Blind `srx-oracle` holds test separate from agent. |
| **Tampering** | Untrusted `PoV` escapes research build container. | Cluster container isolation. | Disposable `srx-sandbox` / microVM tiers. |
| **Repudiation** | Disputed patch provenance or license origin. | Competition logs only. | Signed `DSSE` receipts + SPDX audit gate. |
| **Information Disclosure** | Multi-model LLM API receives sensitive source. | Operator-configured API keys. | `AirgapLocal` + `srx-redact` default. |
| **Denial of Service** | Fuzzing campaign burns cluster budget/CPU. | Competition quotas. | `srxd` Broker CPU/RAM/budget breakers. |
| **Elevation of Privilege** | Malicious target build script runs in CRS worker. | Isolated cluster runners. | Default-deny `Cedar` + `srx-sandbox` rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Mixed-license snippet copied into `MIT`** | Critical | Low | Legal violation | SPDX / license audit | Zero code reuse; clean-room only. |
| **Untrusted `PoV` compromises fuzz host** | Critical | Low | Worker takeover | Sandbox alert | Run fuzzers strictly in disposable sandboxes. |
| **Fuzzing stalls on laptop RAM/CPU** | Medium | High | Unresponsive machine | Resource monitor | Burst heavy campaigns to `srx-cluster`. |
| **Synthesized patch suppresses crash only** | High | Medium | Latent bug remains | Regression test | Blind `srx-oracle` + property tests (`bolero`). |
| **Name confusion with Terraform Atlantis** | Low | Medium | Wrong tool referenced | Doc audit | Maintain explicit disambiguation note. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Academic CRS researchers, DARPA `AIxCC` evaluators, and specialized vulnerability-research teams analyzing C, C++, and Java cluster fuzzing pipelines. |
| **Positioning & Messaging** | Holds prestige as the DARPA AI Cyber Challenge (`AIxCC`) winning Cyber Reasoning System uniting fuzzing, static/symbolic analysis, and LLM patch synthesis. |
| **Distribution & Acquisition Channels** | Released across `Team-Atlanta/aixcc-*-atlantis` research repositories, `team-atlanta.github.io`, and `AIxCC` competition showcases (`manual` verified `2026-12-20`). |
| **Pricing, Packaging & Monetization** | `$0` public research artifacts under mixed/unspecified non-OSI licenses; no commercial SaaS pricing (`Undisclosed` cluster run costs; `Unmeasured` minimal-node footprint). |
| **Sales Motion & Adoption Loop** | Academic citation and architecture study rather than developer self-serve: researchers inspect competition fuzzers, crash deduplication, and `PoV` patch loops. |
| **Ecosystem, Partnerships & Moats** | Competition validation from winning `AIxCC` and deep multi-language C/C++/Java harness experience across distributed Linux container clusters. |
| **Retention, Expansion & Risks** | Mixed/unspecified research licenses yield `0%` reusable crates; heavy C/C++/Python clusters exclude developer laptops and lack interactive ADE workflows. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `Team-Atlanta/aixcc-*-atlantis` `Disqualified` (`0%` code or crate reuse) to eliminate ambiguous non-OSI copyright exposure and competition-cluster bloat.
* **Migration to `MIT` pure-Rust Sharbh crates:** Rebuild the fuzz, static/symbolic, and `PoV`-verified patch loop cleanly in `MIT` `srx-verify` (`<200 ms` Lane 0) and `srx-oracle` via `bolero`, `cargo-fuzz`, `ast-grep-core`, and `z3`/`cvc5` (`FF-VRF-003`, `ADR-0001`–`ADR-0008`).
* **Auditability & governance counter-messaging:** Enforce strict OSI SPDX gates (`cargo-deny`), signed `DSSE` receipts in `srx-audit.db`, and optional `srx-cluster` burst jobs without competition-only `AIxCC` lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated combining fuzzing, static/symbolic analysis, and LLM patch synthesis with `PoV`-based regression checks on large multi-language codebases.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Zero code reuse, vendoring, or bundling from `Team-Atlanta/aixcc-*-atlantis` due to ambiguous/mixed research licensing (`ADR-0001`, `ADR-0006`).
* **Clean-room pure-Rust verification (`srx-verify` + `srx-oracle`):** Rebuilds the deterministic fuzz-plus-static-plus-patch loop cleanly using allowlisted permissive crates and tools (`z3`, `bolero`, `cargo-fuzz`, `ast-grep-core`), bursting heavy campaigns optionally through `srx-cluster` (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-VRF-003`).
* **Workstation-first feedback:** Delivers fast `VerifyLane 0` checks locally in `<200 ms` before escalating to background fuzzing or blind-holdout oracles (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never ingest, vendor, or copy code from repositories with ambiguous or mixed non-OSI licensing.
* Never require distributed `AIxCC` cluster harnesses for routine local security checks.
* Never confuse DARPA competition CRS tooling with local developer ADE ergonomics.

---

## Primary Sources

* [DARPA AI Cyber Challenge (AIxCC)](https://aicyberchallenge.com)
* [Team Atlanta Official Site](https://team-atlanta.github.io)
* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)

---

## Cross-References

* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)
* [Google Big Sleep / XBOW Dossier](../big-sleep-xbow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
