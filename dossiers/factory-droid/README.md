# Factory Droid (`droid`, Factory AI)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Factory Droid](https://factory.com) | [Factory Droid CLI Docs](https://docs.factory.com)
* **Access & License:** **Proprietary** commercial software (Free/BYOK, Pro `~$20`/mo, Enterprise tiers; distinct from Factory SaaS cloud platform tracked under `factory-saas`)
* **Language / Stack:** Standalone CLI binary packaged via **Bun Single Executable Application (`SEA`)** (Linux requires `glibc`; Alpine/`musl` unsupported)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Factory Droid**
<!-- srx:research:start -->
* **Verified Snapshot:** source `factory.com` (`droid` CLI + `droid exec`, Bun SEA binary) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `droid exec` supports headless automation, scripts, and CI/CD pipelines with tiered `--auto` flags. |
| **TUI** | Full | Interactive `droid` terminal UI handles prompt reviews, tool approvals, and multi-agent "Missions". |
| **Desktop GUI** | Indirect | Companion Factory desktop app tracked separately under `factory-saas`. |
| **IDE** | Partial | Integrates with local editors through repo conventions and PR diffs. |
| **Web** | Indirect | Cloud dashboards and Droid Computers live under `factory-saas`. |
| **Mobile** | None | CLI/TUI only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tiered autonomy flags (`--auto`):** Read-only by default; `--auto low` allows edits, `--auto medium` permits install/build/test/local commit, and `--auto high` permits push/deploy.
* **Custom extensibility commands:** Supports repository-scoped `/droids`, reusable `/skills`, MCP servers, and `AGENTS.md` instruction files.
* **Bun SEA binary constraint:** Bundles JavaScript/TS runtime inside a standalone executable requiring `glibc` on Linux (`musl`/Alpine containers unsupported).
* **BYOK free tier:** Allows running the local CLI against user-supplied API keys without upgrading to managed Factory SaaS tiers (`~$20`/mo Pro).

---

## Core Concepts and Technical Mechanisms

* **Explicit autonomy ladder:** Separates safe read-only exploration, local editing, local build/commit, and remote push/deploy behind explicit `--auto` flags instead of one binary "YOLO" switch.
* **Headless CI parity (`droid exec`):** Shares identical tool definitions, `AGENTS.md` rules, and MCP configs between interactive TUI sessions and non-interactive CI runs.
* **Multi-agent Missions:** Coordinates specialized sub-droids (`/droids`) inside one terminal workspace to tackle structured backlog tasks.
* **User and local settings:** Persists preferences in `~/.factory/settings.json` with uncommitted overrides in `settings.local.json`.
* **MCP server helper:** Adds external tool servers such as `auggie --mcp` directly through `droid mcp add`.
* **Reusable repo rules:** Loads `/skills` and `AGENTS.md` consistently across interactive `droid` and headless `droid exec`.
* **`Bun SEA` runtime constraint:** Packages `JS/TS` inside a standalone binary needing `glibc` on Linux (`musl`/`Alpine` unsupported).
* **BYOK free entry:** Supports local CLI runs on user API keys without requiring paid `Pro` (`~$20`/mo) SaaS tiers.
* **Kernel-backed Sharbh parity:** Mirrors `ReadOnly`/`Edit`/`LocalVerify`/`RemoteWrite` via `Cedar` + `Landlock`/`seccomp`/microVM inside static `MIT` Rust (`ADR-0001`–`ADR-0008`).

```mermaid
flowchart LR
    User["Developer / CI Pipeline"] --> Cli["droid TUI / droid exec (Bun SEA, Proprietary)"]
    Cli --> Tier{"--auto Autonomy Level"}
    Tier --> Low["low: File Edits"]
    Tier --> Med["medium: Build / Test / Local Commit"]
    Tier --> High["high: Push / Deploy"]
    Cli --> Ext["/droids + /skills + MCP + AGENTS.md"]
```

---

## Release Notes and Feature Evolution

* **Bun SEA standalone binary:** Packaged `droid` TUI and headless `droid exec` CI runner as a single executable (requiring `glibc` on Linux).
* **Tiered autonomy and Missions:** Added explicit `--auto` levels (`low`, `medium`, `high`), repository-scoped `/droids`, `/skills`, `droid mcp add`, and `AGENTS.md` instruction loading.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **User settings** | `~/.factory/settings.json` (Windows: `%USERPROFILE%\.factory\settings.json`) | Interactive edits via `/settings` write immediately | `.srx/config.toml` user layer |
| **Local overrides** | `~/.factory/settings.local.json`, `<project>/.factory/settings.local.json` | Uncommitted local overrides above shared settings | `.srx/config.local.toml` |
| **Autonomy tiers** | `--auto low \| medium \| high` | Default read-only; `low` edits, `medium` build/commit, `high` push/deploy | Kernel-backed `Cedar` risk tiers |
| **MCP helper** | `droid mcp add` | Registers external MCP servers (for example `auggie --mcp`) | `srx mcp add` |
| **Extensibility** | `/droids`, `/skills`, `AGENTS.md` | Sub-droid Missions and shared repo rules | `.agents/skills/` + `AGENTS.md` |

