# WaveTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [wavetermdev/waveterm](https://github.com/wavetermdev/waveterm)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go backend (`wavesrv`, `wsh`, `waveshell`), Electron + React/TypeScript frontend, SQLite (`waveterm.db`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **WaveTerm** (`wavetermdev/waveterm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wavetermdev/waveterm` | SPDX `Apache-2.0` | release `v0.14.5` | stars `22,860` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

WaveTerm (`v0.14.5`) merges a persistent terminal multiplexer, inline rich file previews, web browser, editor, and AI chat inside a SQLite-backed block workspace driven by Go (`wavesrv`) and Electron.

* **Typed modular block workspace:** Arranges tabs into resizable, zoomable tiles hosting PTYs, Markdown/CSV/JSON/PDF/media previews, a code editor, an embedded browser, and AI panes stored in `waveterm.db`.
* **Local backend daemon (`wavesrv`):** Runs PTY lifecycle, SQLite persistence, and remote `waveshell` SSH connections separately from the Electron window process.
* **Loopback authkey control plane:** Binds HTTP/WebSocket JSON-RPC endpoints on `127.0.0.1`, authenticating requests via `X-AuthKey` loaded from `~/.waveterm/waveterm.authkey` (mode `0600`).
* **Wave Shell CLI (`wsh`):** Bridges terminal shells to GUI blocks (`wsh edit`, `wsh web open`), cross-host transfers (`wsh file` with `wsh://local/~/` URIs), persistent shared variables (`wsh setvar`), and piped AI prompts (`wsh ai`).
* **Durable SSH remote helper (`waveshell`):** Uploads an ephemeral Go helper over SSH so terminal sessions survive laptop sleep cycles and Wi-Fi reconnects.
* **Declarative sidebar widgets (`widgets.json`):** Extends the widget bar via `<WAVETERM_HOME>/config/widgets.json` (editable via `wsh editconfig widgets.json`) for project launchers and CLI monitors.
* **Account-free multi-provider AI:** Reads OS keychains to route terminal scrollback and block context to OpenAI, Anthropic, Gemini, Azure, Perplexity, Ollama, and LM Studio without mandatory cloud logins.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `wsh` controls GUI blocks, files (`wsh file`), shared vars (`wsh setvar`), configs, and AI pipes (`wsh ai`). |
| TUI | None | Graphical Electron desktop blocks only; no standalone full-screen TUI client. |
| Desktop GUI | Full | Flagship Electron + React/TypeScript app backed by local Go `wavesrv` daemon. |
| IDE | Partial | Embeds a lightweight code-editor block inside tabs rather than shipping VS Code/JetBrains extensions. |
| Web | Partial | Embeds Chromium web-browser blocks inside workspace tiles; not a hosted browser IDE. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config home override:** `WAVETERM_HOME` relocates `waveterm.db`, `waveterm.authkey`, and `config/widgets.json` from `~/.waveterm/`.
* **Loopback header auth:** `X-AuthKey` carries the UUID stored inside `waveterm.authkey` (`0600`) for every HTTP and WebSocket RPC sent to `wavesrv`.
* **Pipe-to-AI shortcut:** `ls -la | wsh ai - "analyze these files"` feeds live shell stdout straight into WaveTerm's AI pane.
* **Cross-host file URI:** `wsh file` transfers files directly across local and SSH targets using `wsh://local/~/` path prefixes.

---

## Architecture

```mermaid
flowchart LR
  UI["Sharbh Native GPU Surface / Ratatui SSH"] --> UDS["Partitioned UDS (client / worker / admin)"]
  UDS --> Auth["SO_PEERCRED / LOCAL_PEERCRED + Cap Token"]
  Auth --> Daemon["srxd (under 50 MB) + srx-pty (under 15 MB)"]
  Daemon --> DB["srx-kernel.db (SQLite WAL Single Source)"]
  Daemon --> Shim["Pure-Rust SSH Shim (OSC 133 / 7501 / 7577)"]
  Daemon --> LLM["srx-llm (Resource Lease Broker)"]
```

* Native GPU rendering plus Unix-socket peer credentials remove both the Electron/WebSocket serialization lag and the `127.0.0.1` `authkey` exposure.

