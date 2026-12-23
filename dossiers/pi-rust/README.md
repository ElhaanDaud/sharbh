# rpi (pi-rust)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [bigfish1913/pi-rust](https://github.com/bigfish1913/pi-rust) | [rpi.bigfisharc.cn](https://rpi.bigfisharc.cn/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`11` composable Cargo crates: provider adapters, durable crash-resumable loop, runtime, TUI, stable plugin ABI, `rpi-web`, GPUI companion)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **rpi** (`bigfish1913/pi-rust`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bigfish1913/pi-rust` | SPDX `MIT` | release `v1.4.0` | stars `432` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs via `cargo install rpi-cli` with offline `faux` provider demo mode. |
| **TUI** | Full | Interactive terminal UI (`rpi`) supporting `/help` with zero API keys or network calls. |
| **Desktop GUI** | Partial | Companion `RPI Work` (`pi-rust/rpi-work`) provides a GPUI desktop preview with side-by-side Git diffs. |
| **IDE** | None | Shows conversation and Git diffs; not a full code editor. |
| **Web** | Partial | Includes `rpi-web` UI featuring a project sidebar, tool activity, and Markdown replies. |
| **Mobile** | None | No native mobile companion app documented in the root README. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Offline `faux` provider:** Runs full SDK loops, real tool round-trips, and `/help` completely offline without an API key (shown in `demo/tui.tape`).
* **Workspace state directory:** Uses `.rpi/` alongside `ROADMAP.md`, `RPI_SELF_REVIEW.md`, `SECURITY.md`, and `NOTICE`.
* **Host mode:** Supports embedding the runtime cleanly inside third-party Rust hosts via a stable plugin ABI.

---

## Core Concepts and Technical Mechanisms

* **Eleven-crate Cargo workspace:** Splits provider adapters, durable agent loops, runtime core, TUI, and plugin ABI into `11` composable Rust crates.
* **Crash-resumable durable loop:** Persists execution checkpoints so interrupted tool runs resume safely after a process restart.
* **CLI and TUI entry:** Installs via `cargo install rpi-cli` and launches the interactive `rpi` terminal with `/help`.
* **Offline `faux` provider:** Runs full SDK loops and tool round-trips offline with zero API keys, as shown in `demo/tui.tape`.
* **Stable Rust plugin ABI:** Extends the `earendil-works/pi` design with a native Rust plugin ABI for extensions.
* **Embeddable host mode:** Links individual runtime crates directly inside third-party Rust host binaries as a library workspace.
* **Web frontend parity:** Serves `rpi-web` with a project sidebar, live tool activity, and Markdown replies from the shared core.
* **Companion GPUI desktop:** Pairs with `RPI Work` in `pi-rust/rpi-work` for native `GPUI` side-by-side Git diff previews.
* **Workspace state and docs:** Stores local state in `.rpi/` alongside `docs/guides/user-guide.md`, `README.md`, `README.zh-CN.md`, and `ROADMAP.md`.
* **Governance and audit files:** Ships `RPI_SELF_REVIEW.md`, `SECURITY.md`, `NOTICE`, `CODE_OF_CONDUCT.md`, and `.git-blame-ignore-revs`.
* **Sharbh supersession target:** Replaces the un-sandboxed native ABI with `wasmtime` `WASI 0.3`, `Cedar`, `Landlock`, `Seatbelt`, `SQLite WAL` `srx-kernel` checkpoints, `srx-gui`, `srx-web`, and CoW `Refinery` worktrees (`ADR-0001`, `ADR-0005`, `ADR-0007`).

```mermaid
flowchart LR
    Tui["rpi-cli TUI"] --> Rt["rpi Runtime (11 Composable Rust Crates)"]
    Web["rpi-web UI"] --> Rt
    Gpu["RPI Work (GPUI Preview)"] --> Rt
    Rt --> Loop["Durable Crash-Resumable Agent Loop"]
    Rt --> Abi["Stable Rust Plugin ABI + Host Mode"]
    Loop --> Prov["Provider Adapters + Offline Faux Provider"]
```

---

## Release Notes and Feature Evolution