---

## Developer Workflow Analysis

1. **Interactive setup:** Developer opens `droid`, runs `/settings` to save preferences to `~/.factory/settings.json`, and wires MCP servers via `droid mcp add`.
2. **Tiered exploration and edit:** Agent starts read-only, then steps up to `--auto low` for edits and `--auto medium` for builds, tests, and local commits.
3. **Mission execution:** Specialized `/droids` run structured tasks guided by `AGENTS.md` and `/skills`.
4. **CI parity:** Pipelines run `droid exec` non-interactively using the same repo instructions and MCP config.

---

## Empirical Metrics and Benchmarks

* **Bun SEA binary footprint:** Single-file Bun executables carry larger disk and baseline RSS footprints than native Rust binaries (`Unmeasured` exact delta vs. `srx-agent` `<40 MB` target).
* **Alpine/musl compatibility:** `0%` native compatibility on `musl`-based Linux containers due to `glibc` requirement.
* **Pricing baseline:** Free tier supports BYOK; managed Pro tier sits around `$20`/mo (`factory.com` publishes live plans).

---

## Security Posture, CVEs, and User Pain Points

* **Closed-source proprietary CLI:** Prevents source auditing of tool executors, MCP clients, telemetry, and secret handling.
* **`--auto high` blast radius:** Granting push/deploy autonomy without host-level `Cedar` policies and OS sandboxing risks destructive remote actions.
* **No built-in `Landlock`/Seatbelt enforcement:** Autonomy flags restrict logical tool tiers rather than kernel-enforced filesystem/network boundaries.
* **Linux `glibc` constraint:** Breaks minimal scratch/Alpine Docker CI images without glibc base layers.

---

## Architectural Trade-offs and Limitations

