# `adebench` — Deterministic Memory Benchmark (`adecubed/adebench`)

* **Category:** Track 8C — Memory, QA/Browser, SRE, and Evaluation Harnesses
* **Source Repository:** `https://github.com/adecubed/adebench` (`adebench.dev`)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Zero-dependency Python `3.11+` test harness (deterministic token matching; no LLM judge).
* **Sharbh Verdict:** **`Interop`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `adecubed/adebench` | SPDX `MIT` | stars `11` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

`adebench` is a deterministic evaluation suite for personal and agent AI memory systems (such as Mem0, Cognee, and Supermemory). It inspects the exact text that a memory system delivers at query time. It avoids noisy LLM-as-judge scoring and completes local runs in minutes.

### Core 55-Point Score Breakdown

* **Door (25 points):** Checks that expected facts appear in retrieved text and retired facts do not leak.
* **Updates (10 points):** Checks that new facts overwrite old facts without explicit ID prompts while unrelated facts stay intact.
* **Time (10 points):** Checks that answers respect event timestamps and date filters rather than write order alone.
* **Abstention (10 points):** Checks that the system abstains on unknown entities instead of fabricating nearest-neighbor facts.

---

## Architectural Trade-offs and Limitations

* **Exact token matching:** Deterministic string checks avoid judge variance, but they can penalize valid paraphrases.
* **Memory-slice scope:** `adebench` grades fact recall, updates, time handling, and abstention. It does not measure privilege escalation or prompt-injection resistance.
* **External Python harness:** Runs outside Rust as a standalone Python `3.11+` CLI.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Zero third-party dependencies and fast deterministic execution without API judge costs.
* Explicit grading for stale-fact leaks, temporal accuracy, and abstention on unknown entities.
* Complements heavier LLM-judged suites (`LoCoMo`, `LongMemEval`).

### How Sharbh Outperforms or Uses It

* **Out-of-process memory QA (`Interop`):** Sharbh runs `adebench` against its native SQLite FTS5 / `sqlite-vec` memory store and `Kibitzer`-style advisory sidecar inside CI.
* **Security layer beyond recall:** Sharbh adds `TrustRank × ActionRisk` non-amplification on top of `adebench`'s recall accuracy so retrieved facts cannot escalate privileges.
* **Temporal hygiene:** Sharbh stores explicit event timestamps alongside `ChangeId` provenance inside `srx-kernel.db` so superseded facts drop cleanly from prompts.

### Structural Weaknesses Sharbh Refuses to Inherit

* **Unverified LLM-judge scoring:** Sharbh follows `adebench`'s deterministic `Bucket D` rule for memory regressions.
* **Nearest-neighbor hallucination:** Sharbh enforces abstention thresholds rather than forcing vector matches on unknown queries.
* **Python runtime coupling:** `adebench` runs strictly as an external eval CLI, never inside Sharbh binaries.

---

## References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
