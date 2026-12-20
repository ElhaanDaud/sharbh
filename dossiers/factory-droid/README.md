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