---

## Release Notes and Evolution

* **Release snapshot (`v0.14.5`, pushed `2026-12-18`):** `wavetermdev/waveterm` (`22,852` stars, `Apache-2.0`) combines a Go daemon (`wavesrv`), `wsh` CLI, `waveshell` SSH helper, `SQLite` (`waveterm.db`), and `Electron` + `React/TypeScript` blocks.
* **Block and AI ecosystem:** Supports PTYs, Markdown/CSV/JSON/PDF/media previews, embedded editor/browser blocks, `widgets.json` launchers, and OS-keychain multi-provider AI (`wsh ai`).
* **Release-history note:** Detailed per-tag changelog diffs before `v0.14.5` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Setting / CLI / File | Scope | Behavior | Sharbh Mapping (`srx-pty` / `srx-ui`) |
| --- | --- | --- | --- |
| `WAVETERM_HOME` | Env override | Relocates DB, authkey, widgets | `SRX_HOME` / `~/.srx/` |
| `waveterm.db` | SQLite state | Persists typed workspace blocks | `srx-kernel.db` SQLite WAL |
| `waveterm.authkey` (`0600`) | Loopback auth | `X-AuthKey` for `127.0.0.1` RPC | Partitioned UDS + `SO_PEERCRED` |
| `config/widgets.json` | Sidebar config | Declarative launchers & monitors | Native `.srx/` workspace panels |
| `wsh edit` / `wsh web open` | CLI bridge | Opens GUI blocks from shell | `srx` IPC commands (`ADR-0001`) |
| `wsh file` (`wsh://local/~/`) | File transfer | Cross-host local/SSH copy | Scoped `srx-pty` / SSH transfer |
| `wsh setvar` | Session state | Persistent shared shell vars | Scoped session KV store |
| `wsh ai - "<prompt>"` | AI pipe | Sends shell stdout to AI pane | Pipe into `srx-agent` / `srx-llm` |
| `waveshell` | SSH helper | Ephemeral Go binary for reconnect | Static Rust shim + `OSC 7501` (`ADR-0005`) |

* **Precedence note:** `WAVETERM_HOME` overrides default `~/.waveterm/` storage for `waveterm.db`, `waveterm.authkey`, and `config/widgets.json`.

---

## Developer Workflow Analysis

