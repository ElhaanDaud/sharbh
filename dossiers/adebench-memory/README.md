# `adebench` — Deterministic Memory Benchmark (`adecubed/adebench`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [adecubed/adebench](https://github.com/adecubed/adebench)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zero-dependency Python `3.11+` CLI benchmark harness using deterministic token matching (no LLM judge)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`adebench-memory`** (`adecubed/adebench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `adecubed/adebench` | SPDX `MIT` | stars `11` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone zero-dependency `Python 3.11+` harness driving ingestion, queries, and deterministic scoring. |
| **TUI** | None | Terminal summary scores and diff outputs; no interactive TUI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Public leaderboard published at `adebench.dev`; harness runs locally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Adapter contract:** Each memory backend supplies a thin write/read adapter into the golden-set harness.
* **Name disambiguation:** Separate project from `dbt Labs`' `ADE-bench`, which tests `SQL`/data engineering rather than agent memory recall.
* **Zero-dependency footprint:** Uses only `Python 3.11+` stdlib—no `LiteLLM`, `OpenAI`, or judge API keys.
* **Regression CI use:** Teams run `adebench` after index, chunking, or decay edits to catch stale-fact leaks deterministically.

---

## Core Concepts and Technical Mechanisms

`adebench` (`adecubed/adebench`, `MIT`, `11` stars) is a zero-dependency deterministic benchmark for AI agent memory stores (`Mem0`, `Cognee`, `Supermemory`, `Hindsight`, `gbrain`, and `ADE Brain`) using exact token matching with zero LLM-judge drift.

* **`Door` retrieval content (`25` points):** Checks that expected facts appear in delivered output while retired values stay absent.
* **`Updates` and evolution (`10` points):** Verifies newer facts overwrite older values automatically while unrelated facts survive.
* **`Time` sensitivity (`10` points):** Tests real event timestamps (not write times alone) and date-filtered queries accurately.
* **`Abstention` (`10` points):** Grades whether the store reports unknown entities instead of hallucinating nearest-neighbor hits.
* **Live-state checks:** Evaluates short-lived mutable state alongside durable historical facts.
* **Native write-path ingestion:** Loads each memory store with identical synthetic history through its real write `API`.
* **Golden-set query playback:** Runs standardized agent-facing queries through each system's normal retrieval path.
* **Zero LLM-judge variance:** Scores exact delivered context text with deterministic token matching at zero `API` cost.
* **Fast local CI runs:** Needs only `Python 3.11+` stdlib, finishing complete memory regressions in minutes offline.
* **Cross-system leaderboard:** Pairs with heavier conversational suites (`LoCoMo`, `LongMemEval`) at `adebench.dev`.

```mermaid
flowchart LR
  Hist["Synthetic History Corpus"] --> Adapter["Memory Adapter (Native Write Path)"]
  Adapter --> Store["Memory Store (Mem0 / Cognee / Sharbh SQLite FTS5)"]
  Queries["Golden-Set Queries"] --> Store
  Store --> Text["Exact Delivered Context Text"]
  Text --> Match["Deterministic Token Matcher (No LLM Judge)"]
  Match --> Score["55-Point Score (Door / Updates / Time / Abstention)"]
```

---

## Release Notes and Feature Evolution