* **Proprietary runtime boundary:** Cannot embed, modify, or redistribute inside `MIT` Sharbh packages.
* **Bundled Bun runtime weight:** Heavier memory footprint and slower startup than pure Rust.
* **No local worktree DAG or Refinery:** Relies on external Git/CI wrappers for sequential parallel-branch integration.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Clear `--auto` autonomy ladder (`low`, `medium`, `high`), `droid`/`droid exec` CI parity, `/droids` Missions, `/skills`, `droid mcp add`, `AGENTS.md`, and BYOK free tier. |
| **Weaknesses** | Proprietary closed-source binary, `Bun SEA` requires `glibc` (`0%` `musl`/Alpine support), no OS `Landlock`/Seatbelt enforcement, and higher RSS than pure Rust. |
| **Opportunities** | Wrap user-installed `droid` strictly as BYO `Interop` (`FF-AGT-003`) while shipping static `musl`/`glibc` `MIT` `srx-agent` with kernel-backed `Cedar` autonomy tiers. |
| **Threats** | `--auto high` grants push/deploy authority without kernel sandboxing; closed binary blocks audits of tool execution, telemetry, and secret handling. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Factory Droid` (`droid`)** | Proprietary (`Free`/BYOK, `Pro ~$20`/mo, Enterprise custom) | Terminal TUI + headless `droid exec` with tiered `--auto` flags. | Closed `Bun SEA` binary; breaks on `musl`/Alpine Linux. |
| **`Sharbh srx-agent`** | `MIT` (`$0` core software) | Static `glibc`/`musl`/macOS/Windows `<40 MB` idle agent with `Cedar` tiers. | Zero proprietary JS/Bun runtime or closed tool executors. |
| **`Factory SaaS`** | Proprietary (`$20`–`$200`/mo baseline) | Cloud portal and persistent `Droid Computers`. | Tracked separately; heavy recurring SaaS lock-in. |

* **Operational TCO:** Local CLI offers a free BYOK tier; `Pro` sits around `~$20`/mo. Exact `Bun SEA` RSS delta vs. `<40 MB` `srx-agent` remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CLI Developer Persona:** Steps safely from read-only exploration to `--auto low` edits and `--auto medium` local builds/commits.
* **CI Automation Engineer:** Runs `droid exec` headlessly using identical `AGENTS.md`, `/skills`, and `MCP` configs.
* **Container / Alpine Operator:** Migrates off `glibc`-only `Bun SEA` binaries to static `musl`-compatible pure-Rust `srx-agent`.
* **Switching costs:** Low for `AGENTS.md` rules, `MCP` definitions, and BYOK keys; moderate when migrating custom `/droids` and `.factory/settings.local.json` overrides.

---

## STRIDE Threat Model

| Threat | Mechanism in `Factory Droid` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Closed `MCP` client connects to unverified external tool servers. | Isolate BYO `droid` behind `srx-sandbox` and `AgentPolicyGate` (`ADR-0004`, `ADR-0006`). |
| **Tampering** | `--auto high` runs remote push/deploy commands with no OS fence. | Enforce `Cedar` + `Landlock`/`seccomp`/microVM autonomy tiers (`ADR-0002`, `ADR-0007`). |
| **Repudiation** | Closed binary hides internal tool executor and telemetry actions. | Record every gated action inside open `srx-audit.db` (`ADR-0008`). |
| **Information Disclosure** | Proprietary secret handling cannot be audited in binary distributions. | Keep credentials sealed behind pinned host egress allowlists (`ADR-0001`). |
| **Denial of Service** | `Bun SEA` runtime consumes extra RSS and fails on `musl`/Alpine CI images. | Ship static pure-Rust `srx-agent` under `<40 MB` idle RSS (`ADR-0003`, `ADR-0005`). |
| **Elevation of Privilege** | Logical CLI flags alone fail to stop prompt-injected shell escapes. | Back every tier (`ReadOnly`, `Edit`, `LocalVerify`, `RemoteWrite`) with OS sandboxes. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **CI break on Alpine / `musl` container** | Medium | High | Dynamic linker `glibc` error | Use static pure-Rust `srx-agent` across `musl` and `glibc`. |
| **Accidental remote push via `--auto high`** | High | Medium | `Cedar` risk-tier deny | Require explicit human gate and `Cedar` `RemoteWrite` approval. |
| **Unsandboxed tool command hits host files** | High | Medium | Sandbox audit failure | Wrap external `droid` inside `srx-sandbox` by default. |
| **Closed telemetry / secret-handling gap** | Medium | Low | Compliance review | Route BYO traffic strictly through host egress proxy allowlists. |
| **Heavier startup/RSS than native Rust** | Low | Medium | OS RSS check | Default to native `<40 MB` `srx-agent`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal developers and CI engineers who want `--auto` (`low`, `medium`, `high`) autonomy, `/droids` Missions, and `AGENTS.md` parity across TUI and headless CI. |
| **Positioning & Messaging** | Markets `droid` (`factory.com`, `docs.factory.com`) as a production terminal coding agent that replaces binary "YOLO" flags with explicit read, edit, build, and deploy autonomy steps. |
| **Distribution & Acquisition Channels** | Self-serve standalone `Bun SEA` CLI binary distribution backed by Factory AI developer docs, `AGENTS.md` ecosystem adoption, and cross-sell from `factory-saas`. |
| **Pricing, Packaging & Monetization** | Offers a free BYOK local CLI tier (`$0` platform fee), Pro around `~$20`/mo, and custom Enterprise plans (`Undisclosed` exact Enterprise rates and ARR). |
| **Sales Motion & Adoption Loop** | CLI-first PLG funnel: adopt `droid` free with BYOK keys, wire `droid mcp add` and `.factory/settings.json`, standardize `droid exec` in CI, and upsell teams to Pro or `factory-saas`. |
| **Ecosystem, Partnerships & Moats** | Integrates `AGENTS.md`, `/skills`, `/droids`, and external `MCP` servers (`auggie --mcp`). Custom `/droids` and `.factory/settings.local.json` build workflow inertia. |
| **Retention, Expansion & Risks** | Closed-source binary audits, missing `Landlock`/Seatbelt kernel confinement behind `--auto high`, and `0%` `musl`/Alpine container compatibility create friction in hardened CI pipelines. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Wrap user-installed `droid` and `droid exec` strictly as optional BYO `Interop` (`FF-AGT-003`) inside `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists (`ADR-0001`, `ADR-0004`, `ADR-0006`).
* **Zero-lock-in expansion path:** Reuse `AGENTS.md` files and `MCP` definitions while teams migrate from `glibc`-bound `Bun SEA` binaries to static `<40 MB` `MIT` `srx-agent` on `musl`, `glibc`, macOS, and Windows (`ADR-0003`, `ADR-0005`).
* **Boundary messaging:** Keep proprietary CLI binaries optional. Replace logical `--auto` flags with kernel-enforced `Cedar` plus `Landlock`, `seccomp`, or microVM sandboxes backed by `srx-audit.db` (`ADR-0002`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clear tiered `--auto` autonomy ladder (`low` / `medium` / `high`) separates read-only, edit, local-commit, and remote-push risk cleanly.
* Smooth parity between interactive TUI (`droid`) and headless CI runner (`droid exec`) with `AGENTS.md` support.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` only:** Invokes user-installed `droid` out-of-process behind `srx-sandbox`, `AgentPolicyGate`, and pinned host egress allowlists — zero proprietary binaries bundled (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Kernel-backed autonomy tiers (`srx-agent`):** Clean-room mirrors tiered autonomy (`ReadOnly`, `Edit`, `LocalVerify`, `RemoteWrite`) enforced by real `Cedar` policies plus `Landlock`/`seccomp`/microVM sandboxes instead of JS CLI flags alone (`ADR-0002`, `ADR-0007`).
* **Static pure-Rust portability:** Compiles natively on `glibc`, `musl`/Alpine, macOS, and Windows under `<40 MB` idle RSS (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely solely on CLI autonomy flags without OS-level sandbox and egress enforcement.
* Never ship Bun SEA binaries that break on `musl`/Alpine Linux containers.
* Never adopt a proprietary CLI as Sharbh's primary agent runtime.

---

## Primary Sources

* [Factory Official Site](https://factory.com)
* [Factory CLI Documentation](https://docs.factory.com)
* [Factory SaaS Dossier](../factory-saas/README.md)

---

## Cross-References

* [Factory SaaS Dossier](../factory-saas/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
