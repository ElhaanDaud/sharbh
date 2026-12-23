# Agentastic.dev

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [agentastic.dev](https://www.agentastic.dev) | [agentasticai/homebrew-tap](https://github.com/agentasticai/homebrew-tap)
* **Access & License:** **Split / Proprietary Desktop & Cloud** *(macOS `Agentastic.dev` `0.24.0`, `dt.app` Web, iOS/Android Companion, and Agentastic Cloud are **Proprietary**; prebuilt `agentastic` `0.28.0` Rust CLI formula declares `Apache-2.0` in `agentasticai/homebrew-tap` without a public source repo; companion forks `SwiftTerm`, `CodeEditSourceEditor`, and `AboutWindow` under `agentasticai` are `MIT`)*
* **Language / Stack:** **Swift/SwiftUI** native macOS IDE (`Agentastic.dev` `0.24.0`, macOS `14.0+`) + prebuilt **Rust** CLI (`//core/agent` `0.28.0` + `agentastic-code-mode-host`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Agentastic.dev** (`agentastic.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary desktop; homebrew tap agentasticai/homebrew-tap)` | license `Proprietary / Apache-2.0 CLI` | release `app 0.24.0 / cli 0.28.0` | status `ACTIVE` | verified `2026-12-23` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `agentastic` (`0.28.0`, macOS/Linux/WSL `glibc 2.36+`, `~/.agentastic`) plus local IPC `dev task` CLI. |
| **TUI** | Partial | Interactive terminal coding agent (`agentastic`) and four integrated terminal backends inside the Mac app. |
| **Desktop GUI** | Full | Native Swift/SwiftUI macOS app (`Agentastic.dev` `0.24.0`, `356.2 MB`, macOS `14.0+` Sonoma, Apple Silicon + Intel, `15` languages). |
| **IDE** | Full | Built-in editor (`CodeEditSourceEditor` fork), LSP, Markdown preview, browser preview, unified/side-by-side diffs, and Kanban. |
| **Web** | Full | `dt.app` browser surface for Agentastic Cloud tasks, team views, PR tracking, and port sharing. |
| **Mobile** | Partial | Companion beta for iOS and Android connecting to the Mac or Cloud tasks. |
| **Tablet** | Partial | Accessible via `dt.app` web UI and mobile companion beta. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Four terminal backends:** Settings let users switch between `Ghostty` (Metal default), `SwiftTerm` (pure Swift), `WezTerm` (OpenGL + HarfBuzz ligatures), and `xterm.js` (WebGL WebView), plus `tmux` as native tabs.
* **Local IPC task CLI (`dev task`):** Supports `list`, `history`, `run`, `pause`, `resume`, `delete`, `create`, `update`, `memory.read` (`MEMORIES.md`), `memory.append`, and `trigger.event` with `external_event_id`.
* **Free `Particle-1` model chip:** Accessible as `agentastic:particle` or `agentastic:code-free` (`1M` context window, vision, `128k` output, `None`/`Low`/`High`/`Max` thinking levels, no daily cap including guests).
* **Conductor migration path:** Ships a dedicated `/docs/guides/migrate-from-conductor` guide importing local Conductor repos, workspaces, and lifecycle scripts.
* **Homebrew tap (`agentasticai/homebrew-tap`):** Distributes `Casks/dev.rb` (`0.24.0`, sha256 verified), `Formula/agentastic.rb` (`0.28.0`), and `Formula/agentastic-beta.rb` (`0.28.0`), explicitly noting `agentastic-code-mode-host` helper for Code Mode.

---

## Core Concepts and Technical Mechanisms

* **Core task loop:** Models work around `Repository -> Worktree -> Agent -> Terminal -> Diff -> Review -> Pull Request`, running real provider CLIs (`Claude Code`, `Codex`, `Gemini`, `Cursor`, `Agentastic`, and `50+` others).
* **Three isolation modes:** Supports `Worktree` (adjacent `<repo>-worktrees/` directories, optionally spanning multiple repos in one task), `Local`, and `Container` (Docker or Apple containers).
* **Side-by-side semantic diff viewer:** Aligns unchanged context across left/right panes continuously across all changed files with independent wrapping, line comments, and hand-off to Claude/Codex/CodeRabbit/Greptile review.
* **Multi-backend terminal host:** Embeds `Ghostty`, `SwiftTerm`, `WezTerm`, or `xterm.js` while exposing agent-aware terminals, chat-mode switching, and `tmux` tabs.
* **Hosted & BYO cloud sandboxes:** `Agentastic Cloud` (`Pro`/`Teams`) runs tasks from GitHub remotes with SSO, presence, private tasks, and scoped SSH; users can also wire Modal, Fly.io, Vercel Sandbox, Cloudflare, and CoreWeave with BYO API keys.
* **Why Sharbh supersedes Agentastic.dev:** Sharbh delivers the same zero-Electron multi-agent worktree IDE vision as a **cross-platform, fully open `MIT` pure-Rust** stack (`macOS`, `Linux`, `Windows`, `Web`, `CLI`, `TUI`) without proprietary desktop lock-in, macOS-only Swift constraints, or opaque prebuilt CLI binaries.

```mermaid
flowchart LR
    Repo["Git Repository"] --> Mode["Isolation (Worktree / Local / Container)"]
    Mode --> Term["4 Terminal Backends (Ghostty / SwiftTerm / WezTerm / xterm.js)"]
    Term --> Diff["Continuous Side-by-Side Diff + Line Comments"]
    Diff --> Ship["PR / Agentastic Cloud / dt.app / Companion"]
```

---

## Release Notes and Feature Evolution

* **`Agentastic.dev` `0.24.0` (`Casks/dev.rb`, `2026-12-22`, macOS `14.0+`):** `356.2 MB` DMG (`sha256` pinned in `agentasticai/homebrew-tap`), bundle ID `dev.agentastic.Agentastic`, `15`-language localization, Slack `@Agentastic`, `dev task` IPC CLI, and Conductor migration guide.
* **`agentastic` CLI `0.28.0` (`Formula/agentastic.rb` & `Formula/agentastic-beta.rb`):** Prebuilt Rust binary from `//core/agent` alongside `agentastic-code-mode-host`, declaring `Apache-2.0` on macOS, Linux, and WSL (`glibc 2.36+`).
* **`Particle-1` launch (`agentastic.dev` homepage):** Ships free unlimited `Particle-1` (`agentastic:particle` / `agentastic:code-free`) with `1M` context, vision, `128k` output, and four thinking tiers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Desktop storage & reset:** Stores macOS app settings under `~/Library/Application Support/Agentastic.dev/` (`Cmd+,` Settings sidebar: `General`, `Accounts`, `Sidebar`, `Agents`, `Tasks`, `Skills`, `Plugins`, `Code Review`, `Workspaces`, `Containers`, `Cloud`, `Terminal`, `Browser`, `Computer Use`, `Mobile App`, `Repomix`, `Text Editing`, `Fonts`, `Themes`, `Search`, `Source Control`, `Language Servers`, `Locations`).
* **Default worktree path:** Creates adjacent `<project>-worktrees/` directories (configurable in `Settings > Workspaces`).
* **CLI install path:** `curl -fsSL https://releases.agentastic.ai/agent/install.sh | sh` or Homebrew installs to `~/.agentastic` and verifies release checksums.
* **Key shortcuts:** `Cmd+N` (New Task), `Cmd+J` (toggle Terminal Utility Area), `Cmd+Shift+P` (Command Palette).

---

## Developer Workflow Analysis

1. **Choose smallest isolation boundary:** Select `Worktree` for parallel branches, `Container` (Docker/Apple containers) for untrusted dependencies, or `Cloud` for remote GitHub runs.
2. **Launch real agent CLIs or `agentastic`:** Run `Claude Code`, `Codex`, `Gemini`, or the built-in `agentastic` CLI (`Particle-1` or BYO provider keys).
3. **Review continuously across files:** Inspect unified or semantically paired side-by-side diffs, add line comments, and hand off to AI reviewers before PR creation.
4. **Automate via `dev task`:** Schedule recurring/event-triggered tasks with persistent `MEMORIES.md` files through the local IPC socket.

---

## Empirical Metrics and Benchmarks

* **Desktop bundle size (`0.24.0`):** `356.2 MB` DMG (`macOS 14.0+`, verified from `agentastic.dev/download`).
* **Supported agents claim:** `54+` agents advertised on `agentastic.dev` homepage (`Unmeasured` independently).
* **Idle RSS / latency / token benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Closed desktop + opaque prebuilt CLI:** Desktop app (`Agentastic.dev`) is proprietary, and the `agentastic` `0.28.0` formula distributes prebuilt binaries declaring `Apache-2.0` without linking a public source repository for reproducible review.
* **Privacy & telemetry posture:** FAQ states Agentastic does not collect source code, prompts, or PII for training, though anonymous crash/hang diagnostics go to Sentry.
* **Local IPC task socket (`dev task`):** Automated task creation, event triggers, and `MEMORIES.md` mutation require strict socket permissions and approval policies so untrusted repos cannot inject scheduled tasks.
* **User pain points:** Desktop IDE is **macOS-only** (`14.0+`, no Linux or Windows desktop app); four terminal backends increase integration complexity and binary weight (`356.2 MB`); commercial cloud pricing requires JS-rendered pages / account sign-in to verify fully; `agentasticai/licenses-and-agreements` exposes no readable root `LICENSE`.

---

## SWOT Analysis

* **Strengths:** Polished native Swift/SwiftUI Mac IDE (`356.2 MB`, `15` languages), `Ghostty` Metal default + 3 fallback terminals, free `Particle-1` (`1M` context, `128k` output), `Worktree`/`Container`/`Cloud` isolation, `dev task` IPC memory/triggers, and timely Conductor migration guide.
* **Weaknesses:** **macOS-only** desktop IDE (no Linux/Windows GUI); proprietary app + closed `//core/agent` source repo despite `Apache-2.0` formula label; Sentry diagnostics enabled; complex 4-backend terminal matrix.
* **Opportunities:** Demonstrates strong market pull for native non-Electron multi-agent worktree IDEs — Sharbh matches every core workflow while shipping open `MIT` pure-Rust parity on macOS, Linux, Windows, Web, CLI, and TUI.
* **Threats:** Rapid iteration across `Agentastic.dev`, `dt.app`, Slack, Mobile Companion, and free `Particle-1` creates fierce UX competition in the macOS multi-agent IDE segment.

---

## Competitive Positioning and TCO

| Dimension | Agentastic.dev (`0.24.0` / CLI `0.28.0`) | Sharbh ADE (`MIT` Core) |
| --- | --- | --- |
| Primary license | Proprietary app; `Apache-2.0` prebuilt CLI | Clean-room `MIT` core (source-open) |
| Desktop OS support | macOS `14.0+` only (Swift/SwiftUI) | macOS, Linux, Windows (pure Rust) |
| Terminal architecture | 4 backends (`Ghostty`, `SwiftTerm`, `WezTerm`, `xterm.js`) | Single native pure-Rust `srx-term` |
| Worktree isolation | Adjacent `<repo>-worktrees/` + Docker/Apple | CoW worktrees + `srx-sandbox` (`ADR-0008`) |
| Free model wedge | `Particle-1` (`1M` ctx, `128k` out, free) | Local inference + BYO provider routing |
| Binary transparency | Prebuilt CLI without public source repo | Reproducible source-built Cargo workspace |

* **Operational TCO:** Eliminates platform lock-in to macOS-only Swift tooling, opaque prebuilt agent binaries, and proprietary Cloud seat lock-in.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS engineer:** Wants a fast, non-Electron IDE coordinating dozens of real agent CLIs in isolated worktrees with continuous side-by-side diffs.
* **Platform operator:** Wants scheduled tasks (`dev task`), persistent task memory, event triggers, and BYO cloud sandbox providers (Cloudflare, Fly.io, Modal).
* **Security team:** Wants reproducible open-source builds, zero proprietary telemetry, explicit license provenance, and strict worktree/sandbox boundaries.
* **Switching costs:** Low for local Git worktrees (standard branches and `<repo>-worktrees/`); higher for teams adopting `Agentastic Cloud`, `dt.app`, Slack workflows, and `MEMORIES.md` task state.

---

## STRIDE Threat Model

| Category | Risk in Agentastic.dev (`0.24.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Prebuilt binary downloaded without source audit | Source-open reproducible `MIT` Cargo builds |
| **Tampering** | Untrusted repo alters lifecycle/setup scripts | Fail-closed script trust gate before exec |
| **Repudiation** | `Launched` task status lacks final outcome | Track exit codes + receipts in `srx-audit.db` |
| **Information Disclosure** | Sentry crash telemetry or Cloud remote push | Local-first offline default; zero telemetry |
| **Denial of Service** | 4 terminal backends + `356.2 MB` bundle bloat | Single pure-Rust renderer with RSS budgets |
| **Elevation of Privilege** | Abuse of `dev task` IPC or `Computer Use` | Signed capability-scoped daemon IPC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Linux/Windows engineer joins team | Cannot run Desktop IDE | High | OS matrix | Ship pure-Rust Sharbh on all 3 OSes |
| Prebuilt `agentastic` lacks auditable source | Compliance blocker | High | License/SBOM gate | Require full source-open `MIT` core |
| `dev task` reports `Waiting` or ambiguous start | Duplicate agent run | Medium | Task receipt | Atomic idempotency keys + `srx-audit.db` |
| Unreviewed Cloud push leaks local branch | Unintended repo push | High | Push gate | Explicit confirmation before remote push |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS developers and engineering teams orchestrating multiple AI coding agents in parallel across local worktrees, containers, and cloud sandboxes. |
| **Positioning & Messaging** | Markets "The Native Mac IDE for Your AI Software Factory" (`agentastic.dev`) unifying `54+` agents, `Ghostty` terminals, and free `Particle-1` coding. |
| **Distribution & Acquisition Channels** | Distributed via `agentastic.dev/download`, Homebrew (`agentasticai/tap/dev` & `agentastic`), `install.sh`, Conductor migration SEO guides, and `284`-URL sitemap comparisons. |
| **Pricing, Packaging & Monetization** | Free macOS desktop app and free unlimited `Particle-1` (`$0`); paid `Pro` and `Teams` tiers unlock `Agentastic Cloud` and additional models. Exact paid pricing and ARR are `Undisclosed` on fetched static docs. |
| **Sales Motion & Adoption Loop** | Aggressive PLG funnel: free native Mac IDE + free unlimited `Particle-1` + `/compare/*` and `/alternatives/*` SEO pages converting teams into `Agentastic Cloud` (`dt.app`, SSO, Slack). |
| **Ecosystem, Partnerships & Moats** | Multi-agent breadth (`54+` CLIs), Conductor sunset capture guide, BYO sandbox integrations (Modal, Fly.io, Cloudflare, Vercel), and `15`-language localization. |
| **Retention, Expansion & Risks** | Team expansion rides on `dt.app`, Slack `@Agentastic`, and shared cloud tasks; macOS-only desktop, closed source, and free-model unit economics pose long-term risks. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Match Agentastic's native non-Electron speed, worktree isolation, continuous side-by-side diffs, and scheduled task memory inside one **cross-platform `MIT` pure-Rust** ADE.
* **Migration path to pure-Rust MIT Sharbh:** Win Linux/Windows teammates and open-source teams who cannot standardize on a macOS-only proprietary desktop app.
* **Auditability & governance counter-messaging:** Contrast reproducible `MIT` Cargo source builds, zero Sentry telemetry, and signed `srx-audit.db` receipts against proprietary binaries and opaque `//core/agent` prebuilts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Agentastic.dev Effective Today

* Combines a polished native Swift/SwiftUI macOS IDE (`0.24.0`, `356.2 MB`, `15` languages), `Ghostty` + 3 fallback terminals, free `Particle-1` (`1M` context, `128k` output), continuous side-by-side diffs, `dev task` IPC memory/triggers, and `Agentastic Cloud` (`dt.app`, Slack, Mobile beta).

### How Sharbh Outperforms or Uses It

* **True cross-platform parity (`ADR-0001`, `ADR-0005`):** Delivers native pure-Rust GUI, TUI, CLI, and Web surfaces (`srx-ui`, `srx-pty`) across macOS, Linux, and Windows instead of locking desktop users onto macOS `14.0+`.
* **Fully open `MIT` source:** Ships auditable pure-Rust builds with zero proprietary desktop wrappers or opaque prebuilt CLI helpers.
* **Lean single-renderer architecture (`ADR-0008`):** Replaces four embedded terminal engines with one hardened `srx-term` backed by CoW worktrees, Tier-1 microVM sandboxes, self-hosted `srxd` + `srx-relay`, and `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Locking the primary desktop IDE to macOS-only proprietary Swift code.
* Distributing prebuilt agent binaries (`//core/agent`) without linking verifiable public source code.
* Shipping anonymous third-party crash telemetry or ambiguous fire-and-forget task launch states.

---

## Primary Sources

* [Agentastic.dev Official Website](https://www.agentastic.dev)
* [agentasticai/homebrew-tap (`Casks/dev.rb`, `Formula/agentastic.rb`)](https://github.com/agentasticai/homebrew-tap)
* [Agentastic Docs — How Agentastic Works](https://www.agentastic.dev/docs/overview)
* [Agentastic Docs — Agentastic Agent & Particle-1](https://www.agentastic.dev/docs/features/agentastic-agent)
* [Agentastic Docs — Agentastic Cloud](https://www.agentastic.dev/docs/features/agentastic-cloud)
* [Agentastic Docs — Task CLI Reference](https://www.agentastic.dev/docs/reference/dev-task)

---

## Cross-References

* [MyAgents Dossier](../myagents/README.md)
* [Conductor Dossier](../conductor/README.md)
* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [cmux Dossier](../cmux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