1. **Launch desktop block shell:** A developer starts WaveTerm, spawning `wavesrv` (Go) with `waveterm.db` and `waveterm.authkey` (`0600`) on `127.0.0.1`.
2. **Compose workspace tiles:** Tabs arrange PTYs, file previews, browser panes, editor blocks, and AI chat side by side.
3. **Bridge shell to UI:** Inside a shell, the user runs `wsh edit`, `wsh file`, `wsh setvar`, or `ls -la | wsh ai - "analyze these files"`.
4. **Persist SSH sessions:** Connecting remotely uploads `waveshell` so sessions survive sleep cycles and Wi-Fi reconnects.
5. **Customize sidebar:** Teams edit `<WAVETERM_HOME>/config/widgets.json` via `wsh editconfig widgets.json` for project launchers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,852` GitHub stars, release `v0.14.5`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`wavetermdev/waveterm`).
* **Multi-process weight:** Combines Chromium/Electron renderer processes with a resident Go `wavesrv` daemon and SQLite state, raising idle RSS well above `<50 MB` Rust daemons.
* **Benchmark note:** Sharbh contains no measured high-throughput PTY frame-time comparison between Electron WebSocket IPC and native GPU text grids.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Electron + Go RSS:** Adding preview, editor, and browser blocks compounds Chromium renderer RAM alongside Go `wavesrv`.
* **PTY serialization pipeline:** High-volume stdout traverses PTY, Go daemon, WebSocket, React IPC, and Chromium DOM — causing lag compared with GPU grids.
* **Loopback `127.0.0.1` exposure:** Any same-user process able to read `~/.waveterm/waveterm.authkey` can issue privileged `wavesrv` RPCs; Unix sockets with OS peer credentials tighten that boundary.
* **Dual state desync:** Rapid pane mutations can drift between `waveterm.db` (Go) and React's frontend state tree.
* **Locked-down SSH hosts:** Uploading `waveshell` binaries fails on read-only, policy-locked, or air-gapped remote hosts.

---

## SWOT Analysis

* **Strengths:** Polished SQLite-backed typed block layout, ergonomic `wsh` shell-to-GUI CLI, account-free keychain AI, durable `waveshell` SSH, and `22,852` stars (`Apache-2.0`).
* **Weaknesses:** Heavy `Electron` + Go multi-process RSS, WebSocket PTY lag, `127.0.0.1` `authkey` exposure, split Go/React state, and blocked remote binary uploads.
* **Opportunities:** Native GPU typed blocks and a pure-Rust static SSH shim deliver the same block UX at `<50 MB` idle daemon RSS (`ADR-0001`, `ADR-0005`).
* **Threats:** Same-user malware reading `waveterm.authkey` gains full privileged RPC access to `wavesrv`.

---

## Competitive Positioning and TCO

| Dimension | WaveTerm (`v0.14.5`) | Sharbh `srx-ui` / `srx-pty` Target |
| --- | --- | --- |
| Primary runtime | `Electron` + React + Go `wavesrv` | Pure Rust `srx-ui` + `srxd` (`ADR-0001`) |
| License | `Apache-2.0` | Clean-room `MIT` core |
| Idle footprint | High (Chromium + Go `wavesrv` RSS) | Target `<50 MB` `srxd`, `<15 MB` `srx-pty` |
| Control-plane auth | `127.0.0.1` + `X-AuthKey` file | Partitioned UDS + OS peer creds |
| PTY render path | PTY -> Go -> WS -> DOM | Native GPU grid (`ADR-0005`) |
| SSH fallback | Uploads Go `waveshell` binary | Rust shim + `Ratatui`/plain PTY |
| State consistency | `waveterm.db` + React tree | Single `srx-kernel.db` WAL source |
| Surface reach | Desktop + embedded web/editor | CLI, TUI, Desktop, Web, Mobile, TV |

* **Operational TCO:** Eliminating Chromium renderers and WebSocket serialization cuts idle laptop memory and removes locked-SSH upload failures.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal power engineer:** Wants PTYs, file previews, and AI pipes unified inside one scriptable workspace (`wsh`).
* **Remote SSH operator:** Wants sessions surviving laptop sleep and Wi-Fi drops, even on locked-down hosts.
* **Security engineer:** Wants OS peer-credential Unix sockets instead of flat `waveterm.authkey` files on `127.0.0.1`.
* **Switching costs:** Low; WaveTerm users adopting Sharbh retain typed block workflows and shell-to-UI commands while gaining a pure-Rust SSH TUI and lower RSS.

---

## STRIDE Threat Model

| Category | Risk in WaveTerm (`v0.14.5`) | Mitigation in Sharbh (`srx-pty`) |
| --- | --- | --- |
| **Spoofing** | Local process steals `waveterm.authkey` | Partitioned UDS + `SO_PEERCRED` + cap token |
| **Tampering** | Loopback RPC mutates active blocks | Per-launch capability + `Cedar` policy |
| **Repudiation** | Shell-triggered AI/file ops lack signed log | Append-only `srx-audit.db` |
| **Information Disclosure** | `wsh ai` pipes secrets to cloud LLM | Secret scrubber before prompt egress |
| **Denial of Service** | Flooded PTY stalls WebSocket/DOM | Native GPU grid + coalesced `srx-pty` (`ADR-0005`) |
| **Elevation of Privilege** | Privileged `wavesrv` RPC from any user proc | Socket plane partitioning (`client`/`worker`/`admin`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `waveterm.authkey` exposed | Privileged local RPC hijack | High | File mode / peer check | Use OS peer creds + cap tokens |
| Remote host blocks binary upload | `waveshell` reconnect fails | Medium | SSH exec failure | Fallback cleanly to `Ratatui` or plain PTY |
| High-volume stdout flood | Sluggish Electron DOM lag | Medium | Frame-time spike | Native GPU grid + `srx-pty` coalescing |
| Go DB vs React state drift | Ghost or stale UI blocks | Low | Layout mismatch | Single `srx-kernel.db` WAL source |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal power users and remote SSH operators who want PTYs, inline file previews, embedded browsers, and multi-provider AI panes inside one desktop workspace. |
| **Positioning & Messaging** | Positions `WaveTerm` (`v0.14.5`, `22,860` stars) as an account-free, open-source graphical terminal workspace bridging shell stdout to rich UI blocks via `wsh`. |
| **Distribution & Acquisition Channels** | Distributes via `wavetermdev/waveterm`, cross-platform Electron desktop installers, `wsh` CLI bindings, and customizable `config/widgets.json` panels. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` (`$0` license cost) with OS-keychain `BYOK` or local `Ollama`/`LM Studio` routing (`Undisclosed` commercial tier). |
| **Sales Motion & Adoption Loop** | Lands via drop-in terminal replacement with inline Markdown/CSV/PDF/browser tiles and `wsh ai` shell pipes, then deepens stickiness via `waveshell` SSH and `waveterm.db`. |
| **Ecosystem, Partnerships & Moats** | Differentiates through `wsh` shell-to-GUI scripting (`wsh edit`, `wsh setvar`, `wsh file`), ephemeral Go `waveshell` reconnects, and multi-provider AI support. |
| **Retention, Expansion & Risks** | Risks include Electron + Go `wavesrv` RSS, WebSocket-to-DOM stdout lag, `127.0.0.1` `waveterm.authkey` exposure, Go/React state drift, and locked-host `waveshell` upload blocks. |

