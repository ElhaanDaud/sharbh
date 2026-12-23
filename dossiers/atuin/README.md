# Atuin

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [atuinsh/atuin](https://github.com/atuinsh/atuin) *(`atuin.sh`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** CLI and daemon (`Cargo.toml`, `crates.io/crates/atuin`, SQLite, E2E-encrypted sync, built-in MCP server)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Atuin** (`atuinsh/atuin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `atuinsh/atuin` | SPDX `MIT` | release `v18.29.0` | stars `33,070` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `atuin` Rust CLI (`atuin setup`, `atuin resume`, `Ctrl+R` interactive search) for `bash`, `zsh`, and `fish`. |
| **TUI** | Full | Full-screen fuzzy/filtered history search (`Ctrl+R`) scoped by directory, host, or exit code. |
| **Desktop GUI** | None | Core repo is terminal-first CLI/TUI. |
| **IDE** | Partial | Integrates with coding agents (Claude Code, Codex) via built-in **MCP server** over **Atuin Threads**. |
| **Web** | None | Optional encrypted sync server; docs at `docs.atuin.sh`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Atuin Threads for coding agents:** Lets both humans (`atuin resume`) and coding agents search past shell commands and agent session history through Atuin's built-in **MCP server**.
* **Rich command telemetry:** Records timestamp, execution duration, exit code, working directory, hostname, username, and terminal session ID inside local SQLite.
* **Offline-first E2E sync:** Works 100% locally offline without an account; cross-machine sync is optional and end-to-end encrypted.
* **Supply-chain & agent hygiene:** Repo ships `Cross.toml`, `Dockerfile`, `.greptile`, `.agents`, `.claude`, `.atuin.lua`, `.nvim.lua`, `.vale.ini`, `VOUCHED.td`, `AGENTS.md`, and `crates.io` releases. Note quickstart recommends `curl ... | sh` (`setup.atuin.sh`).

---

## Core Concepts and Technical Mechanisms

* **Unified shell and agent history:** Bridges interactive `Ctrl+R` command search and `Atuin Threads` so humans and agents share searchable context.
* **Local-first SQLite ledger:** Persists timestamp, duration, exit code, current directory, hostname, username, and session ID offline inside local `SQLite` databases.
* **Cross-shell hook capture:** Installs interactive preexec and precmd hooks for `bash`, `zsh`, and `fish` through `atuin setup`.
* **Background capture daemon:** Runs a local daemon configured via `daemon.enabled` and `socket_path` (`atuin.sock`) so history writes do not block the prompt.
* **Agent session thread tracking:** Records coding-agent prompts, replies, and tool calls when `threads.enabled` is active via `atuin threads setup`.
* **Cross-harness session resume:** Searches past agent conversations through `atuin resume` and transfers threads between `claude-code` and `codex`.
* **Built-in stdio MCP server:** Exposes command history and agent transcripts over `atuin mcp` so connected coding agents query prior workflows.
* **Workspace configuration file:** Stores daemon, thread, and `mcp.feedback` settings inside `config.toml` under `ATUIN_HOME` (`~/.atuin/`).
* **Optional E2E-encrypted sync:** Replicates `SQLite` shell and thread history across workstations without plaintext exposure on the sync relay.
* **Supply-chain build metadata:** Ships pure-Rust `Cargo.toml` manifests alongside `Cross.toml`, `SECURITY.md`, and `VOUCHED.td` for cross-target `crates.io/crates/atuin` releases.
* **Why Sharbh supersedes it:** Unifies PTY history, agent transcripts, `srx-audit.db` receipts, `srx-mcp` recall, and `iroh` sync inside `srxd` without shell hooks.

```mermaid
flowchart LR
    Shell["bash / zsh / fish (Ctrl+R)"] --> Cli["Atuin v18.29.0 (Rust CLI)"]
    Cli --> Db["Local SQLite History + Threads"]
    Db --> Mcp["Built-in MCP Server (Agent Recall)"]
    Db -.->|"Optional E2E Sync"| Sync["Encrypted Sync Relay"]
```

---

## Release Notes and Feature Evolution

* **`v18.29.0` (`2026-12-18`, pushed `2026-12-21`, `33,070` stars, `1,105` forks, `MIT`):** Active pure-Rust release expanding **Atuin Threads** coding-agent session recall, `atuin resume`, built-in MCP server, and E2E-encrypted multi-machine sync.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `Cargo.toml`, `Cargo.lock`, `Cross.toml`, `Dockerfile`, `.buildkite/`, `.cargo/`, `.agents/`, `.claude/`, `.atuin.lua`, `.nvim.lua`, `.greptile`, `.mailmap`, `.vale.ini`, `SECURITY.md`, `VOUCHED.td`, and `AGENTS.md`.
* **Default search binding:** `Ctrl+R` opens filtered SQLite history search scoped by directory, host, or exit code.

---

## Developer Workflow Analysis

1. **Install binary:** User installs `atuin` via package manager, `crates.io`, or the documented `setup.atuin.sh` script.
2. **Initialize hooks:** Developer runs `atuin setup`, chooses recording rules, imports existing history, and restarts the shell.
3. **Search and resume:** User presses `Ctrl+R` to recall past commands by directory/exit code or runs `atuin resume` for coding-agent threads.
4. **Query from agents:** Connected coding agents invoke Atuin's MCP server to retrieve prior commands and session context.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (fast single Rust CLI binary writing to local SQLite).
* **GitHub traction:** `33,070` stars, `1,105` forks, and `412` open issues on `atuinsh/atuin` (`MIT`), release `v18.29.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Secrets in shell history:** Recording raw CLI commands captures accidentally pasted API keys, passwords, or curl bearer tokens into SQLite unless aggressively redacted before insert.
* **Curl-pipe-shell quickstart:** Recommending `curl ... | sh` (`setup.atuin.sh`) introduces avoidable supply-chain risk versus signed package-manager or checksum-verified installs.
* **CVEs and advisories:** Always verify sync-server TLS, E2E key custody, and secret-filter regex coverage before enabling cross-machine sync.
* **User pain points:** `412` open issues; separate sidecar tool requires manual shell hooks (`bash`/`zsh`/`fish`) and shell restarts outside native terminals like `srx-term`.

---

## SWOT Analysis

* **Strengths:** Loved pure-Rust UX (`33,070` stars, `MIT`, `v18.29.0`), offline-first SQLite, optional E2E-encrypted sync, and smart **Atuin Threads** + MCP agent recall integration.
* **Weaknesses:** Sidecar shell-hook architecture requires shell restarts; raw command recording risks persisting secrets unless scrubbed; `curl | sh` quickstart.
* **Opportunities:** Validates building unified human + agent session recall (`srx-audit.db` + `srx-mcp`) plus E2E-encrypted `iroh` sync directly into Sharbh's terminal daemon (`srxd`).
* **Threats:** Integrated agentic terminals (`srx-term`, `OpenRig`, `Kaku`) absorb history, resume, and MCP recall natively with zero extra shell hooks.

---

## Competitive Positioning and TCO

| Dimension | Atuin (`v18.29.0`) | Sharbh `srx-term` + `srx-audit.db` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Pure-Rust sidecar CLI + shell hooks | Native pure-Rust `srx-term` + `srxd` |
| Storage | Local SQLite (history + Threads) | Unified `srx-audit.db` SQLite ledger |
| Secret hygiene | User-tuned history filters | Mandatory secret scrubbing before persist |
| Sync transport | Optional E2E sync server | Peer-to-peer E2E `iroh` sync |
| Install UX | `curl | sh` (`setup.atuin.sh`) / Cargo | Signed binary with zero shell-hook restart |

* **Operational TCO:** Embedding searchable command and agent history directly inside `srxd` removes separate daemon setup, shell-hook fragility, and duplicate SQLite stores.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal power user:** Wants instant `Ctrl+R` recall filtered by directory, host, and exit code with optional encrypted sync across laptops.
* **AI-assisted developer:** Wants coding agents to search past commands and session threads (`atuin resume` + MCP) instead of repeating failed debug runs.
* **Security engineer:** Wants automatic secret redaction before command strings ever hit disk or sync relays.
* **Switching costs:** Low; Atuin stores plain SQLite locally (`MIT`) and Sharbh can import historical command metadata cleanly while keeping `srx-audit.db` authoritative.

---

## STRIDE Threat Model

| Category | Risk in Atuin (`v18.29.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Past command output tricks agent into wrong action | Mark recalled transcripts untrusted data |
| **Tampering** | Compromised `setup.atuin.sh` modifies shell rc | Ship signed binaries; never curl-pipe install |
| **Repudiation** | Shell-hook capture omits non-interactive tool runs | Capture PTY and tool calls inside `srxd` |
| **Information Disclosure** | Pasted bearer token stored in SQLite history | Scrub secrets before write and before sync |
| **Denial of Service** | Unbounded history DB slows fuzzy recall | Bounded retention + indexed FTS5 queries |
| **Elevation of Privilege** | Agent replays dangerous recalled command verbatim | Gate replayed commands via `Cedar` + confirmation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Secret pasted in shell saved to SQLite | Credential leak locally or via sync | High | Pre-insert secret scrubber | Redact tokens before persist + exclude sync |
| Agent recalls destructive command (`rm`/`force`) | Accidental data loss | High | Policy gate | Require explicit user confirm before replay |
| Shell hook conflicts with prompt theme | Broken shell startup | Low | Shell integration test | Capture natively inside `srx-term` PTY |
| Sync relay unreachable | Cross-machine history stale | Low | Async sync status | Keep 100% local offline-first SQLite default |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal power users, AI-assisted developers, and engineering teams running `bash`, `zsh`, or `fish` across multiple workstations. |
| **Positioning & Messaging** | Markets unified shell history (`Ctrl+R`) plus coding-agent session recall (**Atuin Threads**, `atuin resume`, built-in MCP server) on offline-first SQLite. |
| **Distribution & Acquisition Channels** | Distributed via `atuinsh/atuin` (`33,070` stars, `1,105` forks, `v18.29.0`), `crates.io/crates/atuin`, OS package managers, and `setup.atuin.sh`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI and local SQLite ledger; optional encrypted sync server pricing and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption via `atuin setup` shell hooks and `Ctrl+R` delight, expanding via optional cross-machine E2E sync and MCP recall. |
| **Ecosystem, Partnerships & Moats** | Integrates with Claude Code and Codex via built-in MCP server, shipping `.atuin.lua`, `.nvim.lua`, and multi-shell integration hooks. |
| **Retention, Expansion & Risks** | High habit stickiness around `Ctrl+R`, offset by shell-hook restart friction, `curl | sh` quickstart risk, and raw SQLite secret-capture exposure. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target developers frustrated with manual shell-hook installs (`bash`/`zsh`/`fish`), restarts, or accidental secrets captured inside unredacted shell history SQLite tables.
* **Migration & proof-of-value motion:** Import local SQLite history metadata into native `srx-term` + `srxd` + `srx-audit.db` with mandatory pre-insert secret scrubbing, `srx-mcp` recall, and peer-to-peer `iroh` sync under `MIT` core (`ADR-0007`).
* **Counter-messaging:** Replace sidecar shell hooks and `curl | sh` installers with zero-hook native PTY capture and `Cedar`-gated command replay.

---

## How Sharbh Surpasses or Uses This

### What Makes Atuin Effective Today

* Proved that uniting human shell history (`Ctrl+R`) and coding-agent session recall (**Atuin Threads**, `atuin resume`, built-in MCP server) over offline-first SQLite with E2E-encrypted sync creates massive developer value (`33,070` stars, `MIT`, `v18.29.0`).

### How Sharbh Outperforms or Uses It

* **Zero-hook native capture:** Records both interactive `srx-term` commands and headless agent tool receipts directly inside `srxd` and `srx-audit.db` with zero shell rc edits or restarts.
* **Mandatory secret scrubbing:** Applies deterministic secret redaction before any command hits SQLite or peer-to-peer `iroh` sync.
* **Policy-gated MCP recall:** Serves past commands and transcripts through `srx-mcp` as untrusted context requiring `Cedar` checks before re-execution.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sidecar shell-hook fragility across `bash`, `zsh`, and `fish` startup scripts.
* `curl | sh` quickstart installers.
* Risk of storing unredacted shell secrets inside plaintext local SQLite tables.

---

## Primary Sources

* [atuinsh/atuin Repository (MIT)](https://github.com/atuinsh/atuin)
* [atuinsh/atuin Releases](https://github.com/atuinsh/atuin/releases)
* [Atuin Official Website](https://atuin.sh/)
* [Atuin Official Documentation](https://docs.atuin.sh/)

---

## Cross-References

* [Kaku Dossier](../kaku/README.md)
* [OpenRig Dossier](../openrig/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
