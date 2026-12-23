# Starship

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [starship/starship](https://github.com/starship/starship) *(`starship.rs`)*
* **Access & License:** Open-source, **ISC** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.95`) cross-shell prompt CLI (`clap`, `gix`, `rayon`, `toml`, `serde-saphyr`, `which`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Starship** (`starship/starship`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `starship/starship` | SPDX `ISC` | release `v1.28.1` | stars `61,352` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `starship` single Rust binary rendering prompts for Bash, Zsh, Fish, PowerShell, Nushell, and Elvish. |
| **TUI** | None | Prints prompt escape sequences per command; no full-screen TUI. |
| **Desktop GUI** | None | Headless prompt renderer. |
| **IDE** | Partial | Appears inside embedded IDE terminals when configured in user shell rc files. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cross-shell completion generators:** Ships `clap_complete` (`4.6.12`) and `clap_complete_nushell` (`4.6.3`) alongside `starship.exe.manifest`.
* **Security hardening across recent releases:** `v1.28.1` fixes `GHSA-m9f3-8c77-j6v5` and `GHSA-2jjw-h2m9-gg6v` (isolating Erlang/Elixir probes and hardening Nimble parsing); `v1.28.0` fixes three GHSAs; `v1.27.0` fixes two GHSAs.
* **VCS and cloud modules:** `v1.27.0` adds `jj_bookmark` for Jujutsu (`jj`); `v1.28.0` adds Scaleway context support; `v1.28.1` treats `$symbol` as content inside conditional groups.
* **Repository-wide policy files:** Ships `deny.toml`, `AI_POLICY.md`, `release-plz.toml`, `typos.toml`, and `crowdin.yml`.

---

## Core Concepts and Technical Mechanisms

* **Per-prompt parallel module evaluation:** Uses `rayon` (`1.12.0`) to probe Git, language toolchains, Kubernetes, cloud contexts, and OS status concurrently on every shell draw.
* **Pure-Rust Git inspection (`gix`):** Links `gix` (`0.91.0`, `default-features = false`) for repository status without shelling out to `git` for routine checks.
* **Structured config parsing:** Uses `toml` (`1.2.3`, `preserve_order`), `toml_edit` (`0.25.22`), `serde` (`1.0.230`), `serde-saphyr` (`3.1.0`), and `serde_json` (`1.0.157`) to load `starship.toml` and toolchain manifests.
* **Binary discovery & ANSI output:** Uses `which` (`8.0.7`), `os_info` (`3.15.0`), `regex` (`1.13.2`), and `nu-ansi-term` (`0.50.3`) to detect installed runtimes and render styled prompts.
* **Repeated process-probe attack surface:** Probing untrusted repo files and invoking language toolchains (such as Erlang/Elixir) per prompt caused seven GHSA advisories across `v1.27.0`–`v1.28.1`.
* **Why Sharbh supersedes `starship`:** Sharbh's persistent `srxd` daemon renders prompt and status bars in-process using OSC 133 semantic markers and cached `gix`/toolchain state, eliminating per-command binary forks and unsafe repo-triggered probes.

```mermaid
flowchart LR
    Shell["Shell OSC 133 Marker"] --> Daemon["srxd Cached State (Zero Fork)"]
    Daemon --> Gix["In-Process gix + jj Status"]
    Daemon --> Bar["srx-term Prompt / GUI Status Bar"]
```

---

## Release Notes and Feature Evolution

* **`v1.28.1` (`2026-12-19`, pushed `2026-12-23`, `61,352` stars, `ISC`):** Fixes `GHSA-m9f3-8c77-j6v5` and `GHSA-2jjw-h2m9-gg6v` by isolating Erlang/Elixir probes and hardening Nimble parsing; treats `$symbol` as content in conditional groups.
* **`v1.28.0` (`2026-12-06`):** Fixes `GHSA-pm3v-fg6w-qmc6`, `GHSA-r2hw-7cvg-2mf3`, and `GHSA-xx2g-fvcw-25r5`; adds Scaleway module.
* **`v1.27.0` (`2026-10-17`):** Fixes `GHSA-x486-6jjc-phfp` and `GHSA-679r-jwc5-r5m3`; adds `jj_bookmark` module for Jujutsu repositories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "starship"`, `license = "ISC"`, `edition = "2024"`, `rust-version = "1.95"` (note: `Cargo.toml` on `master` carried `1.28.0` while tag `v1.28.1` was published).
* **Key dependencies:** `clap 4.6.10`, `gix 0.91.0`, `rayon 1.12.0`, `toml 1.2.3`, `serde-saphyr 3.1.0`, `which 8.0.7`, `nix 0.32.0`, `nu-ansi-term 0.50.3`.
* **Runtime config:** Configures modules, symbols, timeouts, and custom commands through `starship.toml` (`$STARSHIP_CONFIG`) and shell init scripts.

---

## Developer Workflow Analysis

1. **Zero-fork status rendering:** Render git branch, `jj` bookmark, exit code, and duration from cached `srxd` telemetry rather than spawning a CLI binary on every Enter press.
2. **Never execute untrusted repo probes:** Do not spawn language runtimes or evaluate untrusted project manifests merely to draw a prompt.
3. **OSC 133 semantic zones:** Pair prompt rendering with OSC 133 command start/end markers for jump-to-prompt navigation and agent output capture.
4. **Cross-surface status parity:** Reuse the same status model in TUI status bars, Desktop GUI chrome, and Web session views.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `61,352` stars and `2,837` forks on `starship/starship` (`ISC`), release `v1.28.1`.
* **Prompt latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High advisory cadence (`7` GHSAs in 2 months):** `v1.27.0` (`2`), `v1.28.0` (`3`), and `v1.28.1` (`2`) fixed security issues rooted in probing language runtimes and parsing repo config files inside prompt draws.
* **Custom command module risk:** `starship.toml` `[custom]` blocks run arbitrary shell commands on every prompt render.
* **MSRV requirement (`1.95`):** Exceeds Sharbh's `1.92.0+` floor if consumed directly as a crate.
* **User pain points:** Noticeable prompt lag inside huge monorepos or NFS mounts; requires Nerd Fonts for default glyphs; spawns on every shell redraw outside daemonized terminals.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`61,352` stars), permissive `ISC` license, Rust Edition `2024`, pure-Rust `gix`, Jujutsu `jj_bookmark` support, and rapid GHSA response.
* **Weaknesses:** Per-prompt subprocess spawning model; recurring security advisories (`7` GHSAs across `v1.27.0`–`v1.28.1`) from probing untrusted repo files; `1.95` MSRV.
* **Opportunities:** Sharbh provides instant zero-fork prompts with built-in OSC 133 semantics and strict trust gating for repo-derived metadata.
* **Threats:** Built-in status bars and prompts inside agentic terminals (`srx-term`, Warp-class terminals) replace standalone shell prompt binaries.