### Sharbh Counter-GTM Playbook

* Target WaveTerm power users hitting Electron/WebSocket frame lag on noisy builds, `127.0.0.1` `authkey` security findings, or `waveshell` upload failures on locked SSH hosts.
* Preserve typed block workflows and shell-to-UI pipes while migrating to `<50 MB` `srxd`, `<15 MB` `srx-pty`, and `srx-kernel.db` SQLite WAL. Add native GPU grids (`ADR-0001`) and static Rust `OSC 133`/`7501`/`7577` SSH shims (`ADR-0005`).
* Replace `127.0.0.1` `X-AuthKey` listeners and Chromium renderers with `MIT` Rust UI, `SO_PEERCRED` partitioned Unix sockets, and `Cedar`-gated `srx-audit.db` trails across six surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Durable SQLite-backed typed block layout unifying PTYs, rich file previews, editors, browsers, and AI panes inside one desktop workspace.
* Clean `wsh` CLI bridging shell pipelines, file transfers, and shared session state without mandatory vendor accounts.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust typed blocks:** Renders PTYs, `ropey` + Tree-sitter editors, structured diffs, and Markdown/media/tabular previews directly from `srx-kernel.db` SQLite WAL — zero Electron, Go, or WebSocket lag ([ADR-0001](../../adr/0001-ui.md)).
* **Hardened Unix-socket IPC:** Replaces `127.0.0.1` HTTP/`authkey` listeners with partitioned `client`/`worker`/`admin` Unix sockets verified by `SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID` and per-launch capability tokens.
* **Graceful SSH shim:** Uses a tiny static pure-Rust helper speaking `OSC 133`/`7501`/`7577` over SSH stdin/stdout, falling back cleanly to `Ratatui` or plain PTYs when remote binary upload is blocked ([ADR-0005](../../adr/0005-vt.md)).
* **Bounded RSS and VRAM broker:** `srxd` (`<50 MB` idle) and `srx-pty` (`<15 MB` base) coordinate local weights (`mistral.rs`, `llama-server`, `mlx-lm`) under one Resource Lease Broker.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Electron/Chromium memory overhead or WebSocket PTY rendering lag.
* No `127.0.0.1` control-plane listener protected solely by a flat `waveterm.authkey` file.
* No split Go SQLite vs React state trees drifting under rapid layout updates.

---

## Primary Sources

* [wavetermdev/waveterm GitHub repository](https://github.com/wavetermdev/waveterm)
* [WaveTerm official documentation](https://docs.waveterm.dev/)
* [wsh CLI command reference](https://docs.waveterm.dev/wsh)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