* **`v1.4.0` (`2026-12-19`, pushed `2026-12-21`, `432` stars, `76` forks, `MIT`):** Mature Rust-native reimplementation of Pi grown into `11` composable crates with a durable crash-resumable loop, stable plugin ABI, host mode, `rpi-web`, companion `GPUI` desktop preview (`RPI Work`), offline `faux` provider, and `SECURITY.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config root:** Keeps project configuration under `.rpi/` and tracks quality reviews in `RPI_SELF_REVIEW.md`.
* **Dual usage mode:** Runs standalone via `cargo install rpi-cli` or embedded directly as a Cargo library workspace.
* **Documentation layout:** Publishes user guides under `docs/guides/user-guide.md` and bilingual READMEs (`README.md`, `README.zh-CN.md`).
* **Attribution and hygiene:** Includes `LICENSE`, `NOTICE`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, and `.git-blame-ignore-revs`.

---

## Developer Workflow Analysis

1. **Install or embed:** Engineer runs `cargo install rpi-cli` or links individual crates as a Rust library SDK.
2. **Explore offline:** Developer opens `rpi` and invokes `/help` or runs the `faux` provider demo with zero API keys.
3. **Run durable coding loop:** Runtime executes tool calls across a crash-resumable loop.
4. **Monitor via web or GPUI:** Operator attaches `rpi-web` or companion `RPI Work` GPUI preview for side-by-side Git diffs.

---

## Empirical Metrics and Benchmarks

* **Architecture modularity:** `11` composable Rust crates spanning providers, loop, runtime, TUI, and plugin ABI.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native pure-Rust workspace).
* **GitHub traction:** `432` stars and `76` forks on `bigfish1913/pi-rust` (`MIT`), release `v1.4.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Native plugin ABI surface:** Dynamic native ABIs carry memory-safety and supply-chain risks compared to sandboxed `WASI 0.3` components.
* **Host-mode trust boundary:** Embedding untrusted plugins inside host mode without `Cedar` capability policies risks host compromise.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Small contributor base (`432` stars) and split companion repo (`pi-rust/rpi-work`) for the GPUI desktop preview.

---

## Architectural Trade-offs and Limitations

* **Native plugin ABI vs `WASI 0.3`:** Native ABI avoids WASM startup cost yet surrenders memory isolation against buggy or malicious extensions.
* **No CoW worktree `Refinery`:** Focuses on single-session crash recovery rather than parallel worktree DAG scheduling and blind oracle merge validation.
* **Preview desktop split:** `RPI Work` lives separately as a GPUI preview instead of one unified multi-surface workspace.

---

## SWOT Analysis

* **Strengths:** Clean `11`-crate `MIT` Rust library-first design (`v1.4.0`), crash-resumable loop, offline `faux` provider for zero-key tests, `rpi-web` + `GPUI` preview, and clear governance (`SECURITY.md`, `NOTICE`).
* **Weaknesses:** Smaller community (`432` stars), native dynamic plugin ABI safety trade-off, no CoW worktree `Refinery`, and split desktop repo.
* **Opportunities:** Validates Sharbh's library-first Rust workspace split, durable crash-resumable loops, offline `faux` test providers, and `GPUI` diff previews (`ADR-0001`, `ADR-0005`).
* **Threats:** Un-sandboxed native plugin ABIs risk UB or host compromise if loaded from third-party registries.

---

## Competitive Positioning and TCO

