# Cursor

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [cursor.com](https://cursor.com) (Anysphere; acquired Graphite Dec 2025 and Continue Dev June 2026)
* **Access & License:** **Proprietary / Closed-Source** (commercial subscription tiers; cloud indexing, inference, and background agents)
* **Language / Stack:** TypeScript, **Electron** (Chromium + Node.js) fork of `Code - OSS`; proprietary cloud inference, Merkle SHA-256 index, and cloud sandboxes
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active (acquired Graphite Dec 2025)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `agent` / `cursor-agent` CLI with Ink TUI, headless CI mode, and service accounts. |
| **TUI** | Partial | Ink-based interactive terminal mode inside `cursor-agent`. |
| **Desktop GUI** | Native (Electron) | macOS, Linux, and Windows `Code - OSS` fork with Chromium + Node.js footprint. |
| **IDE** | Full | Primary full IDE surface with VS Code extension compatibility, Tab prediction, and Composer/Agent. |
| **Web** | Companion | Cloud / Background Agents run remote sandboxes and open PRs independently of desktop. |
| **Mobile** | None | No full native mobile IDE. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config override:** `CURSOR_CONFIG_DIR` isolates `cursor-agent` profiles; loads `.cursor/agents/` and reads `.claude/agents` and `.codex/agents` for subagent compatibility.
* **Lifecycle hooks:** Exposes `stop`, `beforeSubmitPrompt`, `PreToolUse`, and `PostToolUse` hooks.
* **Cursor Blame:** Tracks line-level edit attribution across human edits, Tab completions, and model/agent turns.
* **Debug Mode & Visual Editor:** Inserts automated runtime log instrumentation to test competing root-cause hypotheses; Browser Visual Editor writes live flexbox/typography/color edits back to source files.

---

## Core Concepts and Technical Mechanisms

* **Three-tier latency architecture:** Splits AI assistance into **Tab next-edit prediction** (`<300 ms`), **inline edits** (`2–5 s`), and asynchronous **Agent / Composer** loops executing multi-file patches and shell commands.
* **Merkle-tree SHA-256 incremental indexing:** Builds a recursive SHA-256 Merkle tree over files and folders. Sync compares root hashes first, skipping identical subtrees to cut upload/embedding work dramatically. New teammates reuse existing peer indexes (~92% structural overlap across enterprise clones), slashing first-query time from hours to seconds.
* **`Priompt`-style priority context packing:** Allocates fixed token budgets declaratively so high-priority slices (cursor selection, active diagnostics, recent edits) survive truncation ahead of older history.
* **Speculative intent prediction + RL filter:** Pre-computes next likely edits in the background and gates Tab ghost-text display with an acceptance filter to cut noisy suggestions.
* **Built-in subagents (`Explore`, `Bash`, `Browser`):** Delegates search, shell verification, and live DOM inspection to scoped sub-loops.
* **Graphite acquisition (Dec 2025):** Added stacked pull requests, merge queues, and AI PR review (*Diamond*) to address review bottlenecks created by faster AI code generation.
* **Model and marketplace configuration:** Supports `.cursor/mcp.json` (project) and `~/.cursor/mcp.json` (global), `CURSOR_CONFIG_DIR`, `Team MCPs`, `/add-plugin`, `Cursor Origin`, and `Service Accounts` for shared Cloud Agent follow-ups.
* **Safety and review tooling:** Pairs `Bugbot` (`~90 s` PR review, `/review`, `Fix in Cursor`), `Cursor Blame` line attribution, `Debug Mode` log instrumentation, and lifecycle hooks (`stop`, `beforeSubmitPrompt`, `PreToolUse`, `PostToolUse`).
* **Runtime surfaces and limits:** Ships Electron `Code - OSS` desktop, `cursor-agent` Ink TUI, Cloud Agent VMs, iOS Beta, and `Canvases`, while docs advise capping active MCP tools near `~40` tools to limit context bloat.

```mermaid
flowchart LR
    Editor["Cursor Electron IDE (Code - OSS)"] --> Tab["Tier 1: Tab Prediction (sub-300 ms)"]
    Editor --> Inline["Tier 2: Inline Edits (2-5 s)"]
    Editor --> Agent["Tier 3: Agent / Composer + Subagents"]
    Editor --> Merkle["SHA-256 Merkle Tree Client"]
    Merkle --> Cloud["Proprietary Cloud Index + Team Reuse"]
    Agent --> Mcp["MCP + Dotfiles (~/.cursor/mcp.json)"]
    Agent --> Bg["Background Cloud Sandboxes / Graphite PRs"]
```

---

## Release Notes and Feature Evolution

* **Cursor `3.5` and 2026 Platform Releases:** Shipped isolated **Cloud Agents** running inside cloud VMs with full terminal and browser access while the user's laptop sleeps, **Cursor Origin** native workspace/repository handling, and the **App Marketplace** (Vercel, Cloudflare, Netlify, Socket, Semgrep, Linear).
* **Mobile & Voice (2026):** Released **Cursor Mobile (iOS Beta)** for spinning up, monitoring, and steering Cloud Agents, plus conversational **Voice Chat with Agents** across the Agents Window, IDE, web, and mobile.
* **Agentic Depth (2026):** Added async coordination-tree **Subagents**, **Bugbot** PR review (`~3x` faster, `~90 s` review latency, local `/review`, one-click `Fix in Cursor`), interactive side-panel **Canvases** (tables, diagrams, charts, diffs), and **Design Mode** with multi-select DOM picking, drawing, and voice overlays.
* **Enterprise Distribution (2026):** Added **Team Marketplaces**, **Team MCPs** pushed from admin dashboards, **Cursor Plugins** (`/add-plugin` bundling skills, subagents, MCP, hooks, and rules), and **Service Accounts** for shared team follow-ups.

---

## Application Settings, Keybindings, and Configuration Schema

* **Dual MCP config scopes:** `.cursor/mcp.json` (repository-scoped) and `~/.cursor/mcp.json` (user global). Cursor docs recommend capping active MCP tools near `~40` tools to preserve context token budgets.
* **Profile and subagent paths:** `CURSOR_CONFIG_DIR` overrides config location; loads `.cursor/agents/` and reads `.claude/agents` and `.codex/agents` for subagent compatibility.
* **Remote Control (`Desktop Settings -> Remote Control`):** `Keep this computer awake` prevents host sleep while handling remote mobile/web commands (requires plugged-in power and open lid). Org admins gate remote control under `Org Settings -> Security and identity`.
* **Sandbox network controls:** Enterprise admins define explicit domain allowlists and denylists reachable from agent sandboxes.
* **Team Follow-ups & Service Accounts:** Cloud Agent settings isolate shared collaborative runs under service accounts without exposing personal local secrets or dotfiles.
* **Slash commands & hooks:** `/review`, `/add-plugin`, plus lifecycle hooks `stop`, `beforeSubmitPrompt`, `PreToolUse`, and `PostToolUse`.

---

## Developer Workflow Analysis

1. **Sub-second micro-edit loop:** Developer writes code using sub-`300 ms` Tab prediction and `2–5 s` inline edits packed via `Priompt` token budgets.
2. **Design-to-code loop:** Developer multi-selects DOM elements inside Design Mode, draws or dictates UI notes via Voice Chat, and applies targeted stylesheet patches.
3. **Async refactor loop:** Developer dispatches Composer/Agent which spawns async subagents (`Explore`, `Bash`, `Browser`) and renders progress inside interactive Canvases.
4. **Local and PR review loop:** Developer runs local `/review` via Bugbot (`~90 s`), clicks `Fix in Cursor` for flagged defects, and ships stacked PRs via Graphite integration.
5. **AFK continuation:** Developer shifts long tasks to Cloud Agent VMs, keeps the laptop awake via Remote Control settings or closes it, and steers runs from the iOS Beta app.

---

## Empirical Metrics and Benchmarks

* **Tab latency target:** Sub-`300 ms` next-edit prediction tier; inline edits target `2–5 s`.
* **Merkle peer-index overlap:** Cursor engineering documents `~92%` structural overlap across cloned enterprise repositories, cutting initial team indexing from hours to seconds.
* **Idle RSS and startup:** Exact idle RSS is `Unmeasured` inside Sharbh's harness (Electron + Chromium + Node extension host typically consumes several hundred MiB to >1 GiB vs. `<50 MB` `srxd`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Historically relied on interactive approval prompts inside user-privileged IDE hosts before adding stricter dotfile protection and sandbox modes. Cloud indexing uploads encrypted/chunked repository metadata to Anysphere servers.
* **Disclosed CVEs (2025–2026):**
  * **`CVE-2025-54135` (CurXecute, CVSS 8.6):** Indirect prompt injection (via Slack/web content ingested through MCP) tricked the agent into silently rewriting `~/.cursor/mcp.json` or workspace dotfiles without confirmation, achieving RCE.
  * **`CVE-2026-50548` and `CVE-2026-50549` (DuneSlide, CVSS 9.8):** Critical zero-click sandbox-escape RCE flaws exploiting working-directory path manipulation and symlinks to break out of IDE sandbox boundaries and run arbitrary OS commands.
* **Cloud privacy friction (pain point):** Enterprises with strict air-gap rules cannot adopt cloud Merkle indexing or Background Agents easily.
* **Ecosystem consolidation (pain point):** Acquiring Continue Dev (archived June 2026) and Graphite reduced independent OSS choices.
* **Electron rebase debt (pain point):** Forking `Code - OSS` carries Chromium/Node RAM overhead and continuous upstream rebase drag.

---

## Architectural Trade-offs and Limitations

* **Closed-source Electron monolith:** No auditable core crates, high idle RAM, and slow cold start relative to native Rust GPU editors.
* **Mandatory cloud coupling:** Core prediction, team Merkle indexing, and Background Agents depend on proprietary Anysphere servers rather than local-first `AirgapLocal` execution.
* **Unverifiable safety boundary:** Prompt injection into dotfile config (`CurXecute`) and symlink escapes (`DuneSlide`) showed why prompt-level checks fail without hard OS + `Cedar` boundaries.
* **No local blind oracle:** Self-checks run inside the writable agent workspace without isolated `srx-oracle` custody.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Category-defining three-tier latency UX (sub-`300 ms` Tab, `2-5 s` inline edit, async Composer/Agent); SHA-256 Merkle peer-index reuse (`~92%` overlap on enterprise clones); stacked PR review via Graphite acquisition; mature VS Code extension compatibility, Cloud Agents, `Bugbot`, `Design Mode`, and iOS Beta. |
| **Weaknesses** | Closed-source Electron/`Code - OSS` fork (`Unmeasured` high idle RAM and upstream rebase drag); mandatory Anysphere cloud coupling for Tab, Merkle index, and Background Agents; severe CVE history (`CVE-2025-54135` CurXecute, `CVE-2026-50548/50549` DuneSlide); no local blind holdout oracle; reduced OSS ecosystem choices after Continue Dev archival. |
| **Opportunities** | Enterprise expansion via Team Marketplaces, Team MCPs, Service Accounts, and Remote Control governance; growing market demand for review queues and design-to-code loops alongside generation. |
| **Threats** | Air-gapped enterprises migrating to local-first open stacks (Sharbh, OpenCode, Zed); model-provider vertical competition from Anthropic Claude Code and OpenAI Codex; ongoing Electron/Chromium attack surface and prompt-injection research targeting MCP configs. |

### Strategic Takeaways

* **SO:** Match Cursor's latency-tiered UX (sub-`300 ms` local FIM, AST inline edits, async worktree agents) and stacked diffs inside pure-Rust `srx-editor`, `srx-llm`, and `srx-vcs`.
* **WO:** Keep SHA-256 Merkle indexing 100% local in `srx-index.db` to win regulated teams barred from cloud code uploads.
* **ST:** Defend against `CurXecute`/`DuneSlide`-class attacks structurally using read-only config trust roots, symlink-safe OS confinement, and `Cedar` policies.
* **WT:** Stay `MIT` and model-vendor-neutral to avoid proprietary consolidation fatigue.

---

## Competitive Positioning and TCO

| Dimension | Cursor (Anysphere) | Direct Category Rivals (`Windsurf`, `Zed`, `VS Code Copilot`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Commercial subscription tiers (`Undisclosed` fixed price in repo) | Windsurf/Copilot commercial tiers (`Undisclosed`); Zed OSS + hosted AI | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Electron + Chromium + Node fork) | Windsurf Electron (`Unmeasured`); Zed `176 MiB` / `228 MiB` RSS | `<50 MB` `srxd` + `<=250 MiB` `srx-ui` target |
| **Offline / Air-Gap** | Limited; prediction, Merkle index, and Cloud Agents need cloud | Windsurf cloud-coupled; Zed local editor works offline | `AirgapLocal` default + local Merkle index |
| **Extensibility** | VS Code extensions, MCP (`~40` tool cap advice), `/add-plugin`, hooks | VS Code extensions or Zed WASM extensions | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Proprietary closed-source; Team MCPs & Service Accounts | Windsurf/Copilot proprietary; Zed `GPL`/`AGPL` components | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Full-Stack Product Engineer** | Move smoothly from Tab edits to DOM visual tweaks to PR review. | Electron memory growth and cloud dependency for fast predictions. | Tab habit, `.cursor/mcp.json`, Graphite stacked PRs, and VS Code extensions. | Sub-`300 ms` local FIM, `srx-design`, and native `ChangeId` stacked diffs. |
| **Regulated Enterprise Team** | Adopt AI coding without uploading source embeddings to external vendors. | Cloud Merkle indexing and `CurXecute`/`DuneSlide` CVEs raise audit risk. | Enterprise SSO/Service Accounts and Team Marketplace rollout. | `AirgapLocal` SQLite Merkle index, OS sandbox, and Z3-checked `Cedar`. |
| **AFK Cloud Agent User** | Dispatch background tasks before closing laptop and steer from mobile. | Requires Anysphere Cloud VMs or `Keep this computer awake` laptop mode. | Cloud Agent workflow integration and iOS Beta pairing. | Self-hostable `srx-relay` + `srx-mobile` + optional `srx-cluster` burst. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue remote-control client or spoofed MCP server impersonates team service. | Org admin gating (`Org Settings -> Security`); `Service Accounts` isolate shared runs. | Closed-source verification limits independent audit. |
| **Tampering** | Indirect prompt injection rewrites `~/.cursor/mcp.json` (`CVE-2025-54135` CurXecute). | Stricter dotfile protection and `PreToolUse` hooks added post-disclosure. | Prompt-driven tools remain high-value targets without kernel RO mounts. |
| **Repudiation** | Disputed AI vs human line authorship or silent background edit. | `Cursor Blame` attributes lines across human, Tab, and agent turns. | Proprietary server-side logs lack local cryptographic hash chain. |
| **Information Disclosure** | Repository chunks uploaded to cloud index or sandbox reaches forbidden domains. | Merkle tree hashes skip unchanged subtrees; enterprise domain allowlists/denylists. | Cloud-coupled indexing conflicts with strict air-gap mandates. |
| **Denial of Service** | Over `~40` MCP tools saturate context budget or Electron tabs bloat host RAM. | Docs recommend capping MCP tools near `~40`; Cloud VMs offload heavy runs. | Electron/`Code - OSS` baseline memory stays high on laptops. |
| **Elevation of Privilege** | Symlink/cwd manipulation breaks sandbox (`CVE-2026-50548/50549`, CVSS `9.8`). | Vendor security patches and sandbox network controls. | Shared-kernel escapes and lack of blind external oracle. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Indirect prompt injection edits dotfiles** | Critical | Medium | Host RCE and secret theft | Dotfile protection + `PreToolUse` hook | Revoke keys, restore dotfiles, apply vendor patch. |
| **Sandbox symlink escape (`DuneSlide`)** | Critical | Low | Full host OS compromise | Advisory / endpoint EDR | Upgrade IDE immediately and rotate credentials. |
| **Cloud index or API outage** | High | Low | Tab, Merkle search, Cloud Agents | Network timeout / status alert | Fall back to local editor editing without cloud AI. |
| **Context budget overflow (`>40` MCP tools)** | Medium | High | Degraded edit quality / retries | Token limit warning | Disable unused MCP servers manually. |
| **Upstream `Code - OSS` rebase conflict** | Medium | High | Release velocity / extension compat | Vendor CI rebase pipeline | Manual patch uplift by Anysphere engineering. |
| **Laptop sleep drops Remote Control** | Low | Medium | Mobile/web steering | Disconnected session indicator | Enable `Keep this computer awake` with plugged-in power. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack product engineers, fast-moving startups, and enterprises adopt AI-native editing, stacked PR reviews, and background cloud agents. Buyers span individual seats through org admins deploying Team Marketplaces and Service Accounts. |
| **Positioning & Messaging** | Cursor offers three-tier latency UX: sub-`300 ms` Tab, `2` to `5 s` inline edit, and async Agent. Messaging highlights `~92%` Merkle overlap and `~90 s` `Bugbot` reviews. |
| **Distribution & Acquisition Channels** | Distribution runs through `cursor.com`, Electron desktop downloads, `cursor-agent` CLI, iOS Beta, and the App Marketplace (Vercel, Cloudflare, Netlify, Socket, Semgrep, Linear). Acquisitions of Graphite (Dec 2025) and Continue Dev (June 2026) expand funnel reach. |
| **Pricing, Packaging & Monetization** | Cursor uses proprietary commercial subscription tiers covering cloud indexing, inference, and background Cloud Agents; exact fixed prices are `Undisclosed` in this dossier. Enterprise packaging adds Team MCPs, Service Accounts, and admin network controls. |
| **Sales Motion & Adoption Loop** | PLG converts VS Code users via extensions and Tab habits, then adds `/review`, Design Mode, Voice, and Cloud Agents. Enterprise tiers layer Team Marketplaces and admin security controls. |
| **Ecosystem, Partnerships & Moats** | Moats include proprietary cloud Merkle indexing, Graphite stacked PRs and *Diamond* review, `Cursor Blame` line attribution, and App Marketplace integrations. Continue Dev archival reduced independent OSS competition inside VS Code. |
| **Retention, Expansion & Risks** | Extension compatibility, Tab habits, and Team MCP rollouts lock in accounts. Risks include Electron/`Code - OSS` RAM overhead, air-gap rejection of cloud uploads, and critical CVEs (`CVE-2025-54135` CurXecute, `CVE-2026-50548` and `CVE-2026-50549` DuneSlide). |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target enterprises barred from cloud Merkle uploads or reacting to `CurXecute` and `DuneSlide` CVEs. Also reach former Continue Dev users facing proprietary consolidation.
* **Migration and proof-of-value:** Migrate `.cursor/mcp.json` and subagents into `srx-editor`, local SHA-256 `srx-index.db`, and sub-`300 ms` `srx-llm` FIM. Add `srx-design`, `srx-vcs` stacked diffs, `Refinery`, and `srx-sandbox` (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0006`, `FF-014`).
* **Counter-messaging:** Deliver tiered-latency UX and stacked diffs under `MIT` with default `AirgapLocal` indexing, read-only config trust roots, symlink-safe `Cedar` isolation, and zero Electron rebase tax.

---

## How Sharbh Surpasses or Uses This

### What Makes Cursor Effective Today

* Latency-tiered assistance (sub-300 ms Tab, fast inline edits, async multi-file agent) aligns naturally with developer attention.
* Merkle-tree SHA-256 hashing with incremental subtree sync eliminates wasteful full-repo re-indexing.
* Graphite stacked diffs recognize that review queues — not raw typing — become the primary bottleneck.

### How Sharbh Outperforms or Uses It

* **Pure-Rust tiered-latency ADE (`srx-editor` + `srx-llm`):** Delivers sub-300 ms local FIM/next-edit routing (`Apache-2.0` Mellum or local weights), AST-aware inline edits (`ast-grep-core`), and async CoW worktree agents with zero Electron/Chromium tax (`<50 MB` idle `srxd`) (`ADR-0001`, `ADR-0002`, `FF-014`).
* **Local-only SHA-256 Merkle indexer (`srx-index`):** Builds Merkle subtree hashes locally into SQLite (`srx-index.db` FTS5 + vec + `SCIP` + PageRank repo-map) — zero third-party cloud uploads under default `AirgapLocal`.
* **Immutable dotfile & symlink defense (`srx-sandbox` + `srx-policy`):** Blocks `CurXecute`-class MCP config writes and `DuneSlide`-class symlink sandbox escapes at the OS kernel + `Cedar` boundary with mandatory signed receipts (`ADR-0003`, `ADR-0006`).
* **Native stacked diffs (`srx-vcs` + `Refinery`):** Brings `ChangeId` stacked review queues locally without SaaS lock-in. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary Electron/`Code - OSS` forks with multi-hundred-MB idle RAM.
* Uploading source chunks or embeddings to vendor cloud indexes by default.
* Writable dotfile configs (`mcp.json`) accessible to indirect prompt injections.

---

## Primary Sources

* [Cursor Official Site](https://cursor.com)
* [Cursor Blog — Secure Codebase Indexing (Merkle Trees)](https://cursor.com/blog/secure-codebase-indexing)
* [Cursor Blog — Graphite Acquisition](https://cursor.com/blog)
* [SecurityWeek — CurXecute (CVE-2025-54135) & DuneSlide (CVE-2026-50548/50549)](https://www.securityweek.com)

---

## Cross-References

* [Windsurf / Devin Desktop Dossier](../windsurf/README.md)
* [Zed Dossier](../zed/README.md)
* [Graphite Dossier](../graphite/README.md)
* [Continue Dossier](../continue/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