---

## Competitive Positioning and TCO

| Dimension | Starship (`v1.28.1`) | Sharbh Prompt (`srx-term` / `srxd`) |
| --- | --- | --- |
| Primary license | `ISC` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.95` | `2024` / `1.92.0+` |
| Execution model | New process per prompt draw | Persistent cached `srxd` state |
| Untrusted repo probes | Toolchain/parser probes (`7` GHSAs) | Zero untrusted runtime exec |
| Semantic markers | Shell rc wrappers | Native OSC 133 prompt zones |
| Font dependency | Nerd Fonts common | Verified Sharbh icon tokens |

* **Operational TCO:** Eliminates per-command fork overhead, Nerd Font patching issues, and patching a standalone prompt binary on frequent GHSA releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants immediate Git/`jj` branch, exit code, duration, and active environment context in every terminal pane.
* **Platform operator:** Wants fast Kubernetes and cloud context indicators without stalling inside remote SSH or monorepo directories.
* **Security team:** Wants zero automatic execution of language runtimes or unsafe manifest parsers when an engineer `cd`s into an untrusted clone.
* **Switching costs:** Low; `starship.toml` concepts map cleanly into Sharbh status segments while leaving external shells untouched.

---

## STRIDE Threat Model

| Category | Risk in Starship (`v1.28.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed branch/repo label with ANSI bytes | Strip control and bidi chars from labels |
| **Tampering** | Untrusted manifest triggers parser bug | Restrict parsers to safe memory-bounded Rust |
| **Repudiation** | Hidden `[custom]` cmd alters env silently | Disable ambient custom prompt hooks |
| **Information Disclosure** | Prompt probes leak cloud/env tokens | Redact secrets; gate cloud context display |
| **Denial of Service** | Slow FS or toolchain probe hangs shell | Async cached `srxd` state with strict budget |
| **Elevation of Privilege** | Unsafe Erlang/Elixir probe (`v1.28.1`) | Never spawn language runtimes for prompts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Entering untrusted repo triggers runtime probe | Arbitrary code / hang | High | Security policy | Zero runtime execution in prompt renderer |
| Large repo blocks Git status on Enter | Sluggish prompt UX | Medium | Latency budget | Async `gix` cache inside `srxd` |
| Missing Nerd Font glyph | Broken box glyphs | Low | Icon registry | Use verified Sharbh font/icon set |
| Frequent GHSA upgrades missed | Known prompt CVE | High | Dependency audit | Eliminate external prompt binary |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers, DevOps engineers, and shell users seeking one consistent, customizable prompt across Bash, Zsh, Fish, PowerShell, and Nushell. |
| **Positioning & Messaging** | Markets "the minimal, blazing-fast, and infinitely customizable prompt for any shell" (`starship.rs`, `v1.28.1`) under `ISC`. |
| **Distribution & Acquisition Channels** | Distributed via `starship/starship` (`61,352` stars), crates.io, Homebrew, OS packages, Scoop/Winget, and `starship.rs` presets. |
| **Pricing, Packaging & Monetization** | Free open-source `ISC` binary (`$0`); no commercial SaaS tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG virality through visual presets, Nerd Font screenshots, cross-shell parity, and dotfiles sharing. |
| **Ecosystem, Partnerships & Moats** | Huge module catalog (`git`, `jj_bookmark`, cloud, languages), fast `gix` adoption, and strong community translation (`crowdin.yml`). |
| **Retention, Expansion & Risks** | Zero lock-in; risk of losing share to daemonized agentic terminals and frequent GHSA churn (`7` advisories across `v1.27.0`–`v1.28.1`). |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Render VCS (`git`/`jj`), exit-code, duration, and cloud context natively inside `srx-term`/`srxd` with zero per-prompt process forks.
* **Migration path to pure-Rust MIT Sharbh:** Ship clean built-in presets with zero Nerd Font patching while keeping external shells compatible.
* **Auditability & governance counter-messaging:** Highlight zero untrusted toolchain execution when entering cloned repositories (`ADR-0008`), contrasting directly with recent prompt-probe GHSAs.

