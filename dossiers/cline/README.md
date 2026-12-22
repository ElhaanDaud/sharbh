# Cline

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [cline/cline](https://github.com/cline/cline) | [cline.bot](https://cline.bot)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** (`@cline/agents` Cline SDK, VS Code/JetBrains/Zed/Neovim hosts, standalone desktop app and CLI)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cline/cline` | SPDX `Apache-2.0` | release `v4.1.30` | stars `72,267` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Cline CLI powered by the modular `@cline/agents` SDK. |
| **TUI** | Partial | Terminal interaction through the Node/TS CLI surface. |
| **Desktop GUI** | Native/Webview | Standalone desktop app built over the shared Cline SDK. |
| **IDE** | Full | Extensions for VS Code (`saoudrizwan.claude-dev`), JetBrains, Cursor, Windsurf, Zed, and Neovim. |
| **Web** | None | No first-party hosted browser IDE. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rule files (`.clinerules`):** Loads project-level markdown instructions automatically into system prompts.
* **MCP config (`cline_mcp_settings.json`):** Registers stdio and remote MCP servers with per-tool auto-approve flags.
* **Legacy extension ID:** Preserves `saoudrizwan.claude-dev` from its original *Claude Dev* release for marketplace continuity.
* **Fork lineage:** Spawned *Roo Code* (archived May 2026) and *Kilo Code*.

---

## Core Concepts and Technical Mechanisms

* **Modular Cline SDK (`@cline/agents`):** Decoupled the core agent loop from the VS Code sidebar extension host so desktop, CLI, JetBrains, Zed, and Neovim share one runtime.
* **Plan vs. Act mode separation:** Splits reasoning into read-only *Plan* turns (AST inspection, codebase search, design strategy) and mutating *Act* turns (file writes, shell commands, MCP calls).
* **Shadow Git Checkpoints:** Maintains an isolated shadow Git repository separate from the user's real `.git/` history. Every tool execution commits a snapshot automatically, enabling zero-cost UI diffs and instant rollback without losing chat history.
* **Granular auto-approve matrix:** Separates approval toggles for reading project files, editing project files, running safe commands, invoking MCP tools, and unrestricted auto-run modes.
* **Prompt-cache optimization:** Recent `v4.1.x` releases truncate oversized tool outputs by default, bound media payloads, and batch outdated-read rewrites to preserve provider prefix caches.
* **Broad model adapter layer:** Supports Anthropic, OpenAI, DeepSeek reasoning streams, Gemini, Fireworks AI, xAI Grok, and local OpenAI-compatible endpoints.
* **Browser and AST tool primitives:** Bundles file search, symbol listing, diff editing, and browser preview actions inside the core tool registry.
* **Context rules and MCP config:** Loads `.clinerules`, global rules, `AGENTS.md`, and `.cursorrules` plus `cline_mcp_settings.json` with per-tool auto-approve flags.
* **IDE vs CLI safety asymmetry:** IDE auto-approve toggles (`Read`, `Edit`, `Execute Safe Commands`, `Execute All Commands`, `Browser`, `MCP`) default off, whereas standalone `cline` CLI auto-approves unless `--auto-approve false` is passed (`--yolo` / `-y` runs single-turn exit).
* **Ecosystem fork lineage:** Preserves legacy marketplace ID `saoudrizwan.claude-dev` and spawned *Roo Code* (archived May 2026) and *Kilo Code*.

```mermaid
flowchart LR
    Ide["VS Code / JetBrains / CLI / Desktop"] --> Sdk["Cline SDK (@cline/agents)"]
    Sdk --> Plan["Plan Mode (Read-Only)"]
    Sdk --> Act["Act Mode (Auto-Approve Matrix)"]
    Act --> Shadow["Shadow Git Checkpoints"]
    Act --> Mcp["MCP Servers (cline_mcp_settings.json)"]
    Act --> Shell["Host Terminal / Files"]
```

---

## Release Notes and Feature Evolution

* **`v4.1.30` (Dec 2026) and 2026 Multi-Surface Cycle:** Extracted the shared `@cline/agents` SDK across VS Code (`saoudrizwan.claude-dev`), JetBrains Early Access plugin, standalone Desktop app, and standalone CLI (`npm install -g cline`); shipped default tool-output truncation, bounded media payloads, and outdated-read batching to protect prompt caches, plus routine transitive dependency security patches.

---

## Application Settings, Keybindings, and Configuration Schema

* **Context rules:** Loads `.clinerules`, global rules, `AGENTS.md`, and `.cursorrules` across VS Code, JetBrains, and CLI.
* **MCP configuration:** `cline_mcp_settings.json` registers stdio/remote MCP servers with per-tool auto-approve flags.
* **Granular IDE auto-approve toggles:** Separates `Read` (workspace vs. all files), `Edit` (workspace vs. all files), `Execute Safe Commands`, `Execute All Commands`, `Browser`, and `MCP` tools; all default off in IDEs.
* **CLI inverted defaults:** Standalone `cline` CLI auto-approves tool calls by default; pass `--auto-approve false` to restore prompts, or `--yolo` / `-y` for single-turn unattended exit with subagent spawning restricted.
* **Checkpoints:** Enabled by default using a hidden shadow Git repo; toggle or clear in feature settings for very large repositories.

---

## Developer Workflow Analysis

1. **Strategy in `Plan Mode`:** Developer explores repository structure, reads ASTs, and agrees on a concrete plan without modifying files.
2. **Switch to `Act Mode`:** Developer toggles into `Act Mode` where IDE auto-approve rules pass safe reads/edits and pause on shell commands or MCP calls.
3. **Checkpoint safety net:** Every file edit or command saves an automatic shadow-Git snapshot so developers rewind code without losing chat history.
4. **Headless CLI automation:** CI runs `cline --yolo` (or `--auto-approve false` interactively) sharing the same `.clinerules` and SDK behavior.
5. **Cross-IDE continuity:** Teams reuse one rule set and MCP catalog across VS Code, JetBrains, and terminal sessions.

---

## Empirical Metrics and Benchmarks

* **Adoption scale:** `72,254` GitHub stars (`cline/cline`, `v4.1.30`, `2026-12-18`).
* **Runtime footprint:** Exact idle RSS for the VS Code extension host plus Node runtime and shadow-Git checkpoint latency are `Unmeasured` inside Sharbh's benchmark harness (expected multi-hundred-MB Node/Electron baseline compared to `<50 MB` `srxd`).
* **Checkpoint cost:** Shadow Git commits add per-step filesystem scanning overhead on large monorepos.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on interactive permission toggles and workspace trust rather than OS kernel confinement (`Landlock`, `bwrap`, `Seatbelt`, or microVMs). Approved commands and local MCP servers run with ambient host user privileges.
* **CVEs and advisories:** Ecosystem deep-link and MCP config registration flaws (`CVE-2026-41613`) prompted stricter validation on environment variables and automated tool install dialogs. Changelogs also ship routine transitive dependency patches (`@xmldom/xmldom`, `axios`, `basic-ftp`, `undici`).
* **Token burn on auto-read loops (pain point):** Large tool outputs and repeated full-file reads historically inflated token usage before `v4.1.x` introduced default truncation and prefix-cache batching.
* **Shadow-Git overhead (pain point):** Running snapshot commits after every tool call slows responsiveness on repositories with large untracked build artifacts.
* **No native worktree parallelism (pain point):** Single-session extension design lacks a multi-worktree Task DAG orchestrator or sequential merge queue.

---

## Architectural Trade-offs and Limitations

* **Node/TypeScript extension runtime:** Carries Electron/VS Code extension-host memory overhead and continuous npm supply-chain patching.
* **Prompt-level permission gates:** Interactive approval toggles cannot block confused-deputy or malicious-MCP escalations once approved.
* **Single-agent focus:** Lacks parallel CoW worktrees, single-lease SQLite claiming, `Refinery` merge queues, and blind `srx-oracle` verification.
* **Large-repo shadow-Git risk:** Full-directory Git snapshots degrade on monorepos without strict size caps and ignore guards.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` multi-surface SDK (`@cline/agents`) across VS Code, JetBrains, Cursor, Windsurf, Zed, Neovim, desktop, and CLI; `72,254` stars (`v4.1.30`, active Dec 2026); popular *Plan / Act* UX boundary; isolated shadow-Git checkpoints for one-click rewind; `v4.1.x` output truncation and read batching for prompt-cache efficiency. |
| **Weaknesses** | Heavy Node/TypeScript runtime (`Unmeasured` multi-hundred-MB RSS); UI-only permission toggles with zero OS kernel confinement; inverted CLI default (auto-approves tool calls unless `--auto-approve false`); `CVE-2026-41613` deep-link/MCP flaw and frequent transitive npm CVE patches (`@xmldom/xmldom`, `axios`, `basic-ftp`, `undici`); shadow-Git overhead on large monorepos; no multi-worktree DAG or `Refinery` merge queue. |
| **Opportunities** | Developers moving away from archived *Roo Code* and closed IDEs; clean-room adoption of *Plan / Act* UX, granular category toggles, and shadow-Git checkpoints inside pure-Rust `srx-agent` and `HolisticCheckpoint`. |
| **Threats** | High-frequency npm supply-chain churn raising enterprise audit fatigue; native multi-worktree ADEs (`Orca`, `Codex`, Sharbh) outpacing single-session IDE sidebar extensions. |

### Strategic Takeaways

* **SO:** Preserve Cline's intuitive *Plan / Act* split and per-category approval clarity inside `MIT` `srx-agent` and `srx-ui`.
* **WO:** Add parallel CoW worktrees, single-lease SQLite DAGs, `Refinery` queues, and blind `srx-oracle` verification above single-session editing.
* **ST:** Eliminate npm CVE churn and UI-only approval bypasses with pure-Rust workers, OS sandboxing (`srx-sandbox`), and Z3-checked `Cedar` rules.
* **WT:** Keep fail-closed defaults identically across *both* IDE and CLI surfaces (never invert CLI to auto-approve by default).

---

## Competitive Positioning and TCO

| Dimension | Cline (`cline/cline`) | Direct Category Rivals (`Cursor`, `OpenCode`, `Kilo Code`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `Apache-2.0` SDK/extension; BYOK API | OpenCode/Kilo OSS + BYOK; Cursor commercial (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Node/TS + VS Code extension host) | Cursor Electron (`Unmeasured`); OpenCode TS/Bun (`Unmeasured`) | `<50 MB` `srxd` + `<40 MB` `srx-agent` target |
| **Offline / Air-Gap** | Supports local OpenAI-compatible endpoints | OpenCode local; Cursor cloud-coupled | `AirgapLocal` default + local weights |
| **Extensibility** | `.clinerules`, `AGENTS.md`, `.cursorrules`, `MCP` | `SKILL.md`, `MCP`, `ACP`, hooks | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `Apache-2.0`; UI toggles (CLI auto-approve default) | OpenCode `MIT`; Cursor proprietary | `MIT` core + fail-closed `Cedar` across all surfaces |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-IDE Developer** | Reuse one rule set and MCP catalog across VS Code, JetBrains, and CLI. | Node/npm CVE churn and inverted CLI auto-approve default. | `.clinerules`, `cline_mcp_settings.json`, and *Plan / Act* habit. | Shared `AGENTS.md`, `MCP`, fail-closed CLI/GUI parity, zero Node host. |
| **Cautious Refactorer** | Plan edits read-only first, then execute with safe one-click rewind. | Shadow-Git commits slow large monorepos with untracked build artifacts. | Checkpoint rewind UX muscle memory. | Two-phase `HolisticCheckpoint` (code + chat + DB branch) with size caps. |
| **CI Pipeline Engineer** | Run headless single-turn automation via `cline --yolo`. | No OS sandbox or blind holdout oracle verifying generated patches. | CLI wrapper scripts and `.clinerules` prompts. | Sandboxed `srx` CLI + `srx-oracle` blind verification + `5` breakers. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious deep link or spoofed MCP registration (`CVE-2026-41613`). | Stricter env/dialog validation added post-disclosure. | Local MCP servers inherit ambient user trust once registered. |
| **Tampering** | Poisoned `.clinerules` or `.cursorrules` manipulates `Act Mode` writes. | Read-only `Plan Mode` separates analysis from edits; IDE toggles default off. | CLI defaults to auto-approve unless `--auto-approve false` is passed. |
| **Repudiation** | Unattended `cline --yolo` modifies workspace without signed receipt. | Shadow-Git commits capture file diffs per tool call. | No cryptographic hash-chained audit DB (`srx-audit.db`). |
| **Information Disclosure** | Auto-read loops or oversized outputs leak secrets into provider APIs. | `v4.1.x` default tool-output truncation and media caps. | No host credential-injecting proxy isolating keys from child env. |
| **Denial of Service** | Repeated full-file reads burn token budgets or shadow-Git stalls monorepo. | Outdated-read batching and toggleable shadow-Git checkpoints. | Large untracked build artifacts slow per-step snapshot commits. |
| **Elevation of Privilege** | Approved shell command or transitive npm CVE executes host code. | Per-category auto-approve matrix and routine npm patches. | Zero kernel sandbox (`Landlock`/`bwrap`/`Seatbelt`/microVM) around execution. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CLI accidental auto-approve** | High | Medium | Unreviewed workspace/shell mutations | User diff review after run | Rewind via shadow-Git or real Git reset. |
| **Shadow-Git slowdown on monorepo** | Medium | High | Per-step UI/CLI latency | Noticeable step pause | Disable checkpoints in settings manually. |
| **Transitive npm package CVE** | High | Medium | Extension host security | Advisory / `npm audit` | Upgrade to latest `v4.1.x` patch release. |
| **Deep-link / MCP config injection** | High | Low | Untrusted MCP server execution | Validation dialog (`CVE-2026-41613`) | Audit `cline_mcp_settings.json` and revoke keys. |
| **Token burn on large tool output** | Low | High | Elevated API bill | Context usage bar | Rely on `v4.1.x` truncation; start fresh task. |
| **Fork ecosystem fragmentation** | Low | Medium | Plugin/rule divergence (`Roo`/`Kilo`) | Upstream archival notices | Standardize on `AGENTS.md` and open `MCP`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-IDE developers, cautious refactorers, and CI pipeline engineers share one agent workflow across VS Code, JetBrains, Zed, Neovim, and CLI. Buyers are open-source and BYOK-friendly developers avoiding proprietary IDE lock-in. |
| **Positioning & Messaging** | Cline positions as an `Apache-2.0` multi-surface coding agent powered by the modular `@cline/agents` SDK. Messaging highlights *Plan* versus *Act* safety, isolated shadow-Git checkpoints, and broad provider support including local endpoints. |
| **Distribution & Acquisition Channels** | Distribution spans GitHub (`cline/cline`, `72,267` stars, `v4.1.30`), `cline.bot`, `npm install -g cline`, JetBrains Early Access, standalone desktop, and VS Code Marketplace (`saoudrizwan.claude-dev`). Fork lineage (*Roo Code*, archived May 2026; *Kilo Code*) widens awareness. |
| **Pricing, Packaging & Monetization** | Core SDK, extensions, and CLI are free under `Apache-2.0` via BYOK keys (Anthropic, OpenAI, DeepSeek, Gemini, Fireworks, Grok, local servers). Commercial revenue is `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Zero-friction bottom-up adoption starts with the VS Code extension and legacy `saoudrizwan.claude-dev` ID. Teams expand across JetBrains, Cursor, Windsurf, Zed, Neovim, and headless `cline --yolo` CI jobs using `.clinerules` and `cline_mcp_settings.json`. |
| **Ecosystem, Partnerships & Moats** | Moats are `72,267` GitHub stars, cross-IDE `@cline/agents` distribution, familiar *Plan / Act* UX, and `v4.1.x` prefix-cache optimizations (output truncation, read batching). Standard `AGENTS.md` and `.cursorrules` compatibility eases migration. |
| **Retention, Expansion & Risks** | Checkpoint rewind muscle memory and cross-IDE rule reuse drive retention. Risks include Node/npm supply-chain CVE churn (`@xmldom/xmldom`, `axios`, `basic-ftp`, `undici`), `CVE-2026-41613`, inverted CLI auto-approve defaults, and monorepo shadow-Git slowdowns. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Engage teams hit by npm CVE fatigue, accidental CLI auto-approve (`--yolo`), or shadow-Git monorepo pauses. Also reach users outgrowing single-session sidebar chat.
* **Migration and proof-of-value:** Reuse `.clinerules`, `AGENTS.md`, and `MCP` configs inside `srx-agent` (`<40 MB` idle RSS) and `HolisticCheckpoint`. Scale with `srx-vcs` CoW worktrees, `Refinery`, `srx-oracle`, and `srx-sandbox` (`ADR-0002`, `ADR-0007`).
* **Counter-messaging:** Keep Cline's *Plan / Act* clarity under `MIT` while eliminating Node/npm CVE churn and shipping uniform fail-closed `Cedar` kernel enforcement across both GUI and CLI.

---

## How Sharbh Surpasses or Uses This

### What Makes Cline Effective Today

* Popularized the *Plan / Act* UX boundary, transparent per-category auto-approve toggles, and isolated shadow-Git checkpoints for safe one-click rewind.
* Cleanly factored its core runtime into `@cline/agents` for cross-IDE reuse under permissive `Apache-2.0`.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-agent` + `HolisticCheckpoint`:** Replaces Node/TS `@cline/agents` with `<40 MB` idle RSS Rust workers, adding two-phase `HolisticCheckpoint` rollback spanning files, chat history, and DB branches (`ADR-0002`, `ADR-0007`).
* **Kernel-enforced `Cedar` policy:** Replaces UI-only auto-approve toggles with Z3-analyzable `Cedar` policies and OS isolation (`srx-sandbox`), keeping credentials inside the host egress proxy across file tools, MCP servers, and shell commands.
* **CoW worktrees & blind verification:** Scales from one IDE sidebar chat to parallel `APFS clonefile` / `FICLONE` worktrees (`srx-vcs`), sequential `Refinery` queues, and isolated `srx-oracle` tests. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Node/npm dependency surface requiring constant transitive CVE churn.
* UI-only permission prompts without kernel sandboxing around MCP servers and shells.
* Single-workspace shadow-Git snapshotting with no multi-agent DAG or merge queue.

---

## Primary Sources

* [Cline GitHub Repository](https://github.com/cline/cline)
* [Cline Official Documentation](https://docs.cline.bot)
* [Cline Releases and Changelog](https://github.com/cline/cline/releases)
* [CVE-2026-41613 Advisory Coverage](https://www.oasis.security)

---

## Cross-References

* [Roo Code Dossier](../roo-code/README.md)
* [Kilo Code Dossier](../kilo-code/README.md)
* [Cursor Dossier](../cursor/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
