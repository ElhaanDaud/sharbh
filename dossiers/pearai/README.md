# PearAI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [trypear/pearai-master](https://github.com/trypear/pearai-master)
* **Access & License:** **Mixed OSS + commercial** (reverted Sept 2024 "Pear Enterprise License" violation; `pearai-submodule` `Apache-2.0`; `pearai-app` `MIT`/`Apache-2.0` inheritance with documented README vs. `LICENSE` inconsistencies; hosted `PearAI Server` commercial/credit-billed)
* **Language / Stack:** TypeScript, Electron VS Code fork (`pearai-app`) embedding a forked Continue layer (`pearai-submodule`) plus bundled extensions (e.g., Roo Code)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **PearAI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trypear/pearai-master` | release `v1.8.9` | stars `771` | pushed `2026-06-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

PearAI bundles existing open-source AI editor components—`Code - OSS`, a forked `Continue.dev` submodule (`pearai-submodule`), and third-party agent extensions—inside one Electron desktop shell paired with an optional credit-billed router (`PearAI Server`).

* **Multi-repo submodule layout:** Coordinates `trypear/pearai-master`, `pearai-app` (VS Code fork), and `pearai-submodule` (forked Continue core) as separate Git repositories.
* **Electron `Code - OSS` shell:** Inherits VS Code's full TypeScript/Electron desktop editor, extension host, terminal panel, and workspace UI.
* **Forked Continue chat/edit layer:** Embeds Continue's `Apache-2.0` chat, inline edit, and context-provider stack inside the editor sidebar.
* **Roo Code / extension bundling:** Later releases (including `v1.8.9`) integrate third-party agentic extensions such as Roo Code and memory helpers alongside the forked sidebar.
* **Optional hosted router (`PearAI Server`):** Offers subscription/credit-billed proxying across frontier models beside BYOK configuration.
* **September 2024 license incident:** Initially applied a custom proprietary "Pear Enterprise License" over `Apache-2.0` Continue derivatives before reverting after public backlash.
* **Branding mass-replacement fork:** Early commits replaced upstream `Continue` identifiers with `PearAI` branding, sparking attribution and originality criticism.
* **Zero-config installer UX:** Targets developers who want VS Code plus pre-wired AI chat, inline edit, and memory in a single download.
* **Delayed release cadence:** Snapshot shows `v1.8.9` and last push `2026-06-19`, trailing faster-moving upstream forks.
* **No original compiler or runtime core:** Contributes packaging and SaaS billing glue rather than a new editor buffer, terminal engine, or agent verifier.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Inherited | Standard VS Code CLI wrapper flags from `Code - OSS`. |
| TUI | Not shipped | No native terminal UI. |
| Desktop GUI | Primary | Electron VS Code fork (`pearai-app`) for macOS, Windows, and Linux. |
| IDE | Primary | Full `Code - OSS` fork with bundled `pearai-submodule` and Roo Code integrations. |
| Web | Hosted router only | Commercial `PearAI Server` billing/account portal; no native cloud IDE workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Build & submodule workflow:** Builds require syncing `pearai-app` and `pearai-submodule` inside `trypear/pearai-master` rather than a single monolithic workspace.
* **Inherited VS Code flags:** Supports standard `Code - OSS` runtime switches (`--disable-extensions`, `--user-data-dir`) without unique agent sandboxing flags.
* **Community wrappers:** Minimal independent wrapper ecosystem beyond small fork mirrors and issue-tracker scripts.

---

## Architecture

```mermaid
flowchart LR
    User["Developer"] --> Master["trypear/pearai-master"]
    Master --> App["pearai-app (Electron VS Code Fork)"]
    Master --> Sub["pearai-submodule (Continue Apache-2.0 Fork)"]
    App --> Ext["Bundled Extensions (Roo Code / Memory)"]
    Sub --> Server["PearAI Server (Commercial Credit Router) or BYOK"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, startup-latency, or typing-latency benchmarks against upstream VS Code or native Rust editors (`unmeasured` runtime overhead).
* **Repository baseline:** `trypear/pearai-master` holds `771` GitHub stars, release `v1.8.9`, and last push `2026-06-19`.
* **Structural cost:** Inherits Electron + Node.js multi-process memory overhead from `Code - OSS` plus duplicate extension-host memory for bundled AI tools.

---

## Architectural Trade-offs, Security & User Pain Points

* **Severe licensing-governance precedent:** Applying a custom proprietary "Pear Enterprise License" (reportedly LLM-drafted) over `Apache-2.0` Continue code in September 2024 destroyed community trust.
* **Inconsistent repo license metadata:** Auditors noted mismatches between repository README claims, submodule licenses, and root `LICENSE` files.
* **Thin derivative value:** Wraps upstream VS Code, Continue, and Roo Code with minimal architectural innovation, forcing constant rebase maintenance.
* **Intermediary SaaS dependency:** Hosted `PearAI Server` adds credit-metering overhead and an extra network hop for non-BYOK users.
* **Heavy Electron baseline:** Multi-process Chromium and extension-host memory usage conflicts with Sharbh's low-RSS pure-Rust target.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Confirms developer appetite for a single installer combining editor, chat, inline edits, and optional BYOK or routed model access.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh strictly excludes PearAI code, submodules, and hosted services from its `MIT` workspace due to past license violations and derivative Electron bloat.
* **Clean-room pure-Rust ADE:** Sharbh implements editing (`ropey`), syntax (`tree-sitter`), terminals (`alacritty_terminal`), agents (`srx-agent`), and BYOK routing (`srx-llm`) from first principles in Rust.
* **Automated license compliance:** `cargo-deny` and SBOM verification enforce exact allowlisted licenses on every crate with zero manual README drift.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relabeling upstream open-source projects behind ambiguous or non-OSI custom license terms.
* Shipping heavyweight Electron forks that bundle multiple redundant third-party extensions.
* Routing local-first coding traffic through an intermediary credit-billed SaaS proxy.

---

## Primary Sources

* [trypear/pearai-master GitHub repository](https://github.com/trypear/pearai-master)
* [PearAI releases page](https://github.com/trypear/pearai-master/releases)
* [TechCrunch coverage of September 2024 PearAI license controversy](https://techcrunch.com/2024/09/30/yc-backed-pearai-apologizes-for-forking-open-source-project-and-changing-the-license/)
* [Hacker News discussion on PearAI licensing and Continue fork](https://news.ycombinator.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
