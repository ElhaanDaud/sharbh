# Nightmail

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [anomalyco/nightmail](https://github.com/anomalyco/nightmail)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Nightmail** (`anomalyco/nightmail`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/nightmail` | SPDX `MIT` | release `v0.6.1` | stars `288` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Nightmail (`anomalyco/nightmail`) is an open-source TypeScript email client repository within the broader `anomalyco` organization. It appeared during ecosystem sweeps of `anomalyco` projects alongside developer-adjacent tools such as `opencode`, `rune`, `psychoscript`, `openauth`, and `wrath`.

* **Product scope:** General-purpose email client mechanics (message syncing, threading, inbox UI) unrelated to code editing, terminal multiplexing, VCS, agent sandboxing, or software verification.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **TypeScript** application stack; orthogonal to Sharbh's pure-Rust ADE runtime.
* **Licensing & supply-chain posture:** Permissive **MIT** license — disqualified strictly on **scope**, not licensing.
* **Scope creep risk:** Pulling general consumer/business communications clients into an ADE expands attack surface (HTML rendering, arbitrary attachment parsing, IMAP/SMTP credential handling) with no benefit to coding-agent loops.
* **Verdict rationale:** Outside ADE developer-workflow scope.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an MIT-licensed TypeScript reference project for email client workflows inside its own domain.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's architecture, Cargo workspace, release archives, and ADE roadmap because email clients sit outside developer ADE workflows.
* **Focused async inbox instead:** Sharbh's priority sidebar and collaboration inbox track agent status (`OSC 7501`), stacked review queues (Refinery), permission prompts (`Cedar`), and encrypted `iroh` offline peer mailboxes — without reimplementing IMAP/SMTP email.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unrelated consumer-app bloat:** Avoids dragging HTML mail renderers, attachment parsers, or TypeScript runtimes into a focused pure-Rust ADE.
* **No mixed scope dilution:** Keeps engineering effort concentrated on the 16 ADE tracks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
