# Shellphish Artiphishell

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [shellphish/artiphishell](https://github.com/shellphish/artiphishell)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python / C / Kubernetes** microservices (~55 components; DARPA AIxCC finalist Cyber Reasoning System)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Shellphish Artiphishell** (`shellphish/artiphishell`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `shellphish/artiphishell` | SPDX `MIT` | release `Semi-Finals` | stars `143` | pushed `2025-08-27` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Kubernetes deployment scripts, target ingestion, and CRS pipeline triggers. |
| **TUI** | None | No interactive terminal UI ships. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | None | No editor extension or inline diff review UI ships. |
| **Web** | None | Competition telemetry and cluster logs only; no developer workspace. |
| **Mobile** | None | No iOS or Android client ships. |
| **Tablet** | None | No tablet interface ships. |
| **TV** | None | No TV interface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cluster deployment:** Driven by Kubernetes manifests, Azure node profiles (`32`-core competition nodes), and task-queue env vars.
* **Competition harness coupling:** Original pipeline assumes DARPA `AIxCC` harness layouts (`cp_root`, `PoV` blob formats, sanitizer flags).
* **Community wrappers (`OSS-CRS`):** Packages Artiphishell build phases behind local Docker Compose workflows for post-competition research.

---

## Core Concepts & Technical Mechanisms

Artiphishell is an `MIT`-licensed Cyber Reasoning System (`CRS`) built by Shellphish (UCSB, ASU, Purdue) for DARPA's AI Cyber Challenge (`AIxCC`). It chains static analysis, coverage-guided fuzzing, crash triage, and multi-agent patching into an automated **PoV -> patch -> regression-verify** pipeline.

* **Four-phase CRS pipeline:** Divides execution into `Static Analysis`, `Dynamic Analysis`, `Triage Engine`, and `Patching` stages connected by task queues.
* **Microservice scale (`~55` components):** Splits discovery, grammar synthesis, triage, patching, and verification across roughly `55` containerized `Kubernetes` services.
* **`GrammarGuy` LLM grammar engine:** Crawls target repositories incrementally to synthesize input grammars that steer `fuzzers` past strict parser checks.
* **LLM-guided fuzzing:** Pairs static-analysis hints with LLM code evaluation to direct coverage-guided `fuzzers` toward risky memory or parsing paths.
* **Multi-language target support:** Covers memory-unsafe `C`/`C++` projects alongside enterprise `Java` repositories under competition harnesses.
* **Automated `PoV` synthesis:** Filters crashes, deduplicates stack traces, and builds executable Proofs of Vulnerability (`PoV`) before patching.
* **Agentic patching subsystem:** Coordinates multi-pass LLM patch generation using localized root-cause context and `diff` synthesis.
* **Isolated verification engines:** Compiles candidate patches, replays the original `PoV` reproducer, and runs regression checks inside separate containers.
* **Horizontal & vertical elasticity:** Scales worker pods across `32`-core cloud nodes (`Azure`) via `Kubernetes` replica sets.
* **Post-AIxCC `OSS-CRS` wrappers:** Community adapters extract `Artiphishell` phases to run locally inside `Docker` environments outside full competition clusters.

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

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`Semi-Finals` snapshot** | Published `~55`-component `MIT` CRS pipeline targeting `C/C++` and `Java`. | Validated PoV-gated vulnerability patching at competition scale. |
| **Last push (`2025-08-27`)** | Holds `143` GitHub stars with milestone-era `AIxCC` code layout. | Reflects research publication rather than continuous IDE maintenance. |
| **`OSS-CRS` community follow-on** | Documented local Docker Compose wrapping ([arXiv:2510.16565](https://arxiv.org/abs/2510.16565)). | Reduced cluster barrier without removing multi-container overhead. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `Kubernetes` manifests | Cluster-wide | Defines replica counts, queues, and `32`-core node profiles for CRS phases. |
| `cp_root` harness layout | Per-target | Declares `AIxCC` challenge repo structure, sanitizers, and `PoV` blob paths. |
| `OSS-CRS` Docker Compose | Local wrapper | Adapts selected `Artiphishell` build phases for single-host runs. |
| **Keybindings / IDE schema** | None | Ships no editor, TUI, or desktop keymaps. |

---

## Developer Workflow Analysis

1. **Ingest challenge repo:** Operator prepares target source matching `cp_root` harness conventions and sanitizer flags.
2. **Deploy `Kubernetes` pipeline:** Cluster launches `~55` microservices covering static analysis, `GrammarGuy`, fuzzing, triage, and patching.
3. **Synthesize and verify `PoV`:** Triage engine deduplicates crashes and builds an executable `PoV` reproducer proving reachability.
4. **Generate candidate patch:** Multi-agent patching subsystem produces a diff from localized root-cause context.
5. **Replay and regress:** Isolated container compiles the patch, replays the `PoV`, and executes regression checks.

---

## Empirical Metrics and Benchmarks

* **Architecture scale:** Roughly `55` specialized microservice components scaled across `32`-core cloud nodes during DARPA `AIxCC` runs.
* **Repository baseline:** `Semi-Finals` tag holds `143` GitHub stars with last push `2025-08-27` (`MIT`).
* **Local laptop baseline:** No solo-laptop idle-RSS or sub-minute edit-loop benchmarks are published (`Unmeasured`).
* **Head-to-head fuzzing throughput:** Comparison against local `cargo-fuzz` / `bolero` in `srx-verify` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Heavy `Kubernetes` cluster tax:** Multi-node orchestration and `~55` containers overwhelm solo laptops targeting `<50 MB` idle `srxd`.
* **Python/C glue complexity:** Coordinating dozens of heterogeneous services slows local debugging and reproducibility.
* **Competition coupling:** Raw repository assumes `AIxCC` challenge layouts rather than standard developer repos.
* **No interactive ADE or worktrees:** Lacks live diff triage, rebase-stable `ChangeId` provenance, and lightweight local verification lanes.
* **Stale post-competition cadence:** Last push `2025-08-27` creates drift against 2026 dependencies and tooling.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Clean `MIT` reference proving PoV-gated patching works; `GrammarGuy` LLM grammar synthesis breaks deep parser checks; strong `AIxCC` engineering heritage. |
| **Weaknesses** | Massive `~55`-microservice `Kubernetes` tax; `AIxCC` harness coupling; Python/C glue complexity; inactive since `2025-08-27`. |
| **Opportunities** | Developers need lightweight local PoV-to-patch loops that run inside single-worktree verify lanes. |
| **Threats** | Local pure-Rust verifiers (`srx-verify` + `srx-oracle`) with optional `kube-rs` burst replace permanent 55-service clusters. |

### Strategic Takeaways

* Preserve PoV-gated patching and grammar-guided fuzzing concepts inside `srx-verify` and `srx-oracle`.
* Keep distributed fuzzing strictly optional via lazy `srx-cluster` burst jobs rather than mandatory desktop clusters.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Artiphishell (`Semi-Finals`)** | `MIT` Python/C/`Kubernetes` (`~55` services) | `32`-core cloud nodes in `AIxCC`; `Unmeasured` laptop RSS; offline cluster possible | High cloud compute & ops TCO; stale since `2025-08-27` |
| **`OSS-CRS` local wrapper** | Research wrapper over Docker Compose | Multi-container local overhead (`Unmeasured` RSS) | Lower ops cost than K8s; still heavy container glue |
| **Sharbh (`srx-verify` + `srx-oracle`)** | Pure-Rust **`MIT`** local verifier | Local CoW worktrees; `<50 MB` idle `srxd`; full `Airgap-Local` support | Zero mandatory cluster cost; optional `srx-cluster` burst |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Security researcher** | Study `AIxCC`-proven PoV-to-patch and `GrammarGuy` pipelines. | Zero switching friction: adopt the architectural pattern cleanly in `srx-verify`. |
| **AppSec engineer** | Reproduce and patch memory or parser bugs inside CI and local worktrees. | High friction operating `~55` K8s services; migrate to `cargo-fuzz` + `bolero` + `srx-oracle`. |
| **Platform ops lead** | Burst heavy fuzz campaigns to cloud nodes only when needed. | Low lock-in: trigger remote `srx-cluster` (`kube-rs`) jobs lazily instead of permanent clusters. |

---

## STRIDE Threat Model

| Threat | Mechanism in Artiphishell | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Multi-service internal queues depend on cluster network auth. | Authenticate local workers via `SO_PEERCRED` Unix sockets in `srxd`. |
| **Tampering** | Untrusted target repos or crash inputs can escape weak fuzz harnesses. | Run target builds and `PoV` replays inside `srx-sandbox` microVM/Landlock. |
| **Repudiation** | Distributed patch jobs lack rebase-stable `ChangeId` attestations. | Record `PoV` hash, patch hash, and verdict inside `srx-oracle.db` and `srx-audit.db`. |
| **Information Disclosure** | Competition telemetry logs can leak proprietary source snippets. | Keep verification local-first in `Airgap-Local` mode with secret scrubbing. |
| **Denial of Service** | Fuzzing campaigns saturate CPU/RAM across unthrottled workers. | Cap local workers via Sharbh Resource Lease Broker and cgroup limits. |
| **Elevation of Privilege** | Compromised fuzz targets running inside loosely isolated containers risk lateral moves. | Enforce default-deny `Cedar` policies and strict OS confinement. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Speculative patch passes tests but fails `PoV`** | High | Medium | `PoV` replay failure | Block patch merge in `srx-oracle` until original `PoV` replay passes. |
| **Cluster ops overhead stalls developer adoption** | High | High | Onboarding drop-off | Run `cargo-fuzz`/`bolero`/`proptest` locally with optional `srx-cluster`. |
| **Stale `AIxCC` deps break target builds** | Medium | High | Build error | Maintain pure-Rust local verify lanes decoupled from `2025-08-27` repos. |
| **Unbounded fuzzing exhausts laptop RAM** | Medium | Medium | Lease timeout | Throttle fuzz workers through the Resource Lease Broker. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security researchers, DARPA AIxCC teams, and AppSec engineers who run autonomous vulnerability discovery on C, C++, and Java repositories. |
| **Positioning & Messaging** | Markets as an open `MIT` Cyber Reasoning System (`CRS`) that proves automated `PoV`-to-patch pipelines work at competition cluster scale. |
| **Distribution & Acquisition Channels** | Distributes via `shellphish/artiphishell` (`143` stars, `Semi-Finals` tag), academic arXiv papers, DARPA AIxCC showcases, and `OSS-CRS` wrappers. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source repository; cloud runtime costs on `32`-core Azure Kubernetes nodes remain `Undisclosed` without commercial SaaS tiers. |
| **Sales Motion & Adoption Loop** | Research-led community adoption: teams study `AIxCC` `cp_root` layouts, pull `OSS-CRS` Docker Compose wrappers, and adapt selected phases. |
| **Ecosystem, Partnerships & Moats** | Academic backing across UCSB, ASU, and Purdue; `GrammarGuy` LLM grammar synthesis and ~`55` modular Kubernetes microservices anchor its research moat. |
| **Retention, Expansion & Risks** | No commits since `2025-08-27` (`Semi-Finals`); heavy Kubernetes tax and `AIxCC` harness coupling stall solo-laptop retention outside research labs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target AppSec teams blocked by `~55` Kubernetes containers, stale `2025-08-27` dependencies, and `AIxCC`-only `cp_root` harnesses on everyday developer laptops.
* **Migration & proof-of-value motion:** Run local `cargo-fuzz`, `bolero`, and `proptest` inside `srx-verify` and `srx-oracle` (`FF-VER-001`, `ADR-0001`, `ADR-0004`) with optional `srx-cluster` burst (`ADR-0006`, `ADR-0008`).
* **Counter-messaging:** Keep `PoV`-gated patching and grammar-guided fuzzing in an `MIT` local ADE under `<50 MB` idle `srxd` with zero mandatory Kubernetes ops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong `MIT`-licensed reference proving that gating LLM vulnerability patches against executable `PoV` reproducers drops speculative non-working fixes.
* `GrammarGuy` shows the value of LLM-synthesized input grammars for breaking through deep parser validation gates during fuzzing.

### How Sharbh Outperforms or Uses It

* **Pure-Rust local PoV-to-patch (`srx-verify` + `srx-oracle`):** Runs `cargo-fuzz`, `bolero`, and `proptest` reproducers directly on local CoW worktrees with zero Kubernetes requirement inside Sharbh's `Apache-2.0` core (`ADR-0001`, `ADR-0004`, `FF-VER-001`).
* **Optional Tier-2 cluster burst:** Teams needing distributed fuzzing offload campaigns lazily through `srx-cluster` (`kube-rs`) instead of embedding `55` microservices in every desktop install (`ADR-0006`, `ADR-0008`).
* **Receipt-backed provenance:** Every `PoV` crash signature, patch hash, and replay verdict records inside `srx-oracle.db` and `srx-audit.db` (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require Kubernetes or `~55` microservice containers for solo local vulnerability verification.
* Never accept LLM-authored security patches without replaying the original `PoV` reproducer and regression suite.
* Never couple ordinary developer repos to competition-only `AIxCC` harness layouts.

---

## Primary Sources

* [shellphish/artiphishell GitHub repository](https://github.com/shellphish/artiphishell)
* [ARTIPHISHELL project overview](https://artiphishell.com)
* [Shellphish AIxCC technical papers (arXiv)](https://arxiv.org/abs/2506.03692)
* [OSS-CRS local runner framework (arXiv)](https://arxiv.org/abs/2510.16565)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
