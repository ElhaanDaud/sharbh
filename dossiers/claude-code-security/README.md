# Claude Code Security (`anthropics/claude-code-security-review`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anthropics/claude-code-security-review](https://github.com/anthropics/claude-code-security-review) | [Claude Code Security Docs](https://docs.anthropic.com/en/docs/claude-code)
* **Access & License:** Public Action/plugin wrapper (`anthropics/claude-code-security-review`) carries **`MIT`** SPDX on GitHub; underlying managed enterprise Claude Code Security cloud scanner and Claude models are **Proprietary** commercial services
* **Language / Stack:** **Python 3.9+** / GitHub Action / Claude Code `/security-review` slash command + proprietary Anthropic cloud model backend
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Security** (`anthropics/claude-code-security-review`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-code-security-review` | SPDX `MIT` | stars `7,410` | pushed `2026-02-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs locally inside Claude Code via `/security-review` on current Git branches/diffs. |
| **TUI** | Indirect | Displays security findings and suggested patches inside Claude Code terminal sessions. |
| **Desktop GUI** | Indirect | Available inside Claude Desktop / web enterprise security views. |
| **IDE** | Indirect | Triggered through Claude Code IDE extensions (VS Code / JetBrains). |
| **Web** | Partial | Enterprise multi-agent deep-scan dashboards live on Anthropic cloud surfaces. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local slash command (`/security-review`):** Scans pending branch diffs semantically before push without standing up a full enterprise SAST server.
* **GitHub Action wrapper (`MIT`):** Runs semantic diff reviews automatically on PR events, filtering out noisy style/low-risk warnings using secondary validation prompts.
* **Stale public Action cadence:** `anthropics/claude-code-security-review` shows `7,410` stars with last GitHub push `2026-02-11`, as enterprise security features moved closer to proprietary Claude Code Web/Enterprise offerings.
* **Mixed license boundary:** Wrapper repo is `MIT`, while underlying inference models and enterprise cloud scanners remain proprietary.

---

## Core Concepts and Technical Mechanisms

* **Semantic data-flow review vs. regex SAST:** Uses LLM reasoning across changed functions and surrounding context to spot auth bypasses, complex injection chains, and logic flaws that rule-based scanners miss.
* **Multi-stage false-positive filtering:** Runs an initial finding sweep followed by a skeptical verifier pass to drop weak or unexploitable alerts.
* **Patch proposal integration:** Emits targeted remediation suggestions directly inside the same coding-agent workflow.

```mermaid
flowchart LR
    Diff["Git Branch Diff / PR"] --> Action["claude-code-security-review (MIT Wrapper)"]
    Action --> Cloud["Anthropic Claude API (Proprietary)"]
    Cloud --> Scan["Semantic Data-Flow Analysis"]
    Scan --> Filter["Skeptical False-Positive Filter"]
    Filter --> Out["PR Comments / /security-review Findings"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and freshness:** `7,410` GitHub stars (`anthropics/claude-code-security-review`, last pushed `2026-02-11`).
* **Precision/recall vs. deterministic SAST:** Semantic LLM checks reduce classic regex false positives while introducing probabilistic false-negative variance (`Unmeasured` head-to-head inside Sharbh CI).
* **Token cost and latency:** Running multi-pass frontier LLM reviews on large PRs consumes far more time and tokens than `<200 ms` `VerifyLane 0` (`ast-grep-core` + `rustsec`).

---

## Security Posture, CVEs, and User Pain Points

* **Public-PR prompt injection risk:** Scanning untrusted external PR diffs with cloud LLMs risks injected comments or code payloads altering review verdicts.
* **Proprietary cloud source egress:** Diffs and repo context transmit to Anthropic APIs unless enterprise contracts restrict retention/training.
* **Stale wrapper repo risk:** Public wrapper last pushed `2026-02-11` requires careful version auditing before CI adoption.
* **No formal proof guarantee:** Probabilistic LLM review cannot replace deterministic `cargo-deny`, `osv-scanner`, `rustsec`, `ast-grep-core`, or `z3`/fuzzing gates.

---

## Architectural Trade-offs and Limitations

* **Single-vendor model lock-in:** Bound directly to Anthropic Claude APIs and billing.
* **Diff-scoped blind spots:** Narrow branch-diff review can miss repository-wide dependency CVEs or architectural invariants.
* **No local airgap mode:** Fails completely inside `Airgap-Local` repositories without Anthropic API access.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Convenient semantic `/security-review` workflow catching logic-level auth and data-flow flaws missed by simple regex linters.
* Secondary skeptical filter cuts low-severity PR alert fatigue.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` only:** Teams with Claude subscriptions may run `/security-review` externally as a supplementary check without linking Anthropic's cloud into Sharbh core (`ADR-0001`, `ADR-0006`, `FF-VRF-003`).
* **Deterministic-first local defense (`srx-verify`):** Runs `VerifyLane 0` (`ast-grep-core`, `rustsec`, `osv-scanner`, secret scan) locally in `<200 ms` at zero token cost before escalating to model-neutral semantic review or `srx-oracle` blind holdouts (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Multi-provider + `UntrustedExternal`:** Supports local weights (`srx-llm`) or any BYOK provider while tagging PR diffs untrusted (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never replace deterministic SAST/SCA/secret gates with probabilistic LLM-only review.
* Never require uploading private diffs to one cloud LLM vendor for security triage.
* Never ignore stale wrapper maintenance dates inside CI automation.

---

## Primary Sources

* [anthropics/claude-code-security-review (`MIT` Wrapper)](https://github.com/anthropics/claude-code-security-review)
* [Claude Code Documentation](https://docs.anthropic.com/en/docs/claude-code)
* [Claude Code Dossier](../claude-code/README.md)

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [CodeRabbit Dossier](../coderabbit/README.md)
* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
