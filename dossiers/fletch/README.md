# Fletch

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [fwdai/fletch](https://github.com/fwdai/fletch)
* **Access & License:** Open-source copyleft, **AGPL-3.0** (public beta; excluded from Sharbh `Apache-2.0` core code, prompt, and schema reuse)
* **Language / Stack:** **Tauri** native **macOS 13+** IDE, **macOS Seatbelt**, **Linux microVMs**, vendored `codegraph` **MCP** server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`fletch`** (`fwdai/fletch`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fwdai/fletch` | SPDX `AGPL-3.0` | release `v0.8.35` | stars `40` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop IDE workflow only; no standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal interface ships upstream. |
| **Desktop GUI** | Native (macOS only) | Tauri desktop app requires macOS 13 or later; no Linux or Windows build. |
| **IDE** | Full (Beta) | Agentic workbench driving parallel `Claude Code`, `Cursor`, and `Codex` sessions. |
| **Web** | None | No browser client or `wasm32` build ships upstream. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No iPadOS or Android tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shared-object clones:** Creates per-agent clones linked to shared Git object storage to cut disk duplication.
* **Vendored `codegraph` watcher:** Launches a background file watcher inside a throwaway mirror clone to keep symbol graphs current.
* **OS sandbox backends:** Wraps agent sessions inside macOS Seatbelt (`sandbox-exec`) or Linux microVMs.
* **Staged execution flow:** Structures work into a `plan`, `build`, `review`, and `test` pipeline across external coding CLIs.

---

## Core Concepts & Technical Mechanisms

Fletch (`fwdai/fletch`) is an `AGPL-3.0` Tauri desktop IDE targeting macOS 13+ for parallel agent coding. It isolates per-agent clones with Seatbelt or Linux microVMs and feeds them a vendored `codegraph` MCP server.

* **Shared-object Git clones:** Gives each parallel agent an isolated repository clone backed by shared Git objects to reduce spawn time and storage.
* **Dual sandbox engines:** Restricts agent filesystem and network permissions through macOS Seatbelt (`sandbox-exec`) or Linux microVMs.
* **Mirror clone index:** Maintains a throwaway mirror clone dedicated to running the vendored `codegraph` symbol indexer.
* **Live file watcher:** Updates call-graph and reference indices incrementally whenever workspace files change.
* **Shared `MCP` context server:** Exposes symbol definitions, references, and call-graphs over one local `MCP` endpoint instead of raw grep loops.
* **Staged agent pipeline:** Coordinates `plan`, `build`, `review`, and `test` phases inside the desktop workbench.
* **Wrapped external CLIs:** Drives `Claude Code`, `Cursor`, and `Codex` as external agent backends rather than owning the loop.
* **Copyleft license barrier:** `AGPL-3.0` excludes any source code, prompt, or template reuse inside Sharbh `Apache-2.0` core crates.
* **macOS-only exclusivity:** Tauri packaging and Seatbelt hooks leave Linux, Windows, SSH TUI, Web, Mobile, Tablet, and TV uncovered.
* **WebView shell overhead:** Embedding a Tauri WebView layer carries higher idle memory and IPC cost than pure-Rust native rendering.

```mermaid
flowchart LR
    UI["Fletch Desktop (Tauri macOS 13+)"] --> Pipe["Plan -> Build -> Review -> Test"]
    Pipe --> Clone["Shared-Object Per-Agent Git Clone"]
    Clone --> SB["Seatbelt / Linux microVM"]
    Mirror["Throwaway Mirror Clone + Watcher"] --> CG["Vendored codegraph MCP Server"]
    CG --> SB
    Sharbh["Sharbh srx-index + srx-vcs CoW + srx-agent"] -.supersedes.-> UI
```

---

## Release Notes and Feature Evolution

* **`v0.8.35` (verified `2026-12-20`, `40` stars):** Active public beta combining Seatbelt/microVM isolation, shared-object clones, and vendored `codegraph` MCP indexing.
* **Recent cadence:** Pushed `2026-12-16` with ongoing beta refinements.
* **Distribution status:** Public beta with no API markup; upgrade paths and internal APIs remain subject to beta change.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| macOS 13+ host check | Runtime | Requires Apple macOS 13+ for desktop build | Cross-platform macOS, Linux, Windows, Web |
| Per-agent clone | Isolation | Shared Git object store per session | APFS/Btrfs/ZFS CoW worktrees (`srx-vcs`) |
| Seatbelt profile | Sandbox | `sandbox-exec` restricts FS/network | Unified `Seatbelt` + `Landlock` + `Cedar` |
| Linux microVM | Sandbox | Optional microVM isolation backend | Optional `Tier1MicroVm` (`srx-sandbox`) |
| `codegraph` MCP | Indexing | Throwaway mirror clone + live watcher | Native `SCIP` + Tree-sitter (`srx-index`) |
| Pipeline stages | Workflow | `plan`, `build`, `review`, `test` | Native `srx-agent` + blind `srx-oracle` |

---

## Developer Workflow Analysis

1. **Workspace launch:** A macOS developer opens a repository inside the Fletch Tauri desktop workbench.
2. **Parallel clone setup:** Fletch provisions shared-object clones and starts the vendored `codegraph` watcher on a throwaway mirror.
3. **Staged CLI runs:** External `Claude Code`, `Cursor`, or `Codex` sessions move through `plan`, `build`, `review`, and `test` inside sandboxes.
4. **Sharbh upgrade:** Sharbh runs native CoW worktrees, incremental `SCIP` indexing without mirror clones, and a first-party `srx-agent` across all six surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `40` GitHub stars on `fwdai/fletch`, release `v0.8.35`, pushed `2026-12-16`, SPDX `AGPL-3.0`.
* **Idle desktop RSS:** Exact Tauri WebView plus mirror-watcher memory footprint remains `Unmeasured`.
* **Clone spawn latency:** Shared-object clone setup time across large monorepos remains `Unmeasured`.
* **Index refresh latency:** `codegraph` watcher rebuild speed remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong default isolation concept:** Running external coding agents under Seatbelt or Linux microVMs cuts accidental host modifications sharply.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `fwdai/fletch` `v0.8.35` as of `2026-12-20`.
* **Copyleft license risk (pain point):** `AGPL-3.0` restricts commercial and permissive `MIT` redistribution of derivative code.
* **Mirror clone disk duplication (pain point):** Keeping a separate throwaway mirror clone plus watcher adds extra metadata and IO churn.
* **macOS-only blind spot (pain point):** Developers on Linux, Windows, or remote SSH boxes cannot open the workbench.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pairs OS-level Seatbelt or microVM isolation with parallel agent clones; live `codegraph` MCP context cuts blind grep scans; clear `plan -> build -> review -> test` workflow. |
| **Weaknesses** | `AGPL-3.0` copyleft license; macOS 13+ lock-in; early beta maturity (`40` stars); WebView overhead; relies on throwaway mirror clone and external agent CLIs. |
| **Opportunities** | Delivering native incremental `SCIP` and Tree-sitter MCP graphs directly from CoW worktrees without mirror clones or copyleft constraints. |
| **Threats** | Apple deprecation risks around `sandbox-exec`; mature cross-platform ADEs absorbing multi-agent sandboxing and graph indexing natively. |

### Strategic Takeaways

* **SO:** Expose a shared local `SCIP` and Tree-sitter graph server (`srx-index`) directly to isolated agent sessions.
* **WO:** Replace throwaway mirror clones with zero-copy APFS/Btrfs/ZFS CoW worktrees (`srx-vcs`).
* **ST:** Own the agent loop inside `srx-agent` with `ChangeId` stacked diffs instead of wrapping unstable third-party CLIs.
* **WT:** Never couple core ADE security or code indexing to macOS-only APIs or `AGPL-3.0` dependencies.

---

## Competitive Positioning and TCO

| Dimension | `Fletch` (`v0.8.35`) | `Cursor` / IDE Wrappers | `Sharbh` (`srx-index` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `AGPL-3.0` (`$0` beta) | Proprietary subscriptions | `MIT` core (`$0`) | Permissive clean-room stack |
| **OS Support** | macOS 13+ only | Cross-platform desktop | macOS, Linux, Windows, Web, Mobile, TV | Full six-surface parity |
| **Agent Isolation** | Seatbelt / Linux microVM | Often unsandboxed host | Seatbelt / Landlock / `WASI 0.3` / microVM | Fail-closed by default |
| **Code Graph** | Throwaway mirror + `codegraph` | Cloud or local embeddings | Direct incremental `SCIP` + Tree-sitter | Zero duplicate mirror |
| **UI Footprint** | Tauri WebView (`Unmeasured`) | Electron / VS Code fork | Pure-Rust `gpui` / `Ratatui` | Low idle RSS |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS Agent Developer** | Run parallel agents without breaking host files. | Beta instability and no SSH/Linux workflow. | Low; wraps standard external CLIs. | Cross-platform CoW worktrees plus `Cedar` sandboxes. |
| **Security-Minded Lead** | Confine coding agents to repo symbols and paths. | `AGPL-3.0` blocks internal fork or embedding. | Low; standard `MCP` protocol surface. | Pure `MIT` kernel with verifiable `DSSE` proofs. |
| **Monorepo Engineer** | Feed agents accurate call-graphs cheaply. | Extra mirror clone duplicates repo metadata. | Low; `SCIP` standard replaces vendored graph. | Direct incremental `srx-index` graph queries. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process queries `codegraph` MCP server. | Localhost IPC boundary. | Bind MCP IPC to authenticated daemon sockets (`SO_PEERCRED`). |
| **Tampering** | Agent edits mirror clone to poison call-graph results. | Mirror clone separated from agent clones. | Validate file hashes inside `srx-index` against `ChangeId`. |
| **Repudiation** | Unclear which CLI stage introduced a broken commit. | Staged `plan/build/review/test` workflow. | Sign stage transitions inside `srx-audit.db` receipts. |
| **Information Disclosure** | External CLI leaks code outside Seatbelt scope. | Seatbelt/microVM network and path rules. | Add `srx-policy` egress host allowlists and DLP redaction. |
| **Denial of Service** | Watcher rebuild loop saturates CPU on large edits. | Incremental file watching. | Apply debounce caps and worker memory limits. |
| **Elevation of Privilege** | Agent escapes WebView IPC or Seatbelt profile. | OS-level sandbox enforcement. | Avoid privileged WebView bridges; keep minimal syscall rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Apple changes `sandbox-exec` behavior** | High | Medium | macOS isolation degrades unexpectedly | Startup self-test | Maintain layered `WASI 0.3` and optional microVM fallback. |
| **Mirror watcher falls out of sync** | Medium | Medium | Agents read stale symbol graphs | File hash mismatch | Trigger atomic `srx-index` incremental re-index. |
| **External CLI breaks beta wrapper** | Medium | High | Pipeline stalls at `build` or `test` | Exit status / schema check | Native `srx-agent` loop removes CLI wrapper churn. |
| **WebView IPC memory leak on long runs** | Low | Medium | High desktop RSS usage | Memory watchdog | Pure-Rust `gpui` UI eliminates WebView process overhead. |
| **License contamination from `AGPL-3.0`** | Critical | Low | Legal violation inside `MIT` core | License scanner gate | Strict clean-room study only; zero copied files. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS 13+ engineers and security-minded leads who coordinate parallel `Claude Code`, `Cursor`, and `Codex` sessions on monorepos and want OS isolation. |
| **Positioning & Messaging** | Positions `Fletch` (`fwdai/fletch`, `AGPL-3.0`, `v0.8.35`) as a native macOS agentic IDE pairing Seatbelt or Linux microVMs with a live `codegraph` `MCP` server. |
| **Distribution & Acquisition Channels** | Distributes directly through GitHub releases (`40` stars, pushed `2026-12-16`) as a public beta Tauri desktop application for Apple silicon and macOS 13+. |
| **Pricing, Packaging & Monetization** | Ships as `$0` public beta `AGPL-3.0` software with zero API markup; future commercial licensing or paid team plans remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve beta download: open a repo on macOS, spawn shared-object clones, build the mirror `codegraph`, and step CLIs through `plan`, `build`, `review`, and `test`. |
| **Ecosystem, Partnerships & Moats** | Ties into external `Claude Code`, `Cursor`, and `Codex` CLIs plus vendored `codegraph` `MCP`; macOS-only packaging limits cross-OS team adoption. |
| **Retention, Expansion & Risks** | `AGPL-3.0` blocks commercial or `MIT` embedding, macOS-only exclusivity locks out Linux/Windows/SSH devs, and mirror-clone IO churn plus WebView RSS degrade scale. |

### Sharbh Counter-GTM Playbook

* **Cross-platform and license displacement wedge:** Displace `Fletch` among teams blocked by `AGPL-3.0` copyleft compliance, macOS 13+ lock-in, absent SSH TUI/Linux/Windows builds, and duplicate mirror-clone metadata churn.
* **Zero-mirror CoW and `SCIP` migration:** Replace shared-object plus mirror clones with APFS/Btrfs/ZFS CoW worktrees (`srx-vcs`) and incremental `SCIP` + Tree-sitter `srx-index` queries. Run native `srx-agent` and blind `srx-oracle` inside `Seatbelt`/`Landlock`/`seccompiler`/`WASI 0.3` plus `Cedar` (`ADR-0001`, `ADR-0008`).
* **Pure-Rust six-surface counter-messaging:** Deliver WebView-free `gpui` / `Ratatui` UIs across CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV under `MIT`. Record `DSSE` proofs in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes Fletch Effective Today

* Seals parallel agents under macOS Seatbelt or Linux microVMs instead of raw host execution.
* Gives isolated clones one live symbol and call-graph `MCP` server to replace blind grep scans.
* Reduces per-agent disk overhead through shared Git object stores.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Permissive `MIT` cross-platform stack:** Runs on macOS, Linux, Windows, Web, Mobile, Tablet, and TV with zero macOS-only locks (`ADR-0001`).
* **Native `SCIP` and Tree-sitter graph (`srx-index`):** Shares incremental call-graph queries without maintaining a throwaway mirror clone.
* **CoW worktrees and native harness:** Pairs APFS/Btrfs/ZFS CoW worktrees (`srx-vcs`) with `Seatbelt`, `Landlock`, `seccompiler`, `WASI 0.3`, `Cedar`, and first-party `srx-agent` (`ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing incompatible with Sharbh `Apache-2.0` core crates.
* macOS-only desktop exclusivity omitting Linux, Windows, TUI, Web, Mobile, Tablet, and TV.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Fletch.

---

## Primary Sources

* [fwdai/fletch GitHub repository](https://github.com/fwdai/fletch)
* [Fletch Releases (`v0.8.35`)](https://github.com/fwdai/fletch/releases)
* [Model Context Protocol Specification](https://modelcontextprotocol.io/)

---

## Cross-References

* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [MCP Dossier](../mcp/README.md)
* [LSIF and Stack Graphs Dossier](../lsif-stack-graphs/README.md)
* [SCIP Dossier](../scip/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