---

## How Sharbh Surpasses or Uses This

### What Makes Starship Effective Today

* Delivers `ISC`-licensed cross-shell consistency (`61,352` stars, `v1.28.1`), Rust Edition `2024`, pure-Rust `gix` status, Jujutsu `jj_bookmark` support, and fast security remediation.

### How Sharbh Outperforms or Uses It

* **Zero-fork daemon rendering:** Draws prompt and status chrome from cached `srxd` telemetry and native OSC 133 markers.
* **Trust-first probes:** Refuses to execute language runtimes or unsafe manifest parsers simply because a user changed directories.
* **Unified status model:** Shares identical repo, task, and context indicators across CLI, TUI, Desktop GUI, and Web panes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spawning a standalone binary and language probes on every shell redraw.
* Allowing untrusted repository files to trigger runtime execution (`GHSA` class in `v1.27.0`–`v1.28.1`).
* Relying on Nerd Font-patched binaries for baseline status readability.

---

## Primary Sources

* [starship/starship Repository (ISC)](https://github.com/starship/starship)
* [Starship Official Website](https://starship.rs)
* [Starship `Cargo.toml`](https://github.com/starship/starship/blob/master/Cargo.toml)
* [Starship `v1.28.1` Release Notes](https://github.com/starship/starship/releases/tag/v1.28.1)

---

## Cross-References

* [fzf Dossier](../fzf/README.md)
* [Nushell Dossier](../nushell/README.md)
* [Atuin Dossier](../atuin/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