* **`55`-point deterministic rubric:** Defined `Door` (`25`), `Updates` (`10`), `Time` (`10`), and `Abstention` (`10`) plus live-state checks with zero judge `API`.
* **Snapshot (`11` stars, pushed `2026-12-15`):** Active `MIT` repo distinct from `dbt-labs/ade-bench`.
* **Sharbh intake status (verified `2026-12-20`):** Out-of-process CI memory QA **`Interop`** against `srx-index` (`SQLite FTS5` + `sqlite-vec`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Layer | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Memory adapter shim | Harness | Maps native write/read APIs | Targets `srx-index` in CI |
| `Door` / `Updates` / `Time` / `Abstention` | Scoring | `25`/`10`/`10`/`10` deterministic | Regression gate rubric |
| `Python 3.11+` stdlib | Runtime | Zero third-party deps | External CI runner only |
| `adebench.dev` | Web | Public leaderboard reference | Not queried offline |
| `TrustRank` + `ChangeId` | Sharbh | Security + provenance layer | Checked beyond recall |

---

## Developer Workflow Analysis

1. **Keep harness external:** Run `adebench` inside CI against `srx-index` (`SQLite FTS5` + `sqlite-vec`) with zero `Python` in `srxd`.
2. **Ingest synthetic history:** Adapter replays identical events through Sharbh's real write path with event timestamps.
3. **Execute golden queries:** Pull exact serialized context text returned to agents for each prompt.
4. **Score deterministically:** Catch stale-fact leaks, timestamp drift, and missing abstention at zero token cost.
5. **Pair security checks:** Run `TrustRank` non-amplification tests beside recall suites so memories never raise privileges.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `11` GitHub stars, pushed `2026-12-15`, license `MIT`.
* **Score breakdown:** Public README defines `55` core deterministic points (`Door` `25`, `Updates` `10`, `Time` `10`, `Abstention` `10`) plus live-state checks; Sharbh omits third-party leaderboard rankings.
* **Execution cost:** Zero LLM `API` spend and minute-scale local runs via exact token matching (`Unmeasured` exact `srx-index` score yet).

---

## Security Posture, CVEs, and User Pain Points

* **Exact token matching limits:** Eliminates judge noise yet can penalize valid paraphrases unless phrased tightly.
* **No security/injection grading:** Tests recall, updates, time, and abstention only—misses prompt injection, taint laundering, or privilege escalation.
* **Early adoption scale:** `11` stars means smaller community adapter coverage than `LoCoMo` or `LongMemEval`.
* **External `Python` script:** Runs outside `Rust` and `cargo nextest`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified as of `2026-12-20`; missing injection grading is the main eval blind spot.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-dependency `MIT` `Python 3.11+` (`11` stars); zero LLM-judge drift/cost; tests `Door`/`Updates`/`Time`/`Abstention` on real write paths. |
| **Weaknesses** | Strict string matching rejects paraphrases; small `11`-star base; no injection/security grading; external `Python` runtime. |
| **Opportunities** | Run fast deterministic recall regressions on `srx-index` (`SQLite FTS5` + `sqlite-vec`) in CI (`FF-EVL-003`). |
| **Threats** | Treating high recall scores as proof of memory security without `TrustRank` non-amplification tests. |

### Strategic Takeaways

* **SO:** Run `adebench` out-of-process in CI against `srx-index` to catch stale-fact leaks and timestamp bugs (`FF-EVL-003`).
* **WO:** Keep `Python` completely outside Sharbh's `MIT` pure-Rust release binaries (`ADR-0001`, `ADR-0002`).
* **ST:** Layer `TrustRank` non-amplification and `ChangeId` provenance tests beside `adebench` recall checks (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never rely on stochastic LLM judges as the sole gate for deterministic memory correctness (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `adebench` (`MIT` `Interop`) | `LoCoMo` / `LongMemEval` | `Sharbh srx-index` Tests (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`, zero judge API) | OSS + judge token bills | `MIT` core (`$0`) | Zero judge cost |
| **Idle Footprint** | On-demand `Python` stdlib | Heavy eval suites | Native `cargo nextest` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline | Often needs judge API | Full `AirgapLocal` | Local-first |
| **Signal Stability** | Deterministic token match | Stochastic LLM judge | Exact `SQLite` assertions | Reproducible CI |
| **Sharbh Status** | External memory QA `Interop` | Companion suites | Built-in unit/prop tests | Security-paired |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Memory Engineer** | Catch stale facts after chunk edits. | LLM judges flake and cost money. | Zero; thin adapter shim. | Deterministic CI gate. |
| **Security Engineer** | Stop poisoned recall escalations. | Recall evals skip taint checks. | Zero; add `TrustRank` tests. | Non-amplification rules. |
| **Rust Maintainer** | Keep core ADE free of `Python`. | Script lives outside Cargo. | Zero; CI-only execution. | Pure-Rust `srx-index`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo mix-up with `dbt-labs/ade-bench`. | Explicit slug pin. | Pin `adecubed/adebench` SHA in CI. |
| **Tampering** | Paraphrase hacks or tuned prompts. | Golden-set playback. | Freeze corpus hash across runs. |
| **Repudiation** | Disputed memory regression score. | Deterministic output. | Log commit SHA + score in receipt. |
| **Information Disclosure** | Real user data fed into test corpus. | Synthetic history corpus. | Keep production logs out of evals. |
| **Denial of Service** | Huge index slows CI test loop. | Fast stdlib runner. | Enforce CI timeout per adapter. |
| **Elevation of Privilege** | Poisoned memory steers privileged tool. | Out of `adebench` scope. | Enforce `TrustRank` + `Cedar` in `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale fact leaks into prompt** | High | Medium | Wrong agent edits | `Door`/`Updates` drop | Fix `ChangeId`/timestamp decay. |
| **False nearest-neighbor hit** | High | Medium | Hallucinated API recall | `Abstention` drop | Raise similarity floor threshold. |
| **Overfitting to exact strings** | Low | High | Rigid paraphrase fails | Manual diff review | Pair with broader eval suites. |
| **Confused with `dbt-labs/ade-bench`** | Low | High | Broken CI runner | Repo slug check | Pin exact GitHub repo path. |
| **No prompt-injection coverage** | High | Medium | Security blind spot | Separate red-team gate | Run `TrustRank` suite alongside. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent-memory engineers and RAG maintainers who benchmark `Mem0`, `Cognee`, `Supermemory`, `Hindsight`, `gbrain`, and `ADE Brain` against stale-fact regressions. |
| **Positioning & Messaging** | Zero-dependency, deterministic `Python 3.11+` memory benchmark (`55`-point rubric) with exact token matching and zero LLM-judge drift or API spend. |
| **Distribution & Acquisition Channels** | GitHub (`adecubed/adebench`, `11` stars, pushed `2026-12-15`) and the public leaderboard hosted at `adebench.dev`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` stdlib harness (`Unmeasured` `srx-index` score) that avoids judge API bills; `Undisclosed` commercial offerings behind `adebench.dev`. |
| **Sales Motion & Adoption Loop** | Author writes a thin write/read adapter, replays synthetic history through native APIs, and catches `Door`, `Updates`, `Time`, or `Abstention` regressions in minutes. |
| **Ecosystem, Partnerships & Moats** | Complements heavier conversational suites (`LoCoMo`, `LongMemEval`) via minute-scale offline CI speed; minimal moat due to `11`-star early adoption and name collision with `dbt-labs/ade-bench`. |
| **Retention, Expansion & Risks** | Zero-cost deterministic CI feedback keeps maintainers active; rigid string matching that penalizes valid paraphrases, absent prompt-injection grading, and external `Python` runtime cap expansion. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Run `adecubed/adebench` out-of-process in CI via a thin adapter against `srx-index` (`SQLite FTS5` + `sqlite-vec`, `FF-EVL-003`) for stale-fact checks.
* **Zero-lock-in land-and-expand path:** Pair `adebench` recall rubrics with native `TrustRank` non-amplification and `ChangeId` temporal provenance tests inside `srx-kernel.db` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Clear boundary messaging:** Keep the `Python 3.11+` harness strictly in external CI runners—never bundled inside Sharbh's `MIT` pure-Rust `srxd` release binaries (`ADR-0001`, `ADR-0002`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Zero-dependency, fast, deterministic scoring with zero LLM-judge `API` cost or stochastic drift.
* Explicitly catches stale-fact leaks, write-order vs. event-time bugs, and forced nearest-neighbor hallucinations.
* Complements broader conversational memory suites (`LoCoMo`, `LongMemEval`).

### How Sharbh Outperforms or Uses It

* **Out-of-process memory QA (`Interop`):** Runs `adebench` externally in CI against Sharbh's native `SQLite FTS5` + `sqlite-vec` memory store and advisory sidecar—never bundled inside Sharbh binaries (`ADR-0001`, `ADR-0006`, `FF-EVL-003`).
* **Security layered beyond recall:** Pairs `adebench` recall checks with `TrustRank` non-amplification policies so retrieved memories cannot raise tool privileges or inject instructions (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Explicit temporal provenance:** Stores real event timestamps beside `ChangeId` provenance inside `srx-kernel.db` so superseded facts drop cleanly from prompts (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No stochastic LLM-judge scoring used as the sole regression gate for deterministic memory correctness.
* No forced nearest-neighbor vector returns on unknown queries lacking abstention thresholds.
* No `Python` harness bundled inside Sharbh's `MIT` pure-Rust release artifacts.

---

## Primary Sources

* [adecubed/adebench GitHub repository](https://github.com/adecubed/adebench)
* [adebench public leaderboard site](https://adebench.dev/)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
