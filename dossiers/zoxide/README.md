# zoxide

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [ajeetdsouza/zoxide](https://github.com/ajeetdsouza/zoxide)
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.95.0`) frecency-ranked directory jumper CLI (`askama`, `clap`, `dirs`, `glob`, `time`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **zoxide** (`ajeetdsouza/zoxide`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ajeetdsouza/zoxide` | SPDX `MIT` | release `v0.11.0` | stars `41,216` | pushed `2026-12-03` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zoxide` single Rust binary exposing `init`, `add`, `query`, `remove`, `edit`, and `import` across Bash, Zsh, Fish, Nushell, PowerShell, and POSIX shells. |
| **TUI** | Partial | Interactive `zi` selection delegates to external `fzf`. |
| **Desktop GUI** | None | Headless shell helper. |
| **IDE** | Partial | Invoked inside embedded terminals via shell init hooks. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Plain-text `db.txt` migration (`v0.11.0`):** Switched database storage from binary `db.zo` (`bincode`) to hand-editable plain-text `db.txt`, automatically migrating and removing old `db.zo` files.
* **GitHub artifact attestations (`v0.11.0`):** Release binaries now include SLSA-style GitHub artifact attestations.
* **`atuin` import & exclusions (`v0.10.0`):** `zoxide import` imports history entries directly from `atuin`, auto-detects database files, and honors `$_ZO_EXCLUDE_DIRS`.
* **Nushell history hygiene (`v0.11.0`):** Skips database writes in Nushell when `--no-history` is active; Bash/POSIX/Zsh honor `$CDPATH`.

---

## Core Concepts and Technical Mechanisms

* **Frecency directory ranking:** Combines visit frequency and recency timestamps (`time 0.3.47`) to rank target directories concisely from partial query fragments.
* **Compile-time shell hook templates (`askama`):** Uses `askama` (`0.16.0`) to emit shell wrapper functions (`z` / `zi`) hooking directory-change events across shells.
* **Plain-text database (`v0.11.0`):** Migrated away from `bincode` (`1.3.1` still present in `Cargo.toml` for migration) to human-readable `db.txt` with atomic rewrite discipline.
* **Minimal pure-Rust footprint:** Zero C FFI; uses `clap` (`4.3.0`), `dirs` (`7.0.0`), `dunce` (`1.0.1`), `glob` (`0.3.0`), `fastrand` (`2.0.0`), and `serde` (`1.0.116`).
* **Per-`cd` subprocess overhead:** Every directory change in standard shells invokes `zoxide add <path>`, spawning a new process on every navigation event.
* **Why Sharbh supersedes `zoxide`:** Sharbh's persistent `srxd` daemon tracks workspace and directory frecency natively inside its local database with zero per-`cd` subprocess spawns, built-in `srx-term` fuzzy picking (no external `fzf`), and repo-isolation awareness for CoW worktrees.

```mermaid
flowchart LR
    CD["OSC 7 / cwd Event in srx-term"] --> Daemon["srxd Frecency Index (Zero Fork)"]
    Daemon --> Pick["Shared Fuzzy Picker (No fzf Spawn)"]
    Pick --> WT["Worktree-Aware Jump"]
```

---

## Release Notes and Feature Evolution

* **`v0.11.0` (`2026-12-03`, pushed `2026-12-03`, `41,216` stars, `MIT`):** Adds GitHub artifact attestations; migrates `db.zo` to hand-editable `db.txt`; skips Nushell DB updates under `--no-history`.
* **`v0.10.0` (`2026-07-04`):** Adds `import` support for `atuin`, database auto-detection, `$_ZO_EXCLUDE_DIRS` filtering, `$CDPATH` support, and non-Cygwin Windows POSIX support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "zoxide"`, `version = "0.11.0"`, `edition = "2024"`, `rust-version = "1.95.0"`, `license = "MIT"`.
* **Core dependencies:** `askama 0.16.0`, `bincode 1.3.1`, `clap 4.3.0`, `dirs 7.0.0`, `dunce 1.0.1`, `glob 0.3.0`, `serde 1.0.116`, `time 0.3.47`.
* **Environment variables:** `$_ZO_EXCLUDE_DIRS`, `$CDPATH`, and standard XDG/macOS data dirs (`db.txt`).

---

## Developer Workflow Analysis

1. **Daemon-native frecency:** Record `cwd` changes from OSC 7 / shell integration inside `srxd` instead of spawning `zoxide add` on every `cd`.
2. **Worktree-aware scoping:** Separate ephemeral CoW worktree paths from long-lived project roots so deleted temp dirs do not pollute rankings.
3. **Zero external picker dependency:** Route `zi`-style interactive jumps to Sharbh's native pure-Rust fuzzy palette rather than requiring `fzf`.
4. **Optional one-time import:** Import existing `db.txt` entries cleanly for migrating users.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `41,216` stars on `ajeetdsouza/zoxide` (`MIT`), release `v0.11.0`.
* **Jump latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Directory path leakage in `db.txt`:** Switching to plain-text `db.txt` (`v0.11.0`) eases editing and auditing, though private client repo paths sit in readable user files if not excluded via `$_ZO_EXCLUDE_DIRS`.
* **External `fzf` dependency for `zi`:** Interactive mode inherits `fzf`'s shell-preview surface and requires a separate binary install.
* **No worktree awareness:** Temporary agent worktrees can dominate frecency history after automated parallel runs.
* **User pain points:** Per-`cd` subprocess spawning overhead; `bincode` `1.3.1` legacy dependency retained for migration; MSRV `1.95.0` exceeds Sharbh's `1.92.0+` floor.

---

## SWOT Analysis

* **Strengths:** Loved minimal Rust CLI (`41,216` stars, `MIT`), pure Rust, Edition `2024`, GitHub artifact attestations (`v0.11.0`), `atuin` import, and human-editable `db.txt`.
* **Weaknesses:** Per-`cd` process spawn model; delegates interactive UI (`zi`) to external `fzf`; unaware of ephemeral agent worktrees; MSRV `1.95.0`.
* **Opportunities:** Sharbh absorbs frecency jumping natively inside `srxd` with zero fork overhead, native palette selection, and CoW worktree filtering.
* **Threats:** Integrated ADE workspace switchers handle project jumps natively without shell hooks.

---

## Competitive Positioning and TCO

| Dimension | zoxide (`v0.11.0`) | Sharbh Jumper (`srxd` / `srx-term`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.95.0` | `2024` / `1.92.0+` |
| Recording mechanism | Spawn `zoxide add` per `cd` | In-daemon OSC 7 event |
| Storage format | Plain-text `db.txt` | Scoped SQLite (`srx-audit.db` / state) |
| Interactive picker | External `fzf` (`zi`) | Native pure-Rust fuzzy palette |
| Worktree hygiene | Flat path list | Excludes ephemeral CoW worktrees |

* **Operational TCO:** Removes installing and hooking separate `zoxide` + `fzf` binaries across every developer shell rc file.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants two-keystroke jumps to frequent repositories and subdirectories across shells.
* **Multi-agent operator:** Wants project switching that ignores deleted temporary CoW worktrees.
* **Security team:** Wants verified release provenance (artifact attestations) and private-path exclusion without leaking client names.
* **Switching costs:** Low; Sharbh can import existing `db.txt` frecency entries cleanly while leaving user shells intact.

---

## STRIDE Threat Model

| Category | Risk in zoxide (`v0.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Crafted directory names inject ANSI text | Sanitize path display on all surfaces |
| **Tampering** | Malicious repo alters `db.txt` rankings | Store state under `0700` daemon-owned dir |
| **Repudiation** | Plain-text edits leave no history | Explicit user-only import / edit actions |
| **Information Disclosure** | Private project paths readable in `db.txt` | `0600` file perms + ephemeral exclusion |
| **Denial of Service** | Thousands of temp worktrees bloat DB | Auto-prune ephemeral CoW worktrees |
| **Elevation of Privilege** | Unsafe shell-eval of directory name | Quote-free typed `cd` / workspace API |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent spawns 100 temp worktrees | Polluted jump history | Low | Path tag check | Exclude ephemeral CoW roots automatically |
| Missing `fzf` breaks `zi` | Failed interactive jump | Low | Binary probe | Use built-in Sharbh fuzzy palette |
| Directory name holds shell metachars | Broken/unsafe eval | High | Path test | Never interpolate paths into shell eval |
| Stale `db.zo` left on disk | Duplicate data | Low | Migration check | Atomic import with user opt-in cleanup |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and DevOps engineers wanting a faster, smarter `cd` across Bash, Zsh, Fish, Nushell, and PowerShell. |
| **Positioning & Messaging** | Markets "a smarter `cd` command" (`v0.11.0`) written in Rust with frecency ranking and universal shell support under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `ajeetdsouza/zoxide` (`41,216` stars), crates.io, Homebrew, distro packages, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`); no commercial SaaS tier. Sponsor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Classic bottom-up dotfiles PLG virality alongside `ripgrep`, `fd`, `bat`, `starship`, `fzf`, and `atuin` (`v0.10.0` import). |
| **Ecosystem, Partnerships & Moats** | Best-in-class cross-shell hooks (`askama`), `atuin` import, GitHub artifact attestations (`v0.11.0`), and minimal binary footprint. |
| **Retention, Expansion & Risks** | Frecency database is easy to migrate (`db.txt`); daemonized agentic terminals absorb navigation without shell-hook spawning. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Provide zero-fork frecency directory and workspace jumping inside `srxd`/`srx-term` backed by native OSC 7 events and the built-in fuzzy palette.
* **Migration path to pure-Rust MIT Sharbh:** Import existing `zoxide` `db.txt` entries optionally while filtering out ephemeral CoW agent worktrees.
* **Auditability & governance counter-messaging:** Enforce `0600` private state storage, bidi-safe path display, and quote-free workspace switching (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes zoxide Effective Today

* Delivers `MIT` simplicity (`41,216` stars, `v0.11.0`), pure-Rust Edition `2024`, GitHub artifact attestations, `atuin` import, `--no-history` respect, and human-editable `db.txt`.

### How Sharbh Outperforms or Uses It

* **Zero-fork daemon tracking:** Captures `cwd` transitions natively inside `srxd` via OSC 7 with zero per-`cd` subprocess spawning.
* **Built-in picker & worktree hygiene:** Routes interactive jumps to Sharbh's native palette and excludes ephemeral CoW agent worktrees.
* **Private-by-default storage:** Applies `0600` permissions and bidi/escape sanitization uniformly.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spawning a CLI process on every shell `cd` command.
* Depending on an external `fzf` binary for interactive selection.
* Polluting persistent jump rankings with deleted temporary agent worktrees.

---

## Primary Sources

* [ajeetdsouza/zoxide Repository (MIT)](https://github.com/ajeetdsouza/zoxide)
* [zoxide `Cargo.toml`](https://github.com/ajeetdsouza/zoxide/blob/main/Cargo.toml)
* [zoxide `v0.11.0` Release Notes](https://github.com/ajeetdsouza/zoxide/releases/tag/v0.11.0)
* [zoxide `v0.10.0` Release Notes](https://github.com/ajeetdsouza/zoxide/releases/tag/v0.10.0)

---

## Cross-References

* [Atuin Dossier](../atuin/README.md)
* [fzf Dossier](../fzf/README.md)
* [Yazi Dossier](../yazi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
