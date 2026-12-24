# Helix

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [helix-editor/helix](https://github.com/helix-editor/helix)
* **Access & License:** Open-source, **MPL-2.0** (weak file-level copyleft)
* **Language / Stack:** **Rust** TUI (`helix-core`, `helix-view`, `helix-term`, `helix-lsp`), Tree-sitter, optional Steel Scheme plugin branch (`steel-event-system`, PR `#8675`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Helix** (`helix-editor/helix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helix-editor/helix` | SPDX `MPL-2.0` | release `25.07.1` | stars `47,356` | pushed `2026-11-30` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches terminal sessions directly against files, paths, and health checks (`hx --health`). |
| **TUI** | Full | Primary surface: modal selection-first editor with built-in pickers, LSP popups, and Tree-sitter highlights. |
| **Desktop GUI** | None | No official native GPU desktop frontend ships inside `helix-editor/helix`. |
| **IDE** | Partial | Delivers IDE-grade LSP, DAP (experimental), and Tree-sitter ergonomics inside a terminal. |
| **Web** | None | No browser runtime ships. |
| **Mobile** | None | Terminal emulator access only (for example Termux). |
| **Tablet** | None | Terminal emulator access only. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`hx --health` diagnostics:** Reports active LSP servers, formatters, DAP adapters, and compiled Tree-sitter grammar availability per language.
* **Experimental Steel Scheme branch (`steel-event-system`):** Long-running PR `#8675` embeds the `MIT OR Apache-2.0` Steel Scheme interpreter; users build forks from source or use rolling packages (`helix-steel-git`, `steelix`).
* **Custom `languages.toml` overrides:** Configures multiple concurrent LSP servers, auto-format commands, and grammar pins without writing Lua or Vimscript.
* **Stable release gap:** Official release `25.07.1` omits a built-in runtime plugin system; `.scm` plugins (`oil.hx`, `vim.hx`) remain branch-dependent.

---

## Core Concepts and Technical Mechanisms

* **Clean workspace crate split:** Separates buffer and transaction math (`helix-core`), viewport/document state (`helix-view`), LSP plumbing (`helix-lsp`), and terminal rendering (`helix-term`).
* **Rope buffer + multi-selection transactions:** Applies every edit as an atomic `Transaction` mapping `ChangeSet` operations across arbitrary simultaneous cursors while keeping undo history consistent.
* **Selection-first modal grammar:** Follows Kakoune ordering (select noun first, then apply verb) so visual feedback precedes destructive edits.
* **Batteries-included Tree-sitter and LSP:** Ships syntax highlighting, structural text objects, indentation, diagnostics, hover, and completion out of the box.
* **Steel Scheme embedding (experimental):** Bridges synchronous bytecode-evaluated Scheme plugins onto editor events via an external branch (`PR #8675`).
* **Tree-house syntax upgrade (`25.07.1`):** Replaced the prior Tree-sitter binding layer with **Tree-house** while keeping structural text objects and incremental highlighting.
* **Built-in File Explorer and swatches:** Added the hierarchical `<space> e` File Explorer picker alongside recursive `<space> f` fuzzy search and LSP `textDocument/documentColor` swatches.
* **Direct shell pipe shorthands:** Introduced `:!` command execution and `:|` selection piping directly inside `helix-term` without plugins.
* **Multi-LSP declarative config:** Configures concurrent language servers, formatters, and grammar pins inside `~/.config/helix/config.toml` and `.helix/languages.toml`.
* **Built-in health diagnostics (`hx --health`):** Inspects active LSP servers, formatters, DAP adapters, and compiled syntax grammars per language from one CLI flag.

```mermaid
flowchart LR
    Key["Terminal Input (crossterm)"] --> Term["helix-term (Event Loop)"]
    Term --> View["helix-view (Selections / Viewports)"]
    View --> Core["helix-core (Ropey + ChangeSet)"]
    View --> Ts["Tree-sitter AST Queries"]
    View --> Lsp["helix-lsp (Async Client)"]
    Term -. "PR #8675 fork only" .-> Steel["Steel Scheme Engine"]
```

---

## Release Notes and Feature Evolution

* **`25.07.1` (`pushed 2026-11-30`, `47,333` stars, `MPL-2.0`):** Replaced the Tree-sitter layer with **Tree-house**, added the hierarchical File Explorer picker (`<space> e`), added LSP `textDocument/documentColor` inline swatches, and introduced `:!` / `:|` command shorthands.
* **Plugin branch status:** Steel Scheme runtime extensibility remains unmerged on PR `#8675` (`helix-steel-git`, `steelix`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **User config** | `~/.config/helix/config.toml` (`%APPDATA%\helix\config.toml`) | Editor UI, theme, and modal `[keys.normal]` / `[keys.normal.space]` tables | `.srx/config.toml` key maps |
| **Language & LSP config** | `languages.toml`, `.helix/languages.toml` | `[language-server.*]` and `[[language]]` multi-LSP overrides | `srx-index` LSP registry |
| **Health check** | `hx --health` | Lists active LSPs, formatters, DAP adapters, and grammars | `srx doctor` |
| **Pickers** | `<space> f`, `<space> e` | Recursive fuzzy file picker vs. hierarchical File Explorer | `Mod+P` / tree drawer |
| **Command shorthands** | `:!`, `:|` | Runs shell command or pipes active selection | `srx-editor` pipe action |

---

## Developer Workflow Analysis

1. **Environment check:** Developer runs `hx --health` and pins per-project language servers inside `.helix/languages.toml`.
2. **File navigation:** Developer jumps directly with `<space> f` or browses directory structure using `<space> e`.
3. **Selection-first editing:** Developer selects AST nouns or multi-cursor ranges first, then applies atomic `Transaction` / `ChangeSet` verbs.
4. **Shell piping and LSP check:** Developer transforms selections via `:|` and reads inline LSP diagnostics and `documentColor` swatches in place.

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `47,333` GitHub stars (`helix-editor/helix`, release `25.07.1`, pushed `2026-11-30`).
* **Keystroke latency vs. `srx-editor`:** Comparative p99 input-to-frame measurements on 50 MB source files remain `Unmeasured` inside Sharbh harnesses; Sharbh targets `<16 ms` end-to-end keystroke latency.
* **Idle memory footprint:** Baseline RSS with multiple Tree-sitter grammars and LSP servers remains `Unmeasured` in standardized comparisons.

---

## Security Posture, CVEs, and User Pain Points

* **No major CVEs verified in core editor:** No critical published CVEs are recorded in this dossier; LSP servers spawned from untrusted repos carry subprocess trust risks.
* **`MPL-2.0` file-level copyleft:** Modifying copied Helix files forces `MPL-2.0` license propagation, which conflicts with Sharbh's strict `MIT` core and permissive dependency allowlist.
* **Unmerged plugin ecosystem:** Years of waiting on PR `#8675` leaves stable users without official runtime extensibility or stable plugin API guarantees.
* **Async threading friction in Steel:** Bridging a synchronous Scheme interpreter against async Rust background tasks limits heavy concurrent plugins.
* **Sparse plugin documentation:** Writing non-trivial `.scm` plugins requires inspecting upstream PR diffs rather than finalized API references.

---

## Architectural Trade-offs and Limitations

* **TUI-only scope:** Lacks a GPU canvas for side-by-side DAG graphs, live browser previews, voice controls, and rich multimedia diff reviews.
* **Single-language extension bet:** Scheme narrows contributor adoption compared to multi-language `WASI 0.3` components, `MCP` tools, and `SKILL.md` packs.
* **No agent control plane:** Ships without isolated CoW worktrees, OS sandboxing, `Cedar` authorization, `VerificationEnvelope` holdouts, or daemon/PTY handover.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean Rust workspace (`helix-core`, `helix-view`, `helix-lsp`, `helix-term`) with `47,333` stars (`25.07.1`). | `MPL-2.0` file-level copyleft blocks copying or modifying Helix files inside `MIT` Sharbh core. |
| Atomic multi-selection `Transaction`/`ChangeSet` editing atop a rope buffer and selection-first grammar. | Official `25.07.1` omits a stable runtime plugin system (Steel Scheme remains unmerged on PR `#8675`). |
| Batteries-included Tree-house, multi-LSP, `documentColor` swatches, `<space> e` Explorer, and `hx --health`. | TUI-only scope lacks GPU canvas for DAG graphs, browser previews, voice, and visual diff reviews. |
| Zero-config declarative `config.toml` and `languages.toml` with `:!` / `:|` shell shorthands. | Single-language Scheme bet narrows contributor pool vs. multi-language `WASI 0.3` / `MCP`. |

| Opportunities | Threats |
| :--- | :--- |
| Clean-room implement atomic multi-selection transactions atop `MIT` `ropey` and `tree-sitter` in `srx-editor`. | `MPL-2.0` propagation accidentally contaminates permissive workspaces if code is copied verbatim. |
| Embed one `srx-editor` core in-process across both Ratatui SSH TUI and GPU desktop (`srx-ui`). | Years of waiting on PR `#8675` push power users toward extensible rivals (`neovim`, `zed`, Sharbh). |
| Replace Scheme fork limits with capability-bounded `WASI 0.3`, `MCP`, `ACP`, `SKILL.md`, and `psychoscript` PTC. | Async threading friction inside synchronous Scheme hurts heavy concurrent extensions. |
| Ship full agentic control planes (CoW worktrees, `Cedar`, `srx-oracle`, `srx-pty`) missing in Helix. | Sparse `.scm` plugin documentation forces authors to read raw PR diffs. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Clean-room recreate Helix's selection-first UX and atomic `Transaction`/`ChangeSet` model inside `MIT` `srx-editor` across TUI and GPU desktop.
* **WO (Weaknesses + Opportunities):** Eliminate `MPL-2.0` restrictions and unmerged plugin wait times with `MIT` `ropey` and `WASI 0.3` (`srx-wasm`) multi-language plugins.
* **ST (Strengths + Threats):** Keep declarative `languages.toml`-style simplicity (`srx doctor`) while adding visual DAG, preview, and voice canvases.
* **WT (Weaknesses + Threats):** Never copy `MPL-2.0` Helix source files into `MIT` crates or embed an un-attenuated synchronous Scheme fork.

## Competitive Positioning and TCO

| Dimension | Helix (`25.07.1`) | Direct Rivals (`neovim` / `zed`) | Sharbh (`srx-editor` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MPL-2.0` open-source TUI; \$0 license with minimal config upkeep. | `neovim`: `Apache-2.0`. `zed`: `GPL-3.0`/`AGPL-3.0` core. | `MIT` pure-Rust core; zero copyleft or plugin maintenance drag. |
| **Idle Footprint** | p99 latency on `50 MB` files & RSS remain `Unmeasured` in Sharbh. | `neovim`: `<20 ms` clean SSH launch. `zed`: GPU desktop. | `<16 ms` keystroke budget + `<50 MB` idle `srxd` across TUI/GUI. |
| **Offline / Air-Gap** | 100% offline local and SSH modal editing. | Both operate offline locally. | 100% offline editing plus local `srx-llm` and `srx-index`. |
| **Extensibility** | Experimental Steel Scheme fork (`PR #8675`); none in `25.07.1`. | `neovim`: `LuaJIT`. `zed`: WASM extensions. | `WASI 0.3` (`srx-wasm`), `MCP`, `ACP`, `SKILL.md`, `psychoscript`. |
| **Governance / License** | `MPL-2.0` (`helix-editor/helix`, `47,333` stars). | `neovim`: `Apache-2.0`. `zed`: copyleft. | `MIT` core repo with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Zero-Config Rust User** | Open code immediately with LSP, syntax objects, and multi-cursor editing over SSH. | Lacks official stable plugins, visual diff review, and agent worktrees. | Low: declarative TOML keymaps and LSP configs port cleanly. | Batteries-included `MIT` `srx-editor` with built-in ADE workflows. |
| **Extension Developer** | Build async, multi-language editor plugins against a stable documented API. | Steel Scheme PR `#8675` stays unmerged and relies on Scheme only. | Low: zero production plugin ecosystem lock-in on stable `25.07.1`. | Documented `WASI 0.3` `srx:plugin` WIT + `MCP` + `SKILL.md`. |
| **GPU-Desktop + SSH User** | Switch directly between remote SSH TUI and local GPU desktop with identical undo/keys. | TUI-only scope omits visual DAGs, browser previews, and voice UI. | Low: selection-first muscle memory transfers cleanly. | Single in-process `srx-editor` embedded in both `srx-tui` and `srx-ui`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Helix | Current Mitigation (`25.07.1`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted `.helix/languages.toml` configures rogue LSP binary path. | Explicit project config file; no repo trust gate documented. | Fail-closed repo trust gate before spawning project-configured LSPs. |
| **Tampering** | Piped `:!` / `:|` shell command or malicious LSP mutates files unexpectedly. | Interactive user command invocation inside terminal session. | Route command/pipe actions inside `Cedar` + `Tier2OsSandbox` when agent-driven. |
| **Repudiation** | Shell pipe transforms or LSP edits leave minimal cross-tool audit trail. | Local buffer undo tree inside editor session only. | Hash-chained `srx-audit` WAL binding edits, LSP actions, and `ChangeId`s. |
| **Information Disclosure** | Spawned project LSP server reads host secrets or sends telemetry externally. | Subprocess runs with user environment and permissions. | Strip ambient host secrets and confine untrusted LSPs inside `srx-sandbox`. |
| **Denial of Service** | Heavy synchronous Steel plugin (`PR #8675`) blocks async Rust event loop. | Official `25.07.1` ships without runtime plugin execution. | Isolate `srx-wasm` plugins out of process with `fuel` and memory limits. |
| **Elevation of Privilege** | Untrusted repo LSP binary executes arbitrary commands as local user. | Inherits user UID when spawned by `helix-lsp`. | Mandatory repo trust prompt + `Tier2OsSandbox` around untrusted LSPs. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`MPL-2.0` Helix code copied into `MIT` crate** | Critical | Low | License contamination blocking `MIT` core distribution. | `cargo-deny` / legal provenance audit failure. | Replace with clean-room `MIT` `ropey` implementation immediately. |
| **Untrusted `.helix/languages.toml` runs rogue LSP** | Critical | Medium | Arbitrary host execution when opening cloned repo. | Repo trust prompt / `Cedar` spawn policy check. | Fail closed until user approves repo-local LSP executables. |
| **Unmerged plugin branch breaks on release bump** | Medium | High | Users on `helix-steel-git` / `steelix` lose plugins/build. | Fork rebase conflict or `.scm` API breakage. | Provide stable versioned `WASI 0.3` `srx-wasm` plugin ABI. |
| **Sync Scheme plugin stalls async background task** | Medium | Medium | Sluggish UI or dropped LSP responses in forked builds. | Event-loop latency spike above `16 ms`. | Run plugins asynchronously out of process with preemption. |
| **TUI-only UX blocks visual DAG/preview review** | Low | High | Developers switch constantly to browser/desktop tools. | Manual context-switch friction across windows. | Embed identical `srx-editor` inside both `srx-tui` and `srx-ui`. |
| **Large `50 MB` file degrades multi-cursor editing** | Medium | Medium | Slow frame updates under massive AST highlights. | Input-to-frame p99 exceeds `16 ms` budget. | Apply range-bounded queries and file-size fallbacks in `srx-editor`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first systems programmers and SSH modal editor users who want zero-config Tree-sitter and multi-LSP ergonomics without Lua or Vimscript plugins. |
| **Positioning & Messaging** | Presents `Helix` (`25.07.1`) as a batteries-included Rust selection-first modal editor that pairs Kakoune nouns-before-verbs grammar with Tree-house and LSP support. |
| **Distribution & Acquisition Channels** | High-organic GitHub adoption (`helix-editor/helix`, `47,356` stars), OS package managers, `hx --health` diagnostics, and community Steel Scheme forks (`helix-steel-git`, `steelix`). |
| **Pricing, Packaging & Monetization** | Pure open-source `MPL-2.0` (`$0`) editor distributed freely. Commercial offerings, sponsorships, and revenue figures are `Undisclosed` (`None`). |
| **Sales Motion & Adoption Loop** | Zero-plugin installation and clean `~/.config/helix/config.toml` and `.helix/languages.toml` setup turn Neovim and Vim switchers into organic advocates. |
| **Ecosystem, Partnerships & Moats** | Clean `helix-core`/`helix-view`/`helix-lsp`/`helix-term` architecture and `47,356`-star modal muscle memory build deep community loyalty. |
| **Retention, Expansion & Risks** | Selection-first keys anchor retention. Yet `MPL-2.0` file copyleft, the long PR `#8675` plugin delay, and TUI-only limits without GPU DAGs or worktrees cause friction. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target Helix power users blocked by the unmerged Steel Scheme PR `#8675`, absent GPU desktop/browser/mobile canvases, or lack of CoW worktrees and `Cedar` sandboxes.
* **Migration & proof-of-value motion:** Preserve selection-first keys and TOML maps inside clean-room `MIT` `srx-editor` (`ropey` + `tree-sitter`, `FF-EDT-001`). Embed it identically across `srx-tui` and `srx-ui` (`gpui`) with `WASI 0.3` (`srx-wasm`), `MCP`, `ACP`, `srx-index`, and `srx-sandbox` (`ADR-0001`–`ADR-0008`).
* **Counter-messaging:** Keep zero-config `srx doctor` speed without `MPL-2.0` copyleft spread or single-language Scheme forks. Add capability-bounded multi-language plugins and `<16 ms` keystroke budgets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reliable atomic multi-selection `Transaction` and `ChangeSet` editing atop a rope buffer.
* Zero-config Tree-sitter text objects and built-in LSP ergonomics inside a compact Rust binary.
* Clean separation between pure text/transaction logic and terminal UI rendering.

### How Sharbh Outperforms or Uses It

* **Pure `MIT` `ropey` core with zero `MPL-2.0` code:** Clean-room implements atomic multi-selection transactions inside `srx-editor` atop `MIT` `ropey` and `tree-sitter`, keeping every Sharbh core crate under `MIT` (`ADR-0001`, `ADR-0002`, `FF-EDT-001`).
* **One editor core across TUI and GPU desktop:** Both the Ratatui SSH/CLI client and the GPU desktop shell (`srx-ui`) embed `srx-editor` in-process, delivering unified undo, AST text objects, and split diffs without async RPC lag (`ADR-0003`).
* **Capability-bounded multi-language extensions:** Exposes `WASI 0.3` (`srx-wasm` with fuel and memory caps), `MCP`, `ACP`, `SKILL.md`, and sandboxed `psychoscript` PTC instead of an in-process Scheme fork (`ADR-0004`, `ADR-0005`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never copy or link `MPL-2.0` editor source files inside Sharbh's `Apache-2.0` core workspace.
* Never restrict core editing to TUI-only layouts without DAG, preview, and visual review canvases.
* Never rely on an unmerged single-language interpreter branch lacking capability attenuation.

---

## Primary Sources

* [helix-editor/helix Repository](https://github.com/helix-editor/helix)
* [Helix 25.07.1 Release Notes](https://github.com/helix-editor/helix/releases/tag/25.07.1)
* [Helix Steel Plugin Tracking PR #8675](https://github.com/helix-editor/helix/pull/8675)
* [mattwparas/steel Scheme Engine](https://github.com/mattwparas/steel)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