| Dimension | rpi / pi-rust (`v1.4.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Crate architecture | `11` composable Rust crates | `30`-crate `v0.1.0` core (`44` roadmap) |
| Loop durability | Crash-resumable agent loop | SQLite WAL checkpointed `srx-kernel` |
| Plugin boundary | Native Rust plugin ABI | Sandboxed `WASI 0.3` + `Cedar` |
| Offline testing | Built-in `faux` provider | Deterministic cassette + `faux` tests |
| Desktop + VCS | Split `RPI Work` GPUI preview | Unified `srx-gui` + CoW `Refinery` |

* **Operational TCO:** `WASI 0.3` plugins and unified monorepo packaging cut ABI breakage, crash risk, and companion-repo drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust SDK engineer:** Wants composable crates to embed a crash-resumable coding-agent loop inside custom apps.
* **CI test operator:** Wants an offline `faux` provider to run full tool round-trips with zero API cost.
* **GPUI enthusiast:** Wants a lightweight native window showing conversations beside live Git diffs.
* **Switching costs:** Low; durable loop patterns and offline test fixtures align directly with Sharbh.

---

## STRIDE Threat Model

| Category | Risk in rpi (`v1.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unsigned native plugin binary | Signed `WASI 0.3` CAS digests |
| **Tampering** | Native plugin corrupts host memory | Memory-safe `wasmtime` sandbox |
| **Repudiation** | Resumed session lacks signed checkpoint trail | Tamper-evident `srx-audit.db` receipts |
| **Information Disclosure** | Plugin reads host keys inside host mode | Host-side `ByoProxyInjected` vault |
| **Denial of Service** | Crash-resume loop repeats failing tool forever | Exponential backoff + hard retry cap |
| **Elevation of Privilege** | Plugin executes arbitrary host syscalls | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Native plugin segfaults host | Runtime crash | High | Process crash signal | Isolate plugins in `WASI 0.3` sandbox |
| Crash-resume replays destructive write | Duplicate file or git mutation | High | Idempotency key check | Run inside CoW worktrees + idempotent journal |
| `rpi-web` exposed without auth | Unauthorized remote control | High | Bind address audit | Default loopback + `iroh` E2EE pairing |
| Split `RPI Work` falls behind core | Broken desktop builds | Low | Version skew check | Keep desktop and daemon in one workspace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems engineers, SDK embedders, and `GPUI` users who want a crash-resumable pure-Rust `Pi` alternative. Enterprise security teams require stronger plugin memory isolation and parallel worktree verification before adoption. |
| **Positioning & Messaging** | Positions as a library-first, `11`-crate `MIT` Rust rewrite of `Pi` with a durable crash-resumable loop, stable plugin ABI, host mode, and offline `faux` demos. Bilingual (`README.md`, `README.zh-CN.md`) docs target English and Chinese Rust builders. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`bigfish1913/pi-rust`, `432` stars, `76` forks at `v1.4.0`), `cargo install rpi-cli`, and `rpi.bigfisharc.cn`, aided by zero-key `demo/tui.tape` demos. Companion `RPI Work` lives in a separate `pi-rust/rpi-work` repo. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open-source Cargo workspace and CLI binary (`$0`) with zero hosted SaaS or commercial tiers. Commercial sponsorship or revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Rust adoption: run `cargo install rpi-cli`, test `/help` offline with the `faux` provider without API keys, and embed crates via host mode. Teams expand into `rpi-web` or `RPI Work` for side-by-side Git diffs. |
| **Ecosystem, Partnerships & Moats** | Differentiates via `11` composable Cargo crates, `SECURITY.md`/`NOTICE` hygiene, and a native Rust plugin ABI aligned to the `Pi` ecosystem. Small community scale (`432` stars) limits third-party plugin network effects. |
| **Retention, Expansion & Risks** | Open `MIT` crates and standard Git workflows keep switch friction low. Key risks include UB or host crashes from un-sandboxed native plugins, unauthenticated `rpi-web` binds, and split `RPI Work` repo skew. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target `rpi` teams that need safe plugin isolation, parallel crash-resumed retries, or unified desktop builds without `pi-rust/rpi-work` repo drift.
* **Migration & proof-of-value motion:** Preserve offline `faux` tests inside one `30`-crate `MIT` workspace (`ADR-0001`), and swap native plugin ABIs for `wasmtime` `WASI 0.3` + `Cedar` (`ADR-0007`). Unify SQLite WAL `srx-kernel` loops with CoW `Refinery` worktrees, `srx-gui`, and `srx-web` (`ADR-0005`).
* **Counter-messaging:** Keep pure-Rust durability and offline testability, and remove host-process segfault risk, unauthenticated `rpi-web` exposure, and split companion desktop repos.

---

## How Sharbh Surpasses or Uses This

### What Makes rpi Effective Today

* Shows clean library-first Rust decomposition (`11` crates, `MIT`), a durable crash-resumable loop, an offline `faux` provider for zero-key testing, and `rpi-web` + `GPUI` frontends (`v1.4.0`).

### How Sharbh Outperforms or Uses It

* **Memory-safe `WASI 0.3` instead of native ABI:** Preserves extensibility while isolating plugins cleanly under `wasmtime` and `Cedar` policies (`ADR-0007`).
* **Unified monorepo + CoW `Refinery`:** Combines durable crash-resumable loops with CoW Git worktrees, native `srx-gui` diffs, `srx-web`, and mobile pairing under one `MIT` workspace (`ADR-0001`, `ADR-0005`).
* **Offline deterministic CI:** Adopts the `faux` provider pattern directly for zero-cost CI verification of tool round-trips.

### Structural Weaknesses Sharbh Refuses to Inherit

* Loading un-sandboxed native dynamic plugins into the host process.
* Splitting desktop preview UI across separate repositories.
* Missing parallel CoW worktree isolation for crash-resumed retries.

---

## Primary Sources

* [bigfish1913/pi-rust Repository (MIT)](https://github.com/bigfish1913/pi-rust)
* [rpi Documentation Site](https://rpi.bigfisharc.cn/)
* [bigfish1913/pi-rust Releases](https://github.com/bigfish1913/pi-rust/releases)

---

## Cross-References

* [Pi Dossier](../pi/README.md)
* [Tau Dossier](../tau/README.md)
* [Maki Dossier](../maki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
