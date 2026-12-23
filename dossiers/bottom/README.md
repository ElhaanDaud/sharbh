# bottom

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [ClementTsang/bottom](https://github.com/ClementTsang/bottom) *(`bottom.pages.dev`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.95.0`) cross-platform graphical system and process monitor TUI (`btm`, `ratatui 0.30.2`, `ratatui-core 0.1.2`, `sysinfo 0.40.4`, optional `starship-battery` & `nvml-wrapper`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **bottom** (`ClementTsang/bottom`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ClementTsang/bottom` | SPDX `MIT` | release `0.15.0` | stars `14,452` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `btm` binary (`default-run = "btm"`) supporting Linux, macOS, and Windows with `--help`, completion generators (`clap_complete`, `nushell`, `fig`), and `man` pages. |
| **TUI** | Full | Graphical terminal dashboard (`ratatui 0.30.2`) for CPU, memory, swap, disk, network, temperature, battery, GPU, and process trees. |
| **Desktop GUI** | None | Terminal UI only (ships desktop metadata under `desktop/`). |
| **IDE** | None | Launched inside terminal panes or SSH sessions. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | Partial | Terminal wallboard dashboards over SSH. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config path & schema:** Reads `~/.config/bottom/bottom.toml` by default (customizable via CLI) with JSON schema files under `schema/` and `sample_configs/`.
* **Optional hardware Cargo features:** Gates `battery` (`starship-battery 0.12.0`), `gpu` (`sysinfo/gpu`), and `nvidia` (`nvml-wrapper 0.13.0` with `legacy-functions`).
* **Recent `2026` hardware & styling additions (`0.15.0`):** Adds solid bar styling, initial Linux Intel GPU support, disk widget config options, and older-Windows compatibility fixes.
* **Shell completion & man tooling:** Generates completions for Bash, Zsh, Fish, Nushell (`clap_complete_nushell`), Fig (`clap_complete_fig`), and manpages (`clap_mangen`).

---

## Core Concepts and Technical Mechanisms

* **Cross-platform host telemetry (`sysinfo`):** Pins `sysinfo = "=0.40.4"` alongside OS-specific probes to gather CPU, RAM/swap, cgroup v1 swap (`0.14.8` fix), disk, network, and process cmdlines (`0.14.9` null-byte fix).
* **Modular `ratatui` rendering (`0.30.2`):** Combines `ratatui` (`0.30.2`), `ratatui-core` (`0.1.2`), and `ratatui-crossterm` (`0.1.2` / `crossterm 0.29.0`) for zoomable time-series graphs and sortable process tables.
* **Optional GPU & battery polling:** Isolates NVIDIA NVML (`nvml-wrapper 0.13.0`) and battery polling (`starship-battery 0.12.0`) behind explicit Cargo features; `0.15.0` adds initial Intel GPU stats on Linux.
* **Customizable TOML layouts:** Parses user widget layouts and themes via `toml_edit` (`0.25.12`) and `serde_json` (`=1.0.157`).
* **Host-centric blind spot:** Monitors generic OS PIDs and raw CPU/RAM, lacking awareness of Sharbh worker roles, VRAM lease queues, RPC counts, sandbox states, or dropped-telemetry counters.
* **Why Sharbh supersedes `bottom`:** Sharbh builds **`srx diag top`** and unified observability panes on `Ratatui` + `sysinfo` directly inside `srxd`, exposing structured per-worker metrics (`pid`, `worker_kind`, `rss_bytes`, `pss_bytes`, `vram_bytes`, `open_fds`, `active_rpcs`, `ttl_secs`, `admission_state`).

```mermaid
flowchart LR
    Daemon["srxd Broker + Workers"] --> Tel["Per-PID / VRAM / RPC Telemetry"]
    Tel --> Top["srx diag top (Ratatui TUI)"]
    Tel --> GUI["Desktop / Web Observability Pane"]
```

---

## Release Notes and Feature Evolution

* **`0.15.0` (`2026-11-01`, pushed `2026-12-23`, `14,452` stars, `MIT`):** Adds solid bar styling, initial Intel GPU support on Linux, expanded disk widget configuration, and fixes for older Windows versions.
* **`0.14.9` (`2026-08-27`):** Adds option to show zeroed total network usage on startup and fixes Linux cmdline parsing without null-byte separators.
* **`0.14.8` (`2026-08-13`):** Fixes enter-key close logic in sort menu and cgroups v1 swap collection around sentinel max values.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "bottom"`, `version = "0.15.0"`, `edition = "2024"`, `rust-version = "1.95.0"`, `license = "MIT"`, `default-run = "btm"`.
* **Key dependencies:** `ratatui 0.30.2`, `ratatui-core 0.1.2`, `ratatui-crossterm 0.1.2`, `sysinfo =0.40.4`, `clap 4.6.6`, `toml_edit 0.25.12`, optional `nvml-wrapper 0.13.0` and `starship-battery 0.12.0`.
* **User config:** `~/.config/bottom/bottom.toml`, validated against repository `schema/`.

---

## Developer Workflow Analysis

1. **Agent-native `srx diag top`:** Report worker kind, RSS/PSS, swap, VRAM lease state, open FDs, active RPCs, restart count, and dropped telemetry directly instead of generic OS PIDs.
2. **Reuse `Ratatui` foundation:** Render terminal graphs and sortable tables over Sharbh's shared `srx-tui` trait.
3. **Graceful GPU probing:** Isolate NVML/Intel/Metal telemetry cleanly so headless or CPU-only hosts start cleanly with zero driver errors.
4. **Sanitize process cmdlines:** Redact secrets and strip control/bidi bytes before displaying external process command lines.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,452` stars and `417` forks on `ClementTsang/bottom` (`MIT`), stable `0.15.0` / rolling `nightly`.
* **Polling overhead benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Secret leakage in cmdline view:** Displaying raw `/proc/<pid>/cmdline` arguments can expose API keys, tokens, or passwords passed to subprocesses on screen or in screenshots.
* **NVML / driver FFI surface:** Enabling `nvidia` links `nvml-wrapper` against dynamic host NVIDIA libraries at runtime.
* **MSRV `1.95.0` & exact pins:** Pins `sysinfo = "=0.40.4"` and `serde_json = "=1.0.157"` with MSRV `1.95.0`, ahead of Sharbh's `1.92.0+` floor.
* **User pain points:** Process tables show PIDs without mapping back to Sharbh agent tasks, worktrees, or VRAM admission queues; generic monitors cannot trigger graceful worker eviction or unload acks.

---

## SWOT Analysis

* **Strengths:** Polished Rust TUI (`14,452` stars, `MIT`), Edition `2024`, `ratatui 0.30.2`, Intel/NVIDIA GPU visibility (`0.15.0`), rich TOML schema, and active maintenance.
* **Weaknesses:** Generic OS-level monitor unaware of agent/worker/VRAM-lease state; raw cmdline display can expose secrets; MSRV `1.95.0` and exact `=` crate pins.
* **Opportunities:** Sharbh's `srx diag top` matches `bottom`'s visual clarity while adding structured agent, sandbox, RPC, and VRAM-lease observability.
* **Threats:** None direct; `bottom` remains a general-purpose host monitor while `srx diag top` owns ADE-specific diagnostics.

---

## Competitive Positioning and TCO

| Dimension | bottom (`0.15.0`) | Sharbh `srx diag top` (`MIT` Core) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.95.0` | `2024` / `1.92.0+` |
| Data model | Generic OS PIDs & metrics | Typed worker, VRAM, RPC, sandbox telemetry |
| Secret hygiene | Raw process cmdlines | Redacted args + bidi-safe labels |
| GPU scope | Optional NVML + Linux Intel | Unified broker VRAM lease tracking |
| Surfaces | Terminal TUI (`btm`) | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Eliminates correlating external `btm` PIDs with Sharbh worktrees, GPU leases, and crashed worker logs by hand.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants live CPU, RSS, PSS, swap, and VRAM-lease visibility across every Sharbh daemon and worker process.
* **SRE operator:** Wants immediate identification of runaway agent subprocesses, open FD leaks, and dropped telemetry counters over SSH.
* **Security team:** Wants cmdline secret redaction and clean separation from dynamic GPU driver FFI when headless.
* **Switching costs:** Low; `btm` remains a standalone host utility while `srx diag top` covers Sharbh-specific diagnostics natively.

---

## STRIDE Threat Model

| Category | Risk in bottom (`0.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Control/bidi bytes inside process name | Sanitize labels before TUI/GUI render |
| **Tampering** | Untrusted `bottom.toml` alters layout | Load user-owned `0600` config only |
| **Repudiation** | Ephemeral view loses spike evidence | Record metrics & restarts in `srx-audit.db` |
| **Information Disclosure** | Raw cmdlines leak CLI API keys | Scrub env/cmdline secrets before display |
| **Denial of Service** | High-frequency polling spikes CPU | Bounded poll interval + lazy sampling |
| **Elevation of Privilege** | Accidental `SIGKILL` hits wrong PID | Scope signals strictly to owned worker tree |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Subprocess cmdline holds secret token | Screen/log leak | High | Output scrubber | Redact tokens before rendering |
| cgroups v1 sentinel swap value | Bogus RAM graph | Low | Unit test | Clamp/validate kernel swap counters |
| Missing `libnvidia-ml.so` on CPU host | GPU probe failure | Low | Feature probe | Graceful CPU-only fallback |
| High poll rate on 200-core host | Monitor CPU drain | Medium | Self-CPU cap | Adaptive polling interval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux, macOS, and Windows developers and SRE operators wanting a customizable, graphical Rust replacement for `top`/`htop`/`gtop`. |
| **Positioning & Messaging** | Markets "yet another cross-platform graphical process/system monitor" (`bottom.pages.dev`, `0.15.0`) built in Rust under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `ClementTsang/bottom` (`14,452` stars), crates.io, Homebrew, Scoop/Winget, Linux distros, and Nix. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI/TUI (`$0`); no commercial SaaS tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption fueled by visual terminal graphs, cross-OS parity (incl. Windows), and dotfiles customization (`bottom.toml`). |
| **Ecosystem, Partnerships & Moats** | Early `ratatui` showcase, strong Windows/macOS/Linux consistency, JSON schema configs, and expanding GPU widget support (`0.15.0`). |
| **Retention, Expansion & Risks** | Low lock-in; specialized ADE and container dashboards replace generic `top` clones for app-level memory/VRAM debugging. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Deliver `bottom`-grade `Ratatui` terminal clarity directly inside `srx diag top`, enriched with worker roles, VRAM leases, RPC counts, and dropped-telemetry visibility.
* **Migration path to pure-Rust MIT Sharbh:** Unify CLI, TUI, Desktop GUI, and Web observability over one broker telemetry stream without requiring separate host monitors.
* **Auditability & governance counter-messaging:** Scrub secrets from process cmdlines, restrict signal kills to owned worker trees, and persist restart spikes in `srx-audit.db` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes bottom Effective Today

* Combines `MIT` licensing (`14,452` stars, `0.15.0`), Rust Edition `2024`, `ratatui 0.30.2` graphics, cross-OS parity, JSON-schema TOML configs, and Linux Intel/NVIDIA GPU support.

### How Sharbh Outperforms or Uses It

* **ADE-aware `srx diag top`:** Surfaces `worker_kind`, `rss_bytes`, `pss_bytes`, `vram_bytes`, `open_fds`, `active_rpcs`, and `admission_state` natively.
* **Secret-safe rendering:** Redacts CLI tokens and sanitizes bidi/control bytes in displayed process names.
* **Multi-surface parity:** Reuses one broker telemetry snapshot across CLI, TUI, Desktop GUI, and Web views.

### Structural Weaknesses Sharbh Refuses to Inherit

* Displaying raw subprocess command lines that may contain credentials.
* Polling generic OS PIDs with zero mapping to agent tasks, sandboxes, or GPU VRAM leases.
* Relying on exact `=` crate pins and `1.95.0` MSRV for core diagnostics.

---

## Primary Sources

* [ClementTsang/bottom Repository (MIT)](https://github.com/ClementTsang/bottom)
* [bottom Official Documentation](https://bottom.pages.dev)
* [bottom `Cargo.toml`](https://github.com/ClementTsang/bottom/blob/main/Cargo.toml)
* [bottom `0.15.0` Release Notes](https://github.com/ClementTsang/bottom/releases/tag/0.15.0)

---

## Cross-References

* [Ratatui Dossier](../ratatui/README.md)
* [Yazi Dossier](../yazi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
