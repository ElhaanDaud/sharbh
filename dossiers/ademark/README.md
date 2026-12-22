# ADEMark (`zqkra/ademark`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [zqkra/ademark](https://github.com/zqkra/ademark)
* **Access & License:** Code **Apache-2.0** (`LICENSE`); published benchmark data **CC-BY-4.0** (`LICENSE-DATA`); ADEMark name and logo excluded from both licenses
* **Language / Stack:** macOS desktop ADE benchmark harness and raw v1/v2 data suites measured against a `Bare CLI` baseline (`Claude Code` in `Ghostty`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ADEMark** (`zqkra/ademark`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zqkra/ademark` | SPDX `Apache-2.0` | release `v1.0.1` | stars `67` | pushed `2026-12-06` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Harness scripts run locally on macOS measuring target ADE processes, network cuts, and token logs. |
| **TUI** | None | Emits structured benchmark logs and raw JSON/CSV data files. |
| **Desktop GUI** | None | Tests desktop ADE GUIs externally rather than shipping its own GUI app. |
| **IDE** | None | Measures IDE/ADE wrappers externally. |
| **Web** | Partial | Published leaderboard and v1/v2 data results hosted at `ademark.dev`. |
| **Mobile** | None | No mobile benchmark suite. |
| **Tablet** | None | No tablet benchmark suite. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Data license (`LICENSE-DATA`):** Always keep `CC-BY-4.0` attribution when citing published v1/v2 raw measurement datasets.
* **Dedicated hardware control:** Published v2 suites execute on matched macOS Apple Silicon instances (cited in existing Sharbh notes as Apple M5 Pro) to reduce background noise.
* **30-second network-drop probe:** Simulates transient offline/laptop-wake events exposing wrappers that abort running sessions irreversibly.
* **Brand restriction:** Do not label internal Sharbh benchmarks or product badges with the "ADEMark" trademark.

---

## Core Concepts and Technical Mechanisms

`ADEMark` (`v1.0.1`, `Apache-2.0` code / `CC-BY-4.0` data, `67` stars, `ademark.dev`) benchmarks the client-side runtime weight, responsiveness, token tax, and fault resilience of desktop Agentic Development Environments (`ADEs`)—comparing wrappers such as `super.engineering`, `Paseo`, `Emdash`, `Orca`, `MonoCode`, and `Cloudroom` against a `Bare CLI` control baseline on identical macOS hardware.

* **`Bare CLI` control group:** Anchors every metric against raw `Claude Code` running inside `Ghostty` so client wrapper overhead separates cleanly from model speed.
* **Cold start and relaunch latency:** Measures launch time, relaunch after quit, new-thread creation, and time-to-first-word across desktop ADE shells.
* **Typing lag under load:** Tracks UI keystroke latency while multiple background agents stream output concurrently.
* **RAM and CPU weight:** Captures idle RSS across multiple open threads, active RAM during streaming, and background CPU burn.
* **Token overhead ("hello tax"):** Measures extra wrapper-injected tokens sent on a bare `"hi"` prompt plus structured background API calls.
* **Multi-agent orchestration track:** Tests running concurrent agents on one task using each ADE's native layout and worktree controls.
* **Fault-recovery resilience:** Injects forced agent process kills and a 30-second network cut to verify session survival and graceful resume.
* **Open harness + data split:** Publishes runner scripts under `Apache-2.0` (`LICENSE`) and raw result datasets under `CC-BY-4.0` (`LICENSE-DATA`).
* **Trademark boundary:** Explicitly excludes the "ADEMark" name and logo from both open licenses.
* **Wrapper-only scope:** Measures client efficiency and resilience rather than coding accuracy, proof soundness, or OS sandbox security.

```mermaid
flowchart LR
  Suite["ADEMark v2 Harness (Apache-2.0)"] --> Base["Bare CLI Control (Claude Code in Ghostty)"]
  Suite --> Target["Target Desktop ADE (Wrapper / Sharbh)"]
  Target --> M1["Cold Start / Relaunch / Typing Lag"]
  Target --> M2["Idle & Active RAM / CPU"]
  Target --> M3["Hello-Tax Token Overhead"]
  Target --> M4["Kill + 30s Network-Cut Recovery"]
  M1 --> Data["Raw Datasets (CC-BY-4.0, ademark.dev)"]
  M4 --> Data
```

---

## Release Notes and Feature Evolution

* **`v1.0.1` (`67` stars, pushed `2026-12-06`):** Active `Apache-2.0` harness and `CC-BY-4.0` v1/v2 benchmark datasets comparing desktop ADE shells against `Bare CLI`.
* **v2 resilience track:** Added 30-second network-cut and forced-kill probes alongside "hello tax" token measurement.
* **Sharbh intake status (verified `2026-12-20`):** External evaluation **`Interop`** target only; zero bundling or trademark use.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `LICENSE` (`Apache-2.0`) | Code | Runner scripts & harness logic | External eval runner only |
| `LICENSE-DATA` (`CC-BY-4.0`) | Data | Raw v1/v2 measurement datasets | Attribution required on cite |
| `Bare CLI` control | Baseline | `Claude Code` inside `Ghostty` | Reference anchor metric |
| 30s network-cut probe | Fault test | Drops network to check resume | Validates `session_inbox` |
| Brand / logo | Trademark | Excluded from open licenses | Never use on Sharbh badges |

---

## Developer Workflow Analysis

1. **Controlled setup:** Evaluator runs on matched macOS Apple Silicon hardware, anchoring metrics with the `Bare CLI` control (`Claude Code` in `Ghostty`).
2. **Metric & fault sweep:** Harness captures cold start, typing lag, idle/active RAM, "hello tax" tokens, forced process kills, and a 30-second network cut.
3. **Sharbh validation:** Sharbh executes equivalent internal benchmarks on both macOS and Linux (without ADEMark branding) to verify `<50 MB` idle `srxd`, `<15 MB` `srx-pty`, and `<1k`-token minimal prompts.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `67` GitHub stars, release `v1.0.1`, pushed `2026-12-06`, license `Apache-2.0` (`LICENSE`) / `CC-BY-4.0` (`LICENSE-DATA`).
* **Published v2 reference signals (attributed to `ademark.dev`, `CC-BY-4.0`):** Cold start `~0.77 s` (`Bare CLI`) vs `~1.50 s` fastest GUI (`super.engineering`); idle RAM `~119 MB` (`super.engineering`) to `~2,397 MB` (`Emdash`) vs `Bare CLI ~873 MB`; token overhead `~19.5K` to `120K+` tokens; only `super.engineering`, `MonoCode`, and `Cloudroom` resumed after a 30-second network cut.
* **Note:** Sharbh has not yet submitted an official Sharbh desktop run to `ademark.dev` (`Unmeasured` official score).

---

## Security Posture, CVEs, and User Pain Points

* **macOS-only published baseline:** Lacks Linux desktop results, leaving cross-platform memory/GPU comparisons incomplete.
* **No security or correctness track:** High marks on RAM or startup speed say nothing about OS sandboxing, `Cedar` policies, prompt-injection defense, or code quality.
* **Rapidly shifting targets:** Fast-moving desktop ADEs invalidate point-in-time numbers quickly unless re-measured per release.
* **Trademark restriction:** External projects must avoid appropriating the "ADEMark" name/logo for internal badges.
* **CVE status:** `Undisclosed` in repo snapshot; benchmark harness executes client binaries locally without OS sandbox guarantees.

---

## SWOT Analysis

* **Strengths:** Separates ADE shell overhead from model intelligence via `Bare CLI`; surfaces real pain (`RAM`, typing lag, "hello tax", 30s drop recovery); `Apache-2.0` + `CC-BY-4.0` transparency.
* **Weaknesses:** macOS-only published baseline; no security or correctness grading; small repo (`67` stars); rapid staleness of point-in-time snapshots.
* **Opportunities:** Run internal macOS + Linux equivalents in CI to enforce Sharbh's `<50 MB` `srxd`, `<250 MB` GPU desktop, and `<1k`-token minimal prompt budgets.
* **Threats:** Gaming wrapper benchmarks while ignoring security/correctness; accidental trademark misuse on badges.

### Strategic Takeaways

* Keep `ADEMark` strictly as an external `Interop` evaluation reference with explicit `CC-BY-4.0` attribution and zero trademark usage.
* Pair runtime weight benchmarks with security (`Cedar`/sandbox) and correctness (`srx-oracle`) gates across both macOS and Linux.

---

## Competitive Positioning and TCO

| Dimension | `ADEMark` (`Apache-2.0` / `CC-BY-4.0`) | Generic LLM Coding Bench | Sharbh Internal Bench | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `$0` (`Apache-2.0` / `CC-BY-4.0`) | `$0` + API tokens | `MIT` (`$0`) | Core strictly `MIT` |
| **What It Measures** | ADE RAM, lag, hello-tax, resilience | Model task pass rate | Client RSS + tokens + fault | `<50 MB` `srxd` RSS |
| **OS Coverage** | macOS published only | Linux / cloud | macOS + Linux | Cross-platform |
| **Security / Sandbox** | Not measured | Rare | `Cedar` + `srx-verify` | Multi-layer gates |
| **Sharbh Status** | External eval `Interop` | Companion `Inspect AI` | Built-in release gate | No ADEMark badge |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ADE Buyer / Lead** | Spot bloated Electron wrappers. | Marketing hides 2 GB idle RAM. | Zero; public `ademark.dev`. | `<250 MB` GPU desktop. |
| **Cost-Conscious Dev** | Cut hidden wrapper token tax. | `19.5K–120K+` hello-tax tokens. | Low; adopt lean prompt. | `<1k`-token minimal mode. |
| **Cross-OS Maintainer** | Track Linux + macOS budgets. | Published suite is macOS-only. | Zero; internal CI gates. | Both macOS & Linux. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized badge uses "ADEMark" mark. | Excluded trademark clause. | Never brand Sharbh metrics as ADEMark. |
| **Tampering** | Cherry-picked quiet vs noisy run. | Matched hardware control. | Re-run with alternating pairs / CI. |
| **Repudiation** | Unreproducible point-in-time claim. | Raw `CC-BY-4.0` datasets. | Record hardware/SHA alongside metrics. |
| **Information Disclosure** | Harness captures live API keys/prompts. | Synthetic `"hi"` test prompts. | Run benches on isolated test profiles. |
| **Denial of Service** | 30s drop test disrupts real sessions. | Dedicated test instance. | Isolate benchmark profile from user data. |
| **Elevation of Privilege** | Harness targets unsandboxed ADE binary. | Dedicated test machine. | Avoid running untrusted targets on prod host. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Trademark misuse on badges** | Medium | Low | Legal/brand dispute | Docs/PR review | Label internal metrics under Sharbh only. |
| **Missing `CC-BY-4.0` attribution** | Low | Medium | Data license non-compliance | License check | Retain explicit `ademark.dev` credit. |
| **Stale snapshot comparison** | Low | High | Misleading competitor table | Release date check | Re-benchmark target releases before citing. |
| **Linux regression blind spot** | Medium | Medium | Slow Linux desktop UX | Internal Linux CI gate | Track macOS and Linux budgets jointly. |
| **Fast-but-insecure optimization** | High | Medium | Weakened sandbox for speed | `Cedar` / `srx-verify` | Never trade isolation for startup ms. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Desktop ADE builders, engineering leads, and cost-conscious developers who compare wrapper RSS, typing lag, "hello tax" tokens, and disconnect recovery. |
| **Positioning & Messaging** | Transparent macOS Apple Silicon benchmark that compares wrappers (`super.engineering`, `Paseo`, `Emdash`, `Orca`, `MonoCode`, `Cloudroom`) against a `Bare CLI` (`Claude Code` in `Ghostty`) control. |
| **Distribution & Acquisition Channels** | GitHub (`zqkra/ademark`, `67` stars, `v1.0.1`, pushed `2026-12-06`) and public v1/v2 data results hosted at `ademark.dev`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` runner scripts (`LICENSE`) plus `CC-BY-4.0` raw datasets (`LICENSE-DATA`); excludes the "ADEMark" name and logo from both open licenses. |
| **Sales Motion & Adoption Loop** | Public leaderboard exposes `700 MB–2.4 GB` Electron RAM and `19.5K–120K+` hello-tax token waste, so ADE authors and buyers audit wrapper weight on matched hardware. |
| **Ecosystem, Partnerships & Moats** | Fault-recovery probes (30-second network cut, forced kill) and `Bare CLI` baseline give sharp diagnostic authority; trademark exclusion guards brand integrity. |
| **Retention, Expansion & Risks** | Reproducible v1/v2 datasets sustain citations; macOS-only baseline, `67`-star niche footprint, absent security/correctness grading, and fast release staleness limit scope. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Use `ADEMark` (`Apache-2.0` runner, `CC-BY-4.0` attribution) as an external client-overhead reference (`FF-EVL-003`) and keep its trademark off Sharbh badges.
* **Zero-lock-in land-and-expand path:** Mirror cold-start, typing-lag, hello-tax (`<1k`-token prompt), and 30-second disconnect probes inside cross-OS macOS and Linux CI gates. Track `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<250 MB` `srx-ui`, and `session_inbox` (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Clear boundary messaging:** Pair client-efficiency budgets with `Cedar` sandboxing and `srx-oracle` verification so fast startups never come from weakening isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Cleanly isolates desktop ADE client overhead from underlying LLM capability via a `Bare CLI` control.
* Quantifies real developer pain: idle RAM, typing lag under load, hidden "hello tax" tokens, and 30-second disconnect recovery.
* Open `Apache-2.0` scripts plus `CC-BY-4.0` raw data keep measurements auditable.

### How Sharbh Outperforms or Uses It

* **External CI eval target (`Interop`):** Runs ADEMark suites out-of-process in evaluation workflows—never bundled into Sharbh binaries or branded under the ADEMark mark (`ADR-0001`, `ADR-0006`, `FF-EVL-003`).
* **Low-RSS Rust budgets:** Targets `<50 MB` idle `srxd`, `<15 MB` base `srx-pty`, and `<250 MB` base GPU desktop memory—undercutting Electron wrappers (`700 MB–2.4 GB`) (`ADR-0002`, `ADR-0005`).
* **Lean prompt mode:** Ships a `<1k`-token minimal prompt mode and lazy `50–100`-token `SKILL.md` stubs to slash "hello tax" token burn (`ADR-0004`, `ADR-0007`).
* **Crash- and drop-resilient sessions:** Crash-surviving `srx-pty` (`SessionManifest`, `N-1` skew) and durable SQLite `session_inbox` ride out daemon kills and 30-second network cuts cleanly (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `700 MB–2.4 GB` Electron RAM footprints inside native Rust clients.
* No hidden wrapper token burn unexposed in `AdeSpanEvent`.
* No macOS-only blind spot; Sharbh tracks benchmark gates on both macOS and Linux.

---

## Primary Sources

* [zqkra/ademark GitHub repository](https://github.com/zqkra/ademark)
* [ADEMark public benchmark portal](https://ademark.dev/)
* [Apache License 2.0 specification](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
