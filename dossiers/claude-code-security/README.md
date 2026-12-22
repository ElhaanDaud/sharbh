# Claude Code Security (`anthropics/claude-code-security-review`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anthropics/claude-code-security-review](https://github.com/anthropics/claude-code-security-review) | [Claude Code Security Docs](https://docs.anthropic.com/en/docs/claude-code)
* **Access & License:** Public Action/plugin wrapper (`anthropics/claude-code-security-review`) carries **`MIT`** SPDX on GitHub; underlying managed enterprise Claude Code Security cloud scanner and Claude models are **Proprietary** commercial services
* **Language / Stack:** **Python 3.9+** / GitHub Action / Claude Code `/security-review` slash command + proprietary Anthropic cloud model backend
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Security** (`anthropics/claude-code-security-review`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-code-security-review` | SPDX `MIT` | stars `7,420` | pushed `2026-02-11` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs locally inside Claude Code through `/security-review` on current Git branches and diffs. |
| **TUI** | Indirect | Shows security findings and suggested patches inside Claude Code terminal sessions. |
| **Desktop GUI** | Indirect | Reached through Claude Desktop and web enterprise security views. |
| **IDE** | Indirect | Triggered through Claude Code IDE extensions (VS Code / JetBrains). |
| **Web** | Partial | Enterprise multi-agent deep-scan dashboards live on Anthropic cloud surfaces. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local slash command (`/security-review`):** Scans pending branch diffs semantically before push without an enterprise SAST server.
* **GitHub Action wrapper (`MIT`):** Runs semantic diff reviews on PR events and filters weak warnings through secondary validation prompts.
* **Stale public Action cadence:** `anthropics/claude-code-security-review` shows `7,410` stars and last push `2026-02-11`, as enterprise features moved toward proprietary cloud offerings.
* **Mixed license boundary:** Wrapper repo carries `MIT`, while inference models and enterprise cloud scanners remain proprietary.

---

## Core Concepts and Technical Mechanisms

`anthropics/claude-code-security-review` combines an `MIT` Python/GitHub Action wrapper and `/security-review` slash command with proprietary Anthropic cloud models for semantic diff security review.

* **Semantic data-flow review:** Applies `LLM` reasoning over changed functions and surrounding code to catch auth bypasses and multi-step injection chains.
* **Skeptical false-positive filter:** Runs a second verifier pass after the initial sweep to drop weak or unexploitable alerts.
* **Local `/security-review` command:** Lets developers scan pending branch diffs inside `Claude Code` before remote push.
* **GitHub Action PR integration:** Executes automated semantic diff reviews on `PR` events with inline feedback via `GitHub Action`.
* **Patch proposal workflow:** Emits targeted remediation snippets inside the active coding-agent session.
* **Python `3.9+` wrapper stack:** Packages prompt orchestration and diff extraction as a thin `MIT` client over cloud `API`s.
* **Mixed license posture:** Keeps wrapper scripts `MIT` while core inference models and enterprise deep-scan services stay `Proprietary`.
* **Diff-scoped review window:** Focuses tightly on changed hunks, which can miss repository-wide dependency `CVE`s or design invariants.
* **Cloud source egress:** Transmits code diffs and context to `Anthropic` `API` endpoints unless enterprise retention terms apply.
* **Stale open-source cadence:** Shows last `GitHub` push `2026-02-11` despite `7,410` stars, signaling slower public `Action` updates.

```mermaid
flowchart LR
    Diff["Git Branch Diff / PR"] --> Action["claude-code-security-review (MIT Wrapper)"]
    Action --> Cloud["Anthropic Claude API (Proprietary)"]
    Cloud --> Scan["Semantic Data-Flow Analysis"]
    Scan --> Filter["Skeptical False-Positive Filter"]
    Filter --> Out["PR Comments / /security-review Findings"]
```

---

## Release Notes and Feature Evolution

* **Public `MIT` wrapper launch:** Released Python `3.9+` GitHub Action and `/security-review` slash command with skeptical second-pass filtering.
* **Enterprise cloud shift:** Deeper multi-agent security scans moved toward proprietary Claude Code Web and Enterprise surfaces.
* **Snapshot `2026-12-20`:** `7,410` stars, last GitHub push `2026-02-11`; Sharbh keeps it strictly as optional BYO **`Interop`**.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `/security-review` | Slash cmd | Scans local branch diff semantically | Optional BYO `Interop` only |
| GitHub Action YAML | CI | Runs semantic review on PR events | External CI check |
| Anthropic `API` key | Secret | Required for proprietary inference | Never linked into `srx` core |
| Skeptical filter pass | Prompt flow | Drops low-confidence findings | Pattern mirrored in `srx-verify` |
| `UntrustedExternal` tag | Sharbh | Marks external PR diffs tainted | Enforced in `srx-verify` |

---

## Developer Workflow Analysis

1. **Run deterministic gates first:** Sharbh runs `VerifyLane 0` (`ast-grep-core`, `rustsec`, `osv-scanner`, secret scan) locally in `<200 ms` at zero token cost.
2. **Optional BYO cloud pass:** Teams with Claude plans run `/security-review` externally on non-airgapped branches.
3. **Skeptical triage:** Secondary pass filters noisy alerts before developer review.
4. **Verify findings independently:** Developers confirm claimed flaws against tests or `srx-oracle` blind holdouts.
5. **Keep private repos local:** `AirgapLocal` repos route semantic review to local weights inside `srx-llm`.

---

## Empirical Metrics and Benchmarks

* **Adoption and freshness:** `7,410` GitHub stars (`anthropics/claude-code-security-review`, last pushed `2026-02-11`).
* **Precision/recall vs. deterministic SAST:** Semantic LLM checks reduce classic regex false positives while adding probabilistic false-negative variance (`Unmeasured` head-to-head inside Sharbh CI).
* **Token cost and latency:** Multi-pass frontier LLM reviews spend far more time and tokens than `<200 ms` `VerifyLane 0` (`ast-grep-core` + `rustsec`).

---

## Security Posture, CVEs, and User Pain Points

* **Public-PR prompt injection risk:** Scanning untrusted external PR diffs with cloud LLMs lets hostile comments or code steer review verdicts.
* **Proprietary cloud source egress:** Diffs and repo context leave the host for Anthropic `API`s unless enterprise contracts restrict retention.
* **Stale wrapper repo risk:** Last push `2026-02-11` requires careful version audit before CI use.
* **No formal proof guarantee:** Probabilistic LLM checks cannot replace `cargo-deny`, `osv-scanner`, `rustsec`, `ast-grep-core`, or `z3`/fuzzing gates.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `anthropics/claude-code-security-review` as of `2026-12-20`; prompt injection and stale Action maintenance dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong semantic logic-flaw review; skeptical second-pass filter; easy `/security-review` UX; `MIT` wrapper (`7,410` stars). |
| **Weaknesses** | Proprietary Anthropic model lock-in; stale public push (`2026-02-11`); cloud source egress; zero air-gap support; diff-only blind spots. |
| **Opportunities** | Optional BYO check beside deterministic `VerifyLane 0` (`FF-VRF-003`) while Sharbh adopts skeptical multi-pass triage locally. |
| **Threats** | Prompt-injected external PR diffs suppressing real findings and silent drift in the stale wrapper repository. |

### Strategic Takeaways

* **SO:** Allow Claude-subscribed teams to invoke `/security-review` externally as a supplementary `Interop` layer (`FF-VRF-003`).
* **WO:** Run `<200 ms` zero-token `VerifyLane 0` (`ast-grep-core`, `rustsec`, `osv-scanner`, secret scan) first on every change (`ADR-0002`, `ADR-0004`).
* **ST:** Tag external PR diffs `UntrustedExternal` and verify fixes against `srx-oracle` blind holdouts (`ADR-0005`, `ADR-0007`).
* **WT:** Never tie Sharbh security triage to one cloud vendor or replace deterministic SAST/SCA with probabilistic LLMs.

---

## Competitive Positioning and TCO

| Dimension | `Claude Code Security` (`MIT` + `Proprietary`) | `VerifyLane 0` (`srx-verify` `MIT`) | `osv-scanner` / `ast-grep` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Wrapper `MIT`; cloud `API` billed | `MIT` core (`$0`, zero tokens) | Permissive OSS (`$0`) | Zero forced SaaS |
| **Idle Footprint** | Cloud `API` + Python Action | In-process Rust `<200 ms` | Fast local CLI | Low RSS |
| **Offline / Air-Gap** | Fails without Anthropic `API` | Full `AirgapLocal` default | Local DB / offline rules | Local-first |
| **Guarantee Type** | Probabilistic semantic LLM | Deterministic AST/SCA/secret | Deterministic rules | Defense in depth |
| **Sharbh Status** | Optional BYO `Interop` | Built-in primary lane | Separate dossiers | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Engineer** | Catch auth/logic flaws before merge. | Regex SAST misses complex flows. | Low; keep BYO check optional. | Deterministic-first + semantic layer. |
| **Open-Source Maintainer** | Review external PRs safely. | Prompt injection hides flaws. | Zero; run `VerifyLane 0` local. | `UntrustedExternal` taint rules. |
| **Air-Gapped Team** | Audit private diffs offline. | Cloud `API` blocks air-gap use. | Zero; local `srx-llm` weights. | Model-neutral local review. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged PR comment poses as reviewer. | Signed GitHub Action context. | Tag PR inputs `UntrustedExternal`. |
| **Tampering** | Prompt injection suppresses real bug. | Skeptical second verifier pass. | Run deterministic `VerifyLane 0` always. |
| **Repudiation** | Disputed security approval on PR. | PR comment history. | Emit `VerificationEnvelope` receipt. |
| **Information Disclosure** | Private diff sent to cloud `API`. | Enterprise zero-retention plans. | Block egress in `AirgapLocal`. |
| **Denial of Service** | Huge PR drains API token budget. | Diff-scoped review window. | Cap tokens and run `<200 ms` lane first. |
| **Elevation of Privilege** | Stale Action runs with broad perms. | Scoped GitHub token permissions. | Audit commit SHA before CI pin. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt injection hides critical vuln** | Critical | Medium | Merged security flaw | `VerifyLane 0` + blind test | Keep deterministic gates mandatory. |
| **Private diff leaks to cloud `API`** | High | Medium | IP / secret exposure | Egress policy block | Use `srx-llm` local weights offline. |
| **Repo-wide CVE missed by diff scope** | High | High | Vulnerable dependency ships | `osv-scanner` / `rustsec` | Run full lockfile SCA on every PR. |
| **Stale Action breaks or drifts** | Medium | High | Silent skipped CI check | Push-date / SHA audit | Pin digest or drop stale Action. |
| **LLM token blowout on large PRs** | Low | High | High API billing | Token budget alert | Pre-filter with `<200 ms` rules. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineers, DevSecOps leads, and Claude-subscribed teams who review pull requests for auth and injection flaws. |
| **Positioning & Messaging** | Semantic diff review catches complex logic bugs that regex SAST misses while a skeptical second pass cuts noisy warnings. |
| **Distribution & Acquisition Channels** | Public `MIT` GitHub repository (`7,420` stars), GitHub Action CI workflows, and `/security-review` inside Claude Code CLI. |
| **Pricing, Packaging & Monetization** | Wrapper repo ships free under `MIT`; cloud inference and enterprise multi-agent scanners require paid proprietary Anthropic plans (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Developers start free with `/security-review` or the Action on branch diffs, then expand into enterprise Anthropic security dashboards. |
| **Ecosystem, Partnerships & Moats** | Tight integration with Claude Code CLI, IDE extensions, GitHub PR threads, and proprietary Anthropic models reinforces cloud gravity. |
| **Retention, Expansion & Risks** | CI workflow adoption drives retention; stale public pushes (`2026-02-11`), prompt injection, and cloud egress hinder regulated teams. |

### Sharbh Counter-GTM Playbook

* Position `anthropics/claude-code-security-review` strictly as an optional BYO `Interop` check for teams on active Claude plans (`FF-VRF-003`).
* Run `<200 ms`, zero-token `VerifyLane 0` (`ast-grep-core`, `rustsec`, `osv-scanner`) inside `srx-verify` before any optional cloud scan (`ADR-0002`, `ADR-0004`).
* Keep external scanners out of `srx` core, while `AirgapLocal` semantic audits route to local `srx-llm` weights and `srx-oracle` (`ADR-0005`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Convenient semantic `/security-review` workflow that spots logic-level auth and data-flow flaws missed by simple regex linters.
* Secondary skeptical filter cuts low-severity PR alert fatigue.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` only:** Teams with Claude plans may run `/security-review` externally as a supplementary check without linking Anthropic's cloud into Sharbh core (`ADR-0001`, `ADR-0006`, `FF-VRF-003`).
* **Deterministic-first local defense (`srx-verify`):** Runs `VerifyLane 0` (`ast-grep-core`, `rustsec`, `osv-scanner`, secret scan) locally in `<200 ms` at zero token cost before model-neutral semantic review or `srx-oracle` blind holdouts (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Multi-provider and `UntrustedExternal`:** Supports local weights (`srx-llm`) or any BYOK provider while marking PR diffs untrusted (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never replace deterministic SAST/SCA/secret gates with probabilistic LLM-only review.
* Never require uploads of private diffs to one cloud LLM vendor for security triage.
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
