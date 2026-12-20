# ADEMark (`zqkra/ademark`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [zqkra/ademark](https://github.com/zqkra/ademark)
* **Access & License:** Code **Apache-2.0** (`LICENSE`); published benchmark data **CC-BY-4.0** (`LICENSE-DATA`); ADEMark name and logo excluded from both licenses
* **Language / Stack:** macOS desktop ADE benchmark harness and raw v1/v2 data suites measured against a `Bare CLI` baseline (`Claude Code` in `Ghostty`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ADEMark** (`zqkra/ademark`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zqkra/ademark` | SPDX `Apache-2.0` | release `v1.0.1` | stars `67` | pushed `2026-12-06` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

ADEMark (`v1.0.1`, `ademark.dev`) benchmarks the client-side runtime weight, responsiveness, token tax, and fault resilience of desktop Agentic Development Environments (`ADEs`)—comparing wrappers such as `super.engineering`, `Paseo`, `Emdash`, `Orca`, `MonoCode`, and `Cloudroom` against a `Bare CLI` control baseline on identical macOS hardware.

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

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Harness scripts run locally on macOS measuring target ADE processes, network cuts, and token logs. |
| TUI | None | Emits structured benchmark logs and raw JSON/CSV data files. |
| Desktop GUI | None | Tests desktop ADE GUIs externally rather than shipping its own GUI app. |
| IDE | None | Measures IDE/ADE wrappers externally. |
| Web | Partial | Published leaderboard and v1/v2 data results hosted at `ademark.dev`. |
| Mobile | None | No mobile benchmark suite. |
| Tablet | None | No tablet benchmark suite. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Data license (`LICENSE-DATA`):** Always keep `CC-BY-4.0` attribution when citing published v1/v2 raw measurement datasets.
* **Dedicated hardware control:** Published v2 suites execute on matched macOS Apple Silicon instances (cited in existing Sharbh notes as Apple M5 Pro) to reduce background noise.
* **30-second network-drop probe:** Simulates transient offline/laptop-wake events exposing wrappers that abort running sessions irreversibly.
* **Brand restriction:** Do not label internal Sharbh benchmarks or product badges with the "ADEMark" trademark.

---

## Architecture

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

* Separating wrapper runtime overhead from raw LLM intelligence turns Electron RAM bloat and hidden prompt tax into visible numbers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `67` GitHub stars, release `v1.0.1`, pushed `2026-12-06`, license `Apache-2.0` (`LICENSE`) / `CC-BY-4.0` (`LICENSE-DATA`).
* **Published v2 reference signals (from existing Sharbh dossier citing `ademark.dev`):** Cold start `~0.77 s` (`Bare CLI`) vs `~1.50 s` fastest GUI (`super.engineering`); idle RAM `~119 MB` (`super.engineering`) to `~2,397 MB` (`Emdash`) vs `Bare CLI ~873 MB`; token overhead `~19.5K` to `120K+` tokens; only `super.engineering`, `MonoCode`, and `Cloudroom` resumed after a 30-second network cut.
* **Note:** Sharbh has not yet submitted an official Sharbh desktop run to `ademark.dev`.

---

## Architectural Trade-offs, Security & User Pain Points

* **macOS-only published baseline:** Lacks Linux desktop results, leaving cross-platform memory/GPU comparisons incomplete.
* **No security or correctness track:** High marks on RAM or startup speed say nothing about OS sandboxing, `Cedar` policies, prompt-injection defense, or code quality.
* **Rapidly shifting targets:** Fast-moving desktop ADEs invalidate point-in-time numbers quickly unless re-measured per release.
* **Trademark restriction:** External projects must avoid appropriating the "ADEMark" name/logo for internal badges.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Cleanly isolates desktop ADE client overhead from underlying LLM capability via a `Bare CLI` control.
* Quantifies real developer pain: idle RAM, typing lag under load, hidden "hello tax" tokens, and 30-second disconnect recovery.
* Open `Apache-2.0` scripts plus `CC-BY-4.0` raw data keep measurements auditable.

### How Sharbh Outperforms or Uses It
* **External CI eval target (`Interop`):** Runs ADEMark suites out-of-process in evaluation workflows—never bundled into Sharbh binaries or branded under the ADEMark mark.
* **Low-RSS Rust budgets:** Targets `<50 MB` idle `srxd`, `<15 MB` base `srx-pty`, and `<250 MB` base GPU desktop memory—undercutting Electron wrappers (`700 MB–2.4 GB`).
* **Lean prompt mode:** Ships a `<1k`-token minimal prompt mode and lazy `50–100`-token `SKILL.md` stubs to slash "hello tax" token burn.
* **Crash- and drop-resilient sessions:** Crash-surviving `srx-pty` (`SessionManifest`, N-1 skew) and durable SQLite `session_inbox` ride out daemon kills and 30-second network cuts cleanly.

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
