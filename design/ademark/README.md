# ADEMark (`zqkra/ademark`)

* **Category:** Track 8C — Memory, QA/Browser, SRE, and Evaluation Harnesses
* **Source Repository:** `https://github.com/zqkra/ademark` (`ademark.dev`)
* **Access & License:** Code **`Apache-2.0`** (`LICENSE`); published benchmark data **`CC-BY-4.0`** (`LICENSE-DATA`). The ADEMark name and logo are excluded from both licenses.
* **Language / Stack:** Open evaluation harness and raw v1/v2 data suites on macOS (tested against a **Bare CLI** control: Claude Code in Ghostty).
* **Sharbh Verdict:** **`Interop`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zqkra/ademark` | SPDX `Apache-2.0` | release `v1.0.1` | stars `67` | pushed `2026-12-06` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

ADEMark measures the runtime cost, responsiveness, and fault tolerance of Agentic Development Environments (ADEs). It compares desktop ADE applications against a **Bare CLI** control group on identical macOS hardware. It evaluates desktop wrappers rather than raw model coding accuracy.

### Core Benchmark Dimensions (v2)

* **Launch and UI latency:** Cold start, relaunch after quit, new-thread open time, time-to-first-word, and typing lag during multi-agent streaming.
* **Resource footprint:** Idle RAM with multiple threads, active RAM under streaming load, and CPU use.
* **Token overhead ("hello tax"):** Extra background tokens sent before real work starts (for example, a simple "hi" prompt).
* **Orchestration:** Multi-agent coordination across parallel tasks.
* **Resilience:** State recovery after forced agent process kills and a 30-second network cut.

### Published v2 Reference Signals

* **Cold start:** Bare CLI `~0.77 s`; fastest GUI wrapper (`super.engineering`) `~1.50 s`.
* **Idle RAM:** `~119 MB` (`super.engineering`) to `~2,397 MB` (`Emdash`), versus Bare CLI `~873 MB`.
* **Token overhead:** `~19.5K` tokens on lean setups to `120K+` tokens on verbose wrappers.
* **Typing lag and resilience:** `Paseo` leads typing latency under load. Only `super.engineering`, `MonoCode`, and `Cloudroom` resumed after a 30-second network cut.

---

## Architectural Trade-offs and Limitations

* **macOS-only baseline:** Published v2 suites target dedicated macOS hardware (Apple M5 Pro instances) and do not yet publish Linux desktop results.
* **Wrapper-scoped metrics:** ADEMark tests client overhead, token tax, and recovery. It does not grade code correctness, proof soundness, or sandbox security.
* **Trademark boundary:** Sharbh must not brand its own product or internal suites under the ADEMark name.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Isolates ADE client overhead from model intelligence through a Bare CLI control baseline.
* Tracks concrete user pain: idle RAM, typing lag under load, hidden "hello tax" tokens, and forced-disconnect recovery.
* Publishes reproducible harnesses (`Apache-2.0`) and open data (`CC-BY-4.0`).

### How Sharbh Outperforms or Uses It

* **Out-of-process CI target (`Interop`):** Sharbh runs ADEMark suites externally inside its evaluation workflow without bundling ADEMark code or data.
* **Architectural budget alignment:** Sharbh targets `<50 MB` idle RSS for `srxd`, `<15 MB` base RSS for `srx-pty`, and `<250 MB` base GPU desktop memory.
* **Zero hidden token tax:** Sharbh ships a `<1k`-token minimal prompt mode and lazy `50–100`-token `SKILL.md` stubs to minimize the "hello tax".
* **Built-in resilience:** Crash-surviving `srx-pty` (`SessionManifest`, N-1 skew) and durable SQLite `session_inbox` keep sessions intact across daemon kills and 30-second network cuts.

### Structural Weaknesses Sharbh Refuses to Inherit

* **Electron RAM inflation:** Sharbh avoids `700 MB–2.4 GB` desktop footprints through native Rust clients.
* **Silent wrapper token burn:** Sharbh exposes exact prompt-token budgets per session in `AdeSpanEvent`.
* **Platform-blind measurements:** Sharbh extends local benchmark gates across both macOS and Linux targets.

---

## References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
