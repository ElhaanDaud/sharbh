# Kodo IDE (`Kodo-IDE/Kodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Kodo-IDE/Kodo](https://github.com/Kodo-IDE/Kodo) (docs: [kodo-ide.github.io](https://kodo-ide.github.io/))
* **Access & License:** Open-source **`GNU GPL-3.0`** copyleft (previously mislabeled proprietary and misattributed to `ikamensh/kodo`; excluded under Sharbh's `MIT` license boundary)
* **Language / Stack:** **`.NET` / C#** desktop coding client
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodo IDE** (`Kodo-IDE/Kodo`, distinct from `MIT` Python `ikamensh/kodo` orchestrator and `OpenKodo/openkodo` desktop IDE)
<!-- srx:research:start -->
* **Verified Snapshot:** site `https://github.com/Kodo-IDE/Kodo` | docs `https://kodo-ide.github.io/` | license `GPL-3.0` | verified `2026-12-20` (`curated-web`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kodo IDE (`Kodo-IDE/Kodo`) is a **GNU `GPL-3.0`** FOSS desktop coding client built on **`.NET`**. It is completely distinct from both the `MIT` Python multi-agent orchestrator `ikamensh/kodo` and the `OpenKodo/openkodo` desktop IDE.

* **Correction of Wave-1 misattribution:** Earlier catalog metadata wrongly attached `ikamensh/kodo` (`MIT`, `0.5.1`, `140` stars) to this dossier and labeled the client proprietary; live verification resolved the real repository to `Kodo-IDE/Kodo` (`GPL-3.0`).
* **`.NET` desktop application model:** Targets desktop developers working inside the `.NET` CLR runtime rather than native pure-Rust binaries or Unix-socket daemons.
* **Standalone graphical IDE shell:** Bundles editor UI, workspace controls, and desktop window chrome in one graphical package.
* **Strict copyleft boundary (`GPL-3.0`):** Ships under `GNU GPL-3.0`, granting end-user source freedoms while barring embedding or code copying into `MIT`-licensed workspaces.
* **No Unix-socket control daemon:** Lacks a headless `<50 MB` resident control plane separating UI surfaces from PTY survival and sandboxed agent execution.
* **No `Cedar` or `Landlock` integration:** Does not expose Z3-analyzable policy authorization or kernel-level filesystem sandboxing for autonomous coding agents.
* **No Task DAG or CoW worktree engine:** Does not provide transactional SQLite lease claiming, APFS/FICLONE CoW worktrees, or blind oracle verification.
* **Name-collision ecosystem:** Shares the "Kodo" name with `ikamensh/kodo` (Python orchestrator) and `OpenKodo/openkodo` (separate desktop IDE), requiring strict slug disambiguation.
* **Documentation site:** Publishes project pages and documentation at `https://kodo-ide.github.io/`.
* **Static desktop distribution:** Targets local desktop installs rather than five-surface (`CLI`, `TUI`, `Desktop`, `Web`, `Mobile`) P2P synchronization.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not primary | Desktop-oriented IDE package; no headless multi-agent daemon CLI. |
| TUI | Not shipped | No native terminal UI client. |
| Desktop GUI | Primary | `.NET` desktop IDE application (`Kodo-IDE/Kodo`). |
| IDE | Primary | Standalone desktop coding environment (`GPL-3.0`). |
| Web | Docs only | Static documentation hosted at `kodo-ide.github.io`; no browser IDE. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Disambiguation rule:** Always separate `Kodo-IDE/Kodo` (`.NET`, `GPL-3.0`) from `ikamensh/kodo` (`Python`, `MIT`, tracked in [Kodo dossier](../kodo/README.md)) and `OpenKodo/openkodo` (tracked in [OpenKodo dossier](../openkodo/README.md)).
* **Source verification:** Direct GitHub API star/release telemetry awaits next online `srx-dossier refresh`; this snapshot records curated web verification only without fabricated counts.

---

## Architecture

```mermaid
flowchart LR
    User["Desktop Developer"] --> App["Kodo IDE Desktop (.NET / C#, GPL-3.0)"]
    App --> CLR[".NET CLR Runtime"]
    App --> UI["Desktop Editor Window"]
    Note1["Distinct: ikamensh/kodo (MIT Python)"] -. "Not Related" .-> App
    Note2["Distinct: OpenKodo/openkodo"] -. "Not Related" .-> App
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, cold-start latency, or large-repo indexing benchmarks against pure-Rust editors (`unmeasured` `.NET` desktop overhead).
* **API telemetry note:** Star count and latest tag are omitted pending direct `Kodo-IDE/Kodo` GitHub API sync (previous `140` stars / `0.5.1` values belonged to `ikamensh/kodo` and were removed).
* **License class:** Confirmed `GNU GPL-3.0` copyleft (`0` permissive crates linkable into Sharbh's `MIT` core).

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0` copyleft incompatibility:** Blocks linking, bundling, or copying code into Sharbh's `MIT` core (`AGENTS.md` Section 1).
* **Incompatible `.NET` runtime stack:** Introduces CLR runtime dependencies misaligned with Sharbh's pure-Rust macOS/Linux target and `<50 MB` idle daemon budget.
* **Frequent catalog name collisions:** Easily confused with `ikamensh/kodo` and `OpenKodo/openkodo` during automated scraping and dependency audits.
* **Missing agentic safety stack:** Lacks `srx-oracle` blind verification, `Cedar` policy authorization, and OS-level `Landlock`/microVM sandboxing.
* **Desktop-only surface lock-in:** Offers no headless SSH TUI, mobile approval client, or collaborative P2P daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Offers a FOSS `.NET` desktop coding environment (`GPL-3.0`) for developers preferring that ecosystem.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `Kodo-IDE/Kodo` strictly from its `MIT` workspace, Cargo graph, and interop list due to `GPL-3.0` copyleft terms and its `.NET` runtime stack.
* **Clean-room pure-Rust ADE:** Delivers unified editing (`ropey` + `tree-sitter`), crash-isolated PTYs (`srx-pty`), multi-agent worktree DAGs (`srx-kernel`), and native UI (`srx-ui`) in pure Rust under `MIT`.
* **Accurate catalog hygiene:** Clears the accidental `ikamensh/kodo` misattribution so downstream audits trace the right upstream repo and license.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft contamination inside an `MIT` core ADE.
* Heavy `.NET` desktop runtime requirements disconnected from Unix-socket control planes and `Cedar`/`Landlock` sandboxing.
* Misattributed repo snapshots across similarly named projects.

---

## Primary Sources

* [Kodo-IDE/Kodo GitHub repository](https://github.com/Kodo-IDE/Kodo)
* [Kodo IDE official documentation site](https://kodo-ide.github.io/)
* [GNU GPL-3.0 license specification](https://www.gnu.org/licenses/gpl-3.0.html)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Kodo Dossier (`ikamensh/kodo`)](../kodo/README.md)
* [OpenKodo Dossier](../openkodo/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
