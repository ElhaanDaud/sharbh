# Shellphish Artiphishell

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [shellphish/artiphishell](https://github.com/shellphish/artiphishell)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python / C / Kubernetes** microservices (~55 components; DARPA AIxCC finalist Cyber Reasoning System)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Shellphish Artiphishell** (`shellphish/artiphishell`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `shellphish/artiphishell` | SPDX `MIT` | release `Semi-Finals` | stars `143` | pushed `2025-08-27` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Artiphishell is an `MIT`-licensed Cyber Reasoning System (CRS) built by Shellphish (UCSB, ASU, Purdue) for DARPA's AI Cyber Challenge (`AIxCC`). It chains static analysis, coverage-guided fuzzing, crash triage, and multi-agent patching into an automated **PoV -> patch -> regression-verify** pipeline.

* **Four-phase CRS pipeline:** Divides execution into `Static Analysis`, `Dynamic Analysis`, `Triage Engine`, and `Patching` stages connected by task queues.
* **Microservice scale (~55 components):** Splits discovery, grammar generation, triage, patching, and verification into roughly `55` containerized Kubernetes services.
* **`GrammarGuy` LLM grammar engine:** Crawls target repositories incrementally to synthesize protocol and input grammars that steer fuzzers past strict parser checks.
* **LLM-guided fuzzing:** Pairs static-analysis hints with LLM code evaluation to direct coverage-guided fuzzers toward risky memory or parsing paths.
* **Multi-language target support:** Targets memory-unsafe `C/C++` projects alongside enterprise `Java` repositories under competition harnesses.
* **Automated PoV synthesis:** Filters crashes, deduplicates stack traces, and builds executable **Proofs of Vulnerability (`PoV`)** proving reachability before patching.
* **Agentic patching subsystem:** Coordinates multi-pass LLM patch generation using localized root-cause context and diff synthesis.
* **Isolated verification engines:** Compiles candidate patches, replays the original `PoV` reproducer, and executes regression sanity checks inside separate containers.
* **Horizontal & vertical elasticity:** Scales worker pods across high-core cloud nodes (e.g., `32`-core Azure nodes during AIxCC) via Kubernetes replica sets.
* **Post-AIxCC `OSS-CRS` wrappers:** Community adapters extract Artiphishell build phases to run locally inside modular Docker environments instead of full competition clusters.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (ops) | Kubernetes deployment scripts, target ingestion, and CRS pipeline triggers. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Not shipped | No editor extension or inline diff review UI. |
| Web | Not shipped | Competition telemetry and cluster logs only; no developer workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Cluster deployment:** Driven by Kubernetes manifests, Azure node configs (`32`-core competition profiles), and internal message/task queue env vars.
* **Competition harness coupling:** Original pipeline assumes DARPA AIxCC harness layouts (`cp_root`, `PoV` blob formats, sanitizer flags).
* **Community wrappers:** `OSS-CRS` packages Artiphishell phases behind local Docker Compose workflows for post-competition research.

---

## Architecture

```mermaid
flowchart LR
    Repo["C/C++ or Java Target"] --> Static["Phase 1: Static Analysis"]
    Static --> Grammar["GrammarGuy (LLM Grammar Synthesis)"]
    Grammar --> Fuzz["Phase 2: Guided Fuzzing (K8s Replicas)"]
    Fuzz --> Triage["Phase 3: Triage & PoV Synthesis"]
    Triage --> Patch["Phase 4: Multi-Agent Patching"]
    Patch --> Verify["Isolated PoV Replay & Regression Check"]
```

---

## Empirical Metrics & Benchmarks

* **Architecture scale:** Comprises roughly `55` specialized microservice components scaled across `32`-core cloud nodes during DARPA AIxCC runs.
* **Repository baseline:** `Semi-Finals` release tag holds `143` GitHub stars with last push `2025-08-27`.
* **Local laptop baseline:** No solo-laptop idle-RSS or sub-minute edit-loop benchmarks published (`unmeasured` local non-cluster footprint).

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Kubernetes cluster tax:** Requires multi-node orchestration and ~`55` container definitions, unsuitable for solo developer laptops targeting `<50 MB` idle `srxd`.
* **Python/C glue complexity:** Coordinating dozens of heterogeneous services slows local debugging, reproducibility, and edit-verify loops.
* **Competition-specific coupling:** Raw repository assumes AIxCC challenge layouts, requiring wrappers such as `OSS-CRS` for ordinary repos.
* **No interactive ADE or worktree UX:** Lacks live diff triage, rebase-stable `ChangeId` provenance, or lightweight Tier 0/1 local verification lanes.
* **Stale post-competition cadence:** Last push on `2025-08-27` reflects milestone publication rather than continuous IDE product maintenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong `MIT`-licensed reference proving that gating LLM vulnerability patches against executable `PoV` reproducers eliminates speculative non-working fixes.
* `GrammarGuy` shows the value of LLM-synthesized input grammars for breaking through deep parser validation gates during fuzzing.

### How Sharbh Outperforms or Uses It

* **Pure-Rust local PoV-to-patch in `srx-verify` + `srx-oracle`:** Runs `cargo-fuzz`, `bolero`, and `proptest` reproducers directly on local CoW worktrees with zero Kubernetes requirement inside Sharbh's `MIT` core.
* **Optional Tier-2 cluster burst:** Teams needing distributed fuzzing offload campaigns lazily through `srx-cluster` (`kube-rs`) instead of embedding `55` microservices in every desktop install.
* **Receipt-backed provenance:** Every `PoV` crash signature, patch hash, and replay verdict records inside `srx-oracle.db` and `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Kubernetes or ~`55` microservice containers for solo local vulnerability verification.
* Accepting LLM-authored security patches without replaying the original `PoV` reproducer and regression suite.

---

## Primary Sources

* [shellphish/artiphishell GitHub repository](https://github.com/shellphish/artiphishell)
* [ARTIPHISHELL project overview](https://artiphishell.com)
* [Shellphish AIxCC technical papers (arXiv)](https://arxiv.org/abs/2506.03692)
* [OSS-CRS local runner framework (arXiv)](https://arxiv.org/abs/2510.16565)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
