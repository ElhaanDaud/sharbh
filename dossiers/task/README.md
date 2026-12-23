# Task

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [go-task/task](https://github.com/go-task/task) *(`taskfile.dev`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.8`) + **TypeScript/Vue** docs YAML task runner (`cmd/`, `Taskfile.yml`, `completion/`, `experiments/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Task** (`go-task/task`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `go-task/task` | SPDX `MIT` | release `v3.55.0` | stars `16,491` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `task` Go binary executing YAML `Taskfile.yml` graphs with caching, deps, and `--watch`. |
| **TUI** | Partial | `bubbletea/v2` (`v2.4.1`) interactive scrollable prompts for `enum` variables (`v3.55.0`). |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Root repo ships `.vscode/` config and JSON schema validation for `Taskfile.yml`. |
| **Web** | None | Docs site only; no runtime web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Embedded POSIX/GNU coreutils (`v3.55.0`):** Ships a new built-in coreutils implementation (`charm.land/turtle/shcoreutils v0.3.0`) for cross-platform shell tasks (`#3107`).
* **Rewritten file watcher (`v3.55.0`):** Replaced custom watch logic with `helshabini/fsbroker` to deduplicate filesystem events (`#3064`).
* **Remote taskfile & Git URLs (`go.mod`):** Pulls `chainguard-dev/git-urls` (`v1.0.2`), enabling remote `includes:` workflows that introduce supply-chain trust risk.
* **Shell syntax & experiments:** Embeds Go template evaluation, checksum fingerprinting (`checksum_benchmark_test.go`), and experimental flags (`experiments/`).

---

## Core Concepts and Technical Mechanisms

* **Declarative `Taskfile.yml` runner:** Replaces GNU `make` tab quirks with `YAML` task graphs supporting `deps`, `sources`, `generates`, `status`, and `checksum` caching.
* **Cross-platform built-in coreutils (`v3.55.0`):** Bundles `charm.land/turtle/shcoreutils` (`v0.3.0`) so embedded `sh` recipes avoid missing Unix tools on Windows.
* **Event-deduplicated `--watch` loop:** Adopts `fsbroker` (`#3064`) to re-run tasks cleanly when watched `sources` change.
* **Interactive `enum` prompts:** Uses `bubbletea/v2` (`v2.4.1`), `bubbles/v2` (`v2.2.2`), and `lipgloss/v2` (`v2.1.1`) for scrollable CLI variable menus.
* **Untrusted `Taskfile.yml` exec risk:** Opening or running `task` inside an unreviewed repository executes arbitrary shell commands and remote `includes:` fetches.
* **Why Sharbh supersedes it:** Sharbh keeps all build, docs, research, and release automation inside zero-shell pure-Rust `crates/srx-xtask` (`srx-verify`, `srx-sandbox`, `srxd`), eliminating Go YAML runners and arbitrary shell recipes (`AGENTS.md`).

```mermaid
flowchart LR
    Dev["Developer / Agent"] --> XTask["Sharbh srx-xtask (MIT, Pure Rust)"]
    XTask --> Verify["Typed Verify / Build / Release Lanes"]
    XTask -.->|"Zero Shell Scripts / Policy Gated"| Sandbox["srx-sandbox (Untrusted Repos)"]
```

---

## Release Notes and Feature Evolution

* **`v3.55.0` (`2026-12-01`, pushed `2026-12-23`, `16,491` stars, `MIT`):** Shipped built-in POSIX/GNU coreutils (`charm.land/turtle/shcoreutils v0.3.0`, `#3107`), rewrote `--watch` using `fsbroker` (`#3064`), and added scrollable `bubbletea/v2` prompts for long `enum` variable lists.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/go-task/task/v3`, `go 1.26.8`, `LICENSE` (`MIT`).
* **Config files:** `Taskfile.yml`, `.taskrc.yml`, `completion/`, `experiments/`.
* **Build tooling:** `.goreleaser.yml`, `.golangci.yml`, `.prettierrc.yml`, `.mockery.yaml`.

---

## Developer Workflow Analysis

1. **Supersede for Sharbh core:** Write every Sharbh build, sync, and packaging workflow as typed Rust in `crates/srx-xtask` (`cargo xtask`).
2. **Sandbox untrusted `Taskfile.yml`:** If an external repo ships `Taskfile.yml`, treat its recipes as untrusted shell execution inside `srx-sandbox`.
3. **Disable remote `includes:` blindly:** Require explicit review and pinning before loading external `Taskfile` URLs or Git refs.
4. **Keep file watching loop-safe:** Exclude generated output dirs when wiring `watchexec` / `fsbroker`-style watchers.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,491` stars and `978` forks on `go-task/task` (`MIT`), release `v3.55.0`.
* **Checksum and task startup latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary shell execution by design:** Every `cmds:` entry runs shell commands with developer environment variables and filesystem access unless sandboxed.
* **Remote `Taskfile` supply chain:** `includes:` referencing HTTP/Git URLs execute remote unreviewed command templates if trust prompts are bypassed.
* **Embedded coreutils drift:** Bundling a third-party POSIX/GNU coreutils emulator (`shcoreutils`) introduces subtle compatibility and patching surface.
* **User pain points:** Debugging Go template escaping inside YAML strings; `dotenv` secret leakage into sub-commands; cross-platform path quoting differences.

---

## SWOT Analysis

* **Strengths:** Clean `Makefile` alternative (`16,491` stars, `MIT`), built-in `checksum` caching, cross-platform `shcoreutils` (`v3.55.0`), and polished `bubbletea/v2` UX.
* **Weaknesses:** Requires Go binary; executes shell strings instead of typed code; remote `includes:` trust surface; YAML template escaping friction.
* **Opportunities:** Sharbh brings clean task caching, watch deduplication, and interactive pickers directly into zero-shell pure-Rust `srx-xtask`.
* **Threats:** Competes with `just`, `mise`, `make`, and language-native task runners (`cargo xtask`, `srx-xtask`).

---

## Competitive Positioning and TCO

| Dimension | Task (`v3.55.0`) | Sharbh Task Engine (`srx-xtask`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.8`) binary | Pure Rust (`Edition 2024`) |
| Task language | YAML + Go template + shell | Typed Rust modules |
| Shell exposure | Built-in `shcoreutils` + shell | Zero shell scripts in `scripts/` |
| Remote includes | Supported (trust risk) | Blocked unless explicitly pinned |
| Role in Sharbh | **`Supersede`** | First-party build automation |

* **Operational TCO:** Eliminates a separate Go task runner, shell-script quoting bugs, and YAML template debugging across Sharbh's workspace.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants short memorable task names with automatic `sources` caching and `--watch` reruns across OSes.
* **Platform / CI team:** Wants deterministic build/verify steps shared identically between developer laptops and CI runners.
* **Security engineer:** Wants typed zero-shell automation with zero silent remote `includes:` execution.
* **Switching costs:** Low for Sharbh (already standardized on `cargo xtask`); low to medium for small YAML repos migrating to typed Rust or `srx` tasks.

---

## STRIDE Threat Model

| Category | Risk in Task (`v3.55.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Remote `includes:` URL swapped | No implicit remote task loading |
| **Tampering** | YAML template injects shell args | Typed Rust command args only |
| **Repudiation** | Ad-hoc local `task` runs unlogged | Record lane receipts in `srx-audit.db` |
| **Information Disclosure** | `dotenv` secrets exported to shell | Scrub env vars inside `srx-sandbox` |
| **Denial of Service** | Watch loop triggers infinite rebuild | Ignore output dirs + debounce events |
| **Elevation of Privilege** | Untrusted `Taskfile.yml` executes | Human gate + sandbox external tasks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent runs untrusted `Taskfile.yml` | Arbitrary code exec | Critical | Policy gate | Require human approval + sandbox |
| Remote `includes:` pulls tampered YAML | Supply-chain compromise | Critical | URL policy | Disable remote includes by default |
| Watch loop hits generated output dir | CPU / disk thrash | Low | Event filter | Exclude build/sync output paths |
| `dotenv` leaks API token to subshell | Credential exposure | High | Env scrub | Pass allowlisted vars explicitly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps engineers, Go/polyglot teams, and developers replacing legacy `Makefile` scripts with cross-platform YAML tasks. |
| **Positioning & Messaging** | Markets a simpler, faster task runner alternative to GNU Make (`taskfile.dev`, `v3.55.0`) written in Go under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `go-task/task` (`16,491` stars), Homebrew, Scoop, Winget, Snap, npm, Go install, and GitHub Actions. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`); no commercial SaaS tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption: teams drop in one `Taskfile.yml` to replace OS-fragile `Makefile` and shell wrapper scripts. |
| **Ecosystem, Partnerships & Moats** | Clean `MIT` license, `16,491`-star brand, cross-platform `shcoreutils` (`v3.55.0`), and strong Go/CNCF adoption (`goreleaser` uses it). |
| **Retention, Expansion & Risks** | Good project-level stickiness; competes directly with `just`, `mise`, and native `cargo xtask` workflows. |

### Sharbh Counter-GTM Playbook

* **Native pure-Rust replacement wedge:** Supersede YAML+shell task runners inside Sharbh with typed pure-Rust `srx-xtask` (`cargo xtask`) under strict `MIT`.
* **Migration path to pure-Rust MIT Sharbh:** Preserve caching, watch deduplication, and clean CLI verbs while eliminating Go templates and `shcoreutils` layers.
* **Auditability & governance counter-messaging:** Block implicit remote task includes and keep untrusted repo `Taskfile.yml` execution gated inside `srx-sandbox` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Task Effective Today

* Makes task automation readable and cross-platform (`16,491` stars, `MIT`, `v3.55.0`) with `checksum` caching, `fsbroker` watching, `shcoreutils`, and `bubbletea/v2` prompts.

### How Sharbh Outperforms or Uses It

* **Zero-shell typed automation:** Replaces YAML + Go templates + shell recipes with compile-checked Rust inside `crates/srx-xtask`.
* **Strict trust boundary:** Never fetches or executes remote `includes:` URLs automatically.
* **Sandboxed external runs:** Isolates untrusted repository `Taskfile.yml` recipes inside `srx-sandbox` with scrubbed env vars.

### Structural Weaknesses Sharbh Refuses to Inherit

* Evaluating Go templates and embedded shell scripts inside high-privilege developer environments.
* Relying on third-party bundled coreutils emulation to hide cross-platform script fragility.
* Auto-loading remote task definitions over HTTP or mutable Git branches.

---

## Primary Sources

* [go-task/task Repository (MIT)](https://github.com/go-task/task)
* [Task Official Website](https://taskfile.dev)
* [Task `v3.55.0` Release Notes](https://github.com/go-task/task/releases/tag/v3.55.0)

---

## Cross-References

* [GoReleaser Dossier](../goreleaser/README.md)
* [Watchexec Dossier](../watchexec/README.md)
* [Hyperfine Dossier](../hyperfine/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
