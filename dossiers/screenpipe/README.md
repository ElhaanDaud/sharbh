# Screenpipe

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [screenpipe/screenpipe](https://github.com/screenpipe/screenpipe) *(transferred from `mediar-ai/screenpipe`; `screenpipe.com`)*
* **Access & License:** Source-available, **Screenpipe Commercial License** *(Copyright Negentropy Labs, Inc.; All rights reserved; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** **Rust** workspace + **TypeScript** apps (`crates/`, `apps/`, `packages/`, `evals/`, `Cargo.toml`, `rust-toolchain.toml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Screenpipe** (`screenpipe/screenpipe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `screenpipe/screenpipe` | SPDX `NOASSERTION` | release `app-v2.7.221` | stars `22,829` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Provides headless capture, REST API, SDK, and pipe interfaces alongside desktop apps. |
| **TUI** | None | No full-screen terminal UI documented in the root README. |
| **Desktop GUI** | Full | Ships downloadable desktop application (`app-v2.7.221`) for continuous local screen and audio capture. |
| **IDE** | None | Feeds discovered workflows to external agents via `MCP`, REST API, SDK, or pipes. |
| **Web** | Partial | Local web/app UI plus optional cloud AI, sync, and managed team storage paths. |
| **Mobile** | None | No native mobile capture client documented in root README. |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Source-available license file:** Root `LICENSE.md` declares the proprietary *Screenpipe Commercial License* (Negentropy Labs, Inc., all rights reserved).
* **Multi-agent repo scaffolding:** Ships `.claude/`, `.impeccable/`, `AGENTS.md`, `CLAUDE.md`, `6w.json`, `evals/`, and `lefthook.yml`.
* **Rust and JS workspace:** Combines `Cargo.toml` / `Cargo.lock` / `crates/` with `package.json` / `apps/` / `packages/` / `biome.json`.

---

## Core Concepts and Technical Mechanisms

* **Continuous local capture (*YC S26*):** Records screen activity and audio locally on-device with natural-language search over history.
* **Four-stage workflow discovery loop:** Follows `capture, discover, review, run anywhere` linked back to source recordings.
* **Agent handoff surfaces:** Exports reviewed workflows to external agents (including Hermes and OpenClaw) via `MCP`, REST API, SDK, or pipes.
* **Local-first default with optional cloud paths:** Keeps capture history on-device by default while offering separate cloud AI, sync, and managed team storage paths.
* **Disqualification boundary:** Sharbh disqualifies `screenpipe` because `LICENSE.md` uses the `Screenpipe Commercial License` (`NOASSERTION`).
* **Rust workspace layout:** Organizes native crates under `crates/` with `Cargo.toml`, `Cargo.lock`, and `.cargo/` configs.
* **JS monorepo layout:** Stores desktop and web packages under `apps/` and `packages/` with `package.json`, `biome.json`, and `lefthook.yml`.
* **Release and eval artifacts:** Tracks release `app-v2.7.221` plus evaluation and infra files in `evals/`, `infra/`, and `6w.json`.
* **Agent guidance files:** Includes `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.impeccable/`, and `docs/` in `mediar-ai/screenpipe`.
* **Sharbh clean-room posture:** Designs `MIT` capture and `MCP` / `ACP v2` / `WASI 0.3` integrations under `Cedar`, `Landlock`, and `Seatbelt` controls.

```mermaid
flowchart LR
    Cap["Continuous Local Screen + Audio Capture"] --> Disc["Discover Recurring Workflows"]
    Disc --> Rev["Human Review + Exceptions + Checks"]
    Rev --> Out["MCP / REST API / SDK / Pipes"]
    Out --> Lic["Blocked: Screenpipe Commercial License"]
```

---

## Release Notes and Feature Evolution

* **`app-v2.7.221` (`2026-12-18`, pushed `2026-12-21`, `22,829` stars, `2,350` forks, `Screenpipe Commercial License`):** Pivoted from raw local screen/audio memory into continuous workflow discovery (*"finds the work worth automating"*) with human review and `MCP`/API/pipe agent handoff under YC S26.

---

## Application Settings, Keybindings, and Configuration Schema

* **Rust toolchain:** Pins compiler settings in `rust-toolchain.toml`, `Cargo.toml`, and `.cargo/`.
* **JS/TS tooling:** Uses `package.json`, `biome.json`, and `lefthook.yml`.
* **Evaluation directory:** Contains `evals/`, `docs/`, `infra/`, `scripts/`, and `third-party/`.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Engineers do not copy code, prompts, templates, or schemas from `screenpipe/screenpipe` due to its commercial license.
2. **Observable UX pattern:** Capture continuous task context locally, detect repeated multi-step patterns, present source-linked review cards, and export approved workflows.
3. **Sharbh clean-room alternative:** Build opt-in, privacy-bounded workflow replay strictly inside Sharbh under `MIT` without mandatory always-on screen/audio surveillance.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified commercial license; never linked or benchmarked in-tree).
* **GitHub traction:** `22,829` stars, `2,350` forks, and `17` open issues on `screenpipe/screenpipe` (`Screenpipe Commercial License`), release `app-v2.7.221`.

---

## Security Posture, CVEs, and User Pain Points

* **High-sensitivity capture surface:** Continuous screen and audio recording captures passwords, private messages, and confidential code unless strictly filtered and redacted.
* **Commercial license barrier:** GitHub API returns `NOASSERTION`, masking the all-rights-reserved `Screenpipe Commercial License` in `LICENSE.md`.
* **Optional cloud data paths:** Cloud AI, sync, and managed team storage require explicit operator review so local captures never leave the device silently.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.

---

## Architectural Trade-offs and Limitations

* **All-rights-reserved Rust code:** Despite strong Rust engineering, the commercial license bars reuse inside Sharbh's `MIT` workspace.
* **Always-on recording vs explicit ADE context:** Continuous screen/audio capture creates heavy privacy, storage, and CPU/battery costs compared to structured Git/terminal/editor event logs.
* **Unbounded PII exposure:** Broad OS-wide capture raises enterprise compliance barriers that scoped workspace observability avoids.

---

## SWOT Analysis

* **Strengths:** High traction (`22,829` stars, YC S26), strong Rust foundation, sharp `capture to discover to review to run` workflow framing, and `MCP`/REST/pipe handoffs.
* **Weaknesses:** Restrictive `Screenpipe Commercial License` (all rights reserved), extreme privacy sensitivity of always-on screen/audio capture, and separate cloud sync paths.
* **Opportunities:** Validates source-linked human review of discovered workflows inside Sharbh using structured terminal, editor, and Git receipts instead of raw video surveillance.
* **Threats:** Enterprise security and privacy teams reject always-on screen/audio recorders in favor of opt-in, redacted, event-structured `MIT` tools.

---

## Competitive Positioning and TCO

| Dimension | Screenpipe (`app-v2.7.221`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Screenpipe Commercial License` | Clean-room `MIT` core |
| Runtime stack | Rust + TypeScript desktop app | Pure-Rust `srx` / `srxd` |
| Data captured | Continuous screen + audio video | Structured opt-in ADE/Git/PTY events |
| Privacy boundary | Local default + separate cloud paths | Local-only by default + secret scrubbing |
| Workflow review | Source-linked discovery cards | Signed `srx-audit.db` wave receipts |
| Agent handoff | `MCP` / REST / SDK / pipes | Native `MCP` + `ACP v2` + `WASI 0.3` |

* **Operational TCO:** Disqualifying `screenpipe` avoids commercial license obligations and continuous video-storage privacy liability while keeping structured workflow discovery under `MIT`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Operations engineer:** Wants to turn repeated manual work into reviewed, auditable automations handed off to coding agents over `MCP`.
* **Privacy operator:** Wants workflow discovery without continuous full-screen video or microphone recording capturing sensitive secrets.
* **Compliance team:** Needs clean-room `MIT` tools with explicit audit trails rather than all-rights-reserved source-available software.
* **Switching costs:** Zero for Sharbh users; `screenpipe` is disqualified from runtime linkage and replaced conceptually by structured ADE event logs.

---

## STRIDE Threat Model

| Category | Risk in Screenpipe (`app-v2.7.221`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `NOASSERTION` hides commercial license terms | Inspect raw `LICENSE.md` on every audit |
| **Tampering** | Discovered workflow edited before automation run | Require human review + signed workflow specs |
| **Repudiation** | Unverified pipe execution obscures original trigger | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Always-on capture records secrets and private chats | Never record raw screen/audio by default; scrub logs |
| **Denial of Service** | Continuous video/OCR recording drains battery/disk | Use lightweight structured event indexing |
| **Elevation of Privilege** | Exported agent pipes run with broad host rights | Gate execution via `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Consumer assumes OSS license on `NOASSERTION` | Commercial license breach | Critical | Raw `LICENSE.md` check | Mark `Disqualified` in `dossiers/` |
| Password or key appears in screen frame | Sensitive credential stored on disk | Critical | Secret-capture audit | Prefer structured opt-in ADE events over video |
| Cloud sync enabled accidentally | Private work history leaves device | High | Egress policy gate | Local-only default with explicit outbound consent |
| Unreviewed workflow runs destructively | Unintended automation side effects | High | Human review gate | Require explicit acceptance check before run |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual knowledge workers, operations engineers, and automation builders seeking local screen and audio recall (`22,829` stars, `YC S26`). |
| **Positioning & Messaging** | Markets continuous local screen and audio recording as workflow discovery (`capture, discover, review, run anywhere`) feeding coding agents. |
| **Distribution & Acquisition Channels** | Open-source GitHub funnel (`screenpipe/screenpipe`, `2,350` forks), downloadable desktop releases (`app-v2.7.221`), and `screenpipe.com` outbound links. |
| **Pricing, Packaging & Monetization** | Source-available `Screenpipe Commercial License` (`NOASSERTION` on GitHub) paired with optional cloud AI, sync, and managed team storage; exact pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Free local desktop app install captures screen and audio history, surfaces recurring workflows, and upgrades teams toward managed cloud sync. |
| **Ecosystem, Partnerships & Moats** | Exports reviewed workflows via `MCP`, REST API, SDK, and pipes to external agents including Hermes and OpenClaw across Rust and TypeScript packages. |
| **Retention, Expansion & Risks** | High friction from all-rights-reserved licensing, always-on PII capture risks, and separate cloud data paths; ARR and customer counts remain `Undisclosed`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target security-conscious teams rejecting `Screenpipe Commercial License` (`NOASSERTION`) terms and always-on screen or microphone surveillance of credentials.
* **Migration path to `MIT` pure-Rust crates:** Capture opt-in, redacted Git, editor, and PTY receipts in `srx-audit.db` inside `srxd`. Replay reviewed workflows over `MCP`, `ACP v2`, and `WASI 0.3` in `ADR-0007` CoW worktrees.
* **Auditability and governance counter-messaging:** Pure-Rust `MIT` provenance with `Cedar`, `Landlock`, and `Seatbelt` enforcement replaces proprietary all-rights-reserved video capture with verifiable zero-surveillance automation.

---

## How Sharbh Surpasses or Uses This

### What Makes Screenpipe Effective Today

* Articulates a crisp `capture, discover, review, run anywhere` loop (`22,829` stars, YC S26) linking discovered recurring workflows back to concrete source evidence and handing them to agents via `MCP`.

### How Sharbh Outperforms or Uses It

* **Structured privacy-safe discovery:** Replaces continuous screen/audio recording with opt-in, redacted Git, editor, and PTY event logs inside `srx-audit.db`.
* **Clean-room `MIT` workspace:** Excludes `Screenpipe Commercial License` completely and implements workflow discovery and replay strictly in clean-room `MIT` Rust.
* **Least-privilege handoff:** Executes reviewed workflows inside CoW worktrees gated by `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* All-rights-reserved source-available `Screenpipe Commercial License`.
* Always-on screen and audio recording that risks capturing secrets and personal communications.
* Optional cloud sync and managed team storage paths sitting adjacent to high-sensitivity local history.

---

## Primary Sources

* [screenpipe/screenpipe Repository and LICENSE.md](https://github.com/screenpipe/screenpipe)
* [Screenpipe Official Site (screenpipe.com)](https://screenpipe.com)

---

## Cross-References

* [Dyad Dossier](../dyad/README.md)
* [MCP Inspector Dossier](../mcp-inspector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
