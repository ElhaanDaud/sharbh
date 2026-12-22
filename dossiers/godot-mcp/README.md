# Godot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Coding-Solo/godot-mcp](https://github.com/Coding-Solo/godot-mcp)
* **Access & License:** Godot Engine **MIT** (June 30, 2026 Foundation policy: no official AI/MCP server; autonomous AI PRs to engine core banned, game-level AI/MCP tooling permitted); `Coding-Solo/godot-mcp` **MIT**; `IvanMurzak/Godot-MCP` **Apache-2.0**; `NPGameDev/godot-mcp-server` **MIT**; `youichi-uda/godot-mcp-pro` mixed (**MIT** plugin plus **Proprietary** commercial backend)
* **Language / Stack:** `Coding-Solo/godot-mcp` (`Node.js`/`TypeScript` `stdio` via `npx`, Godot CLI, `godot_operations.gd` GDScript utility); `IvanMurzak/Godot-MCP` (C# editor addon for Godot 4.3+ `.NET`/Mono, NuGet Roslyn execution, `RQL` query/mutate/schema, local loopback or `GameDev-MCP-Server` relay)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Godot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Coding-Solo/godot-mcp` | SPDX `MIT` | stars `7,216` | pushed `2026-04-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Coding-Solo/godot-mcp` calls `Godot CLI` headlessly over `stdio` via `npx`. |
| **TUI** | None | `MCP` `JSON-RPC` `stdio` streams and `Godot` logs only; no TUI. |
| **Desktop GUI** | Partial | `IvanMurzak/Godot-MCP` runs inside the live `Godot Desktop Editor`. |
| **IDE** | Full | Attaches as an `MCP` server to `Claude`, `Cursor`, `Cline`, `VS Code`, and `ACP` hosts. |
| **Web** | None | No browser `Godot MCP` studio UI (external relays excluded offline). |
| **Mobile** | None | No mobile `MCP` host client. |
| **Tablet** | None | No tablet `MCP` host client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Godot binary override:** `GODOT_PATH` picks the target `Godot 4.x` executable when standard and `.NET` builds coexist.
* **Debug launch capture:** Debug launch tools stream `stdout`/`stderr` and `GDScript` parse errors back to agents.
* **UID helpers (`Godot 4.4+`):** Updates `.uid` resource references after moves or scene generation.
* **License hygiene split:** Excludes mixed-license hybrids like `youichi-uda/godot-mcp-pro` (`MIT` addon + proprietary backend) from default templates.

---

## Core Concepts and Technical Mechanisms

With no official `Godot Foundation` `MCP` server, developers use permissive community bridges across headless `GDScript` `CLI` ops (`Coding-Solo/godot-mcp`, `MIT`) and live `.NET` `RQL` editing (`IvanMurzak/Godot-MCP`, `Apache-2.0`).

* **Headless `Coding-Solo` bridge:** Runs `npx` `@coding-solo/godot-mcp` over `stdio` with `godot_operations.gd`, editor closed (`MIT`).
* **~`14` core headless tools:** Launches editor, runs debug mode, captures errors, creates scenes, adds nodes, loads sprites, and updates `UID`s.
* **Live `IvanMurzak` `.NET` addon:** Hooks running `Godot 4.3+` Mono editors with `Roslyn` dynamic `C#` execution (`Apache-2.0`).
* **Unified `RQL` layer:** Offers `rql-query`, `rql-mutate`, and `rql-schema` beside `script`, `game`, `screenshot`, and `console` tools.
* **Text-native `.tscn`/`.tres`:** Readable scene/resource files suit `Git` diffs and clean agent patches.
* **Loopback or self-hosted relay:** Connects over loopback or self-hosted `GameDev-MCP-Server` (paid `ai-game.dev` stays optional).
* **Engine governance wall:** June `30`, `2026` policy bans autonomous AI PRs to engine core while allowing game-level `MCP` tooling.
* **Stale push watch (`2026-04-16`):** `Coding-Solo` (`7,193` stars) sat `8` months behind Dec `2026`, needing `Godot 4.x` compatibility checks.
* **`Roslyn` arbitrary code risk:** Dynamic `C#` runs host code inside the editor unless gated by `Cedar` and sandboxes.
* **Mixed-license trap:** Keeps `godot-mcp-pro` proprietary backends out of OSS default templates.

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> CS["Coding-Solo godot-mcp (stdio / npx / MIT)"]
  Gate --> IM["IvanMurzak Godot-MCP (C# Addon / Apache-2.0)"]
  CS --> CLI["Godot CLI + godot_operations.gd (Headless)"]
  IM --> Ed["Live Godot .NET Editor (RQL + Roslyn)"]
  CLI --> VCS["srx-vcs (.tscn / .tres Diffs + Crash Logs)"]
  Ed --> VCS
```

---

## Release Notes and Feature Evolution

* **Godot Foundation AI policy (June `30`, `2026`):** No official `MCP` server; bans autonomous engine-core AI PRs while permitting game-level `MCP`.
* **Snapshot (`7,193` stars, pushed `2026-04-16`):** `Coding-Solo/godot-mcp` (`MIT`) leads stars; `IvanMurzak/Godot-MCP` (`Apache-2.0`) covers live `.NET`/`RQL`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `stdio` `MCP` **`Interop`** limited to `MIT`/`Apache-2.0` servers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `GODOT_PATH` | Env var | Selects `Godot 4.x` binary | Pins standard vs. `.NET` |
| `@coding-solo/godot-mcp` | `stdio` `MCP` | Headless `godot_operations.gd` | External `npx` `Interop` |
| `rql-query` / `mutate` | `IvanMurzak` | Live `.NET` editor `RQL` API | Gated by `Cedar` policy |
| `.uid` / `.tscn` / `.tres` | VCS files | Text-native Godot assets | Diffed in `srx-vcs` |
| `godot-mcp-pro` backend | License | Mixed `MIT` + proprietary | Excluded from defaults |

---

## Developer Workflow Analysis

1. **Select permissive bridge:** Pick `MIT` `Coding-Solo` (headless) or `Apache-2.0` `IvanMurzak` (live `.NET`).
2. **Pin `GODOT_PATH` & version:** Test compatibility against newer `Godot 4.x` given `2026-04-16` push date.
3. **Gate `Roslyn` mutations:** Wrap dynamic `C#` and scene writes behind `AgentPolicyGate` and `Cedar`.
4. **Capture diffs and logs:** Store `.tscn`/`.tres` diffs, `stdout`/`stderr`, and crash traces inside `srx-vcs` and `VerificationEnvelope`.
5. **Respect engine policy:** Keep game-level `MCP` tooling separate from engine-core contributions.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `7,193` GitHub stars, pushed `2026-04-16`, SPDX license `MIT` (`Coding-Solo/godot-mcp`).
* **Maintenance cadence:** Last push `2026-04-16` (`8` months stale vs. Dec `2026`), meriting pin checks against newer `Godot 4.x`.
* **Benchmark note:** Sharbh holds no measured latency comparison between headless `GDScript` CLI ops and live `C#` `RQL` calls (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No official upstream server:** Community repos diverge in schemas, cadence, and license cleanliness.
* **`Node.js` vs. `.NET` split:** `Coding-Solo` needs `Node.js`/`npx`; `IvanMurzak` needs `.NET` SDK + Mono editor.
* **Headless viewport blind spot:** Headless scripts edit `.tscn` cleanly yet miss live viewport screenshots and physics bugs.
* **`Roslyn` arbitrary code risk:** Dynamic `C#` runs arbitrary host code inside the editor unless gated by `Cedar` and sandboxes.
* **Mixed-license trap:** Proprietary backends (`godot-mcp-pro`) break pure OSS templates if defaulted.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `Coding-Solo/godot-mcp` as of `2026-12-20`; unconfined `Roslyn` exec stays top risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `MIT` engine with text-native `.tscn`/`.tres`; headless `MIT` (`7,193` stars) and live `.NET` `Apache-2.0` choices; no engine lock-in. |
| **Weaknesses** | No official server; `8`-month stale push (`2026-04-16`); `Node.js`/`.NET` split; `Roslyn` host-exec risk; mixed-license clones. |
| **Opportunities** | Wrap `MIT`/`Apache-2.0` bridges over `stdio` with `srx-vcs` diffs and `Cedar`-gated mutations (`FF-GAM-002`). |
| **Threats** | Unconfined `Roslyn` `C#` exec compromising host machines and proprietary hybrids sneaking into starter templates. |

### Strategic Takeaways

* **SO:** Attach `Coding-Solo/godot-mcp` (`MIT`) or `IvanMurzak/Godot-MCP` (`Apache-2.0`) over `stdio` `MCP` (`FF-GAM-002`).
* **WO:** Keep `Node.js`, `.NET`, and `Roslyn` runtimes completely outside Sharbh's `MIT` pure-Rust core (`ADR-0001`, `ADR-0006`).
* **ST:** Gate scene edits and `Roslyn` dynamic code behind `AgentPolicyGate`, `Cedar`, and sandboxes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Exclude proprietary-backend hybrids from defaults and respect Godot's June `2026` core-PR policy (`ADR-0002`, `ADR-0003`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Godot MCP` (`MIT`/`Apache-2.0` `Interop`) | `Unity MCP` (Proprietary Host) | `Bevy` + `BRP` (Rust) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` engine + OSS bridges (`$0`) | Proprietary engine / gateway | `MIT`/`Apache-2.0` (`$0`) | Permissive OSS |
| **Idle Footprint** | `Node.js`/`npx` or `.NET` editor | Multi-GB Editor + bridges | Native Rust engine | `<50 MB` idle `srxd` |
| **Offline / Air-Gap** | Full offline local execution | Local relay works offline | Full offline | Local-first |
| **Asset Diffability** | Text-native `.tscn`/`.tres`/`.uid` | Fragile `.unity` `YAML` + `.meta` | Typed Rust ECS | Clean `Git` diffs |
| **Sharbh Status** | Optional `stdio` `Interop` | Optional `MCP` `Interop` | Companion engine | `Cedar`-gated |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Indie Godot Dev** | Generate scenes and fix errors. | Headless lacks screenshots. | Zero; pick `MIT` or `Apache-2.0`. | `srx-vcs` + log envelope. |
| **Security Engineer** | Confine `Roslyn` dynamic `C#`. | Editor exec hits host OS. | Low; `Cedar` mutate gate. | Sandboxed worker scope. |
| **OSS Maintainer** | Avoid hidden paid backends. | Mixed-license clones confuse. | Zero; template allowlist. | Strict `MIT`/`Apache-2.0`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `npx` pkg mimics server. | Explicit pinned package. | Pin version digest locally. |
| **Tampering** | Broken `.tscn`/`.uid` refs. | Headless Godot `4.4+` helper. | Diff assets in `srx-vcs` pre-merge. |
| **Repudiation** | Disputed scene/script mutation. | Stdout/crash logs. | Record diff + log in envelope. |
| **Information Disclosure** | External relay sees game source. | Loopback/self-host option. | Block `ai-game.dev` in `AirgapLocal`. |
| **Denial of Service** | Infinite game loop stalls runner. | Debug launch stop. | Enforce outer `srx-verify` timeout. |
| **Elevation of Privilege** | `Roslyn` `C#` runs host commands. | External addon only. | Gate dynamic exec via `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unconfined `Roslyn` `C#` exec** | Critical | Medium | Host filesystem/net compromise | `Cedar` policy gate | Deny dynamic exec without approve. |
| **Stale `Coding-Solo` vs. `Godot 4.x`** | Medium | High | Tool schema / `.uid` error | Smoke check / pin | Upgrade pin or use `IvanMurzak`. |
| **Proprietary hybrid templated** | High | Low | Non-OSS default template | License CI audit | Keep only `MIT`/`Apache-2.0`. |
| **Missing viewport check headless** | Low | High | Visual/physics bug slips | Manual/live review | Pair live run on UI scenes. |
| **Missing `GODOT_PATH` binary** | Low | Medium | Bridge fails startup | `srx doctor` probe | Prompt user to set `GODOT_PATH`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Indie Godot developers, `.NET`/Mono game studios, and OSS maintainers automating `.tscn`/`.tres` scene generation and `GDScript` or `C#` debugging. |
| **Positioning & Messaging** | Permissive community `MCP` bridges filling the gap left by Godot Foundation's June 30, 2026 policy (no official server; game-level `MCP` permitted). |
| **Distribution & Acquisition Channels** | Open-source GitHub distribution led by `Coding-Solo/godot-mcp` (`MIT`, `7,216` stars, `npx`), `IvanMurzak/Godot-MCP` (`Apache-2.0`, NuGet), and `NPGameDev/godot-mcp-server` (`MIT`). |
| **Pricing, Packaging & Monetization** | Core bridges (`Coding-Solo`, `IvanMurzak`, `NPGameDev`) are free `MIT`/`Apache-2.0` (`$0`); hybrid `godot-mcp-pro` adds a proprietary backend, and `ai-game.dev` pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up `npx @coding-solo/godot-mcp` or `.NET` editor addon install wired into `Claude`, `Cursor`, `Cline`, `VS Code`, and `ACP` hosts via `GODOT_PATH`. |
| **Ecosystem, Partnerships & Moats** | Text-native `.tscn`, `.tres`, and `.uid` asset formats suited to Git diffs, ~`14` headless CLI tools (`godot_operations.gd`), and live `.NET` `RQL` plus `Roslyn` queries. |
| **Retention, Expansion & Risks** | `Coding-Solo` sat `8` months stale (`2026-04-16`); `Node.js`/`.NET` split adds runtime weight, unconfined `Roslyn` `C#` executes host code, and mixed-license clones risk compliance. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Attach only `MIT` (`Coding-Solo/godot-mcp`) or `Apache-2.0` (`IvanMurzak/Godot-MCP`) servers out of process over `stdio` `MCP` (`FF-GAM-002`, `ADR-0001`, `ADR-0006`).
* **Zero-lock-in local expansion:** Confine dynamic `Roslyn` `C#` and scene mutations under `AgentPolicyGate`, `Cedar`, and `srx-verify` timeouts while recording `.tscn`/`.tres` diffs in `srx-vcs` and `VerificationEnvelope` (`ADR-0004`, `ADR-0007`).
* **Boundary messaging:** Keep `Node.js`, `.NET`, and `Roslyn` out of Sharbh's `MIT` pure-Rust core, exclude `godot-mcp-pro` proprietary hybrids, and respect Godot's June 2026 core-PR ban (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Sits atop a `MIT` cross-platform engine with `Git`-friendly `.tscn` and `.tres` text assets.
* Offers both editor-closed headless CLI ops (`Coding-Solo`, `MIT`) and live-editor `RQL` + screenshots (`IvanMurzak`, `Apache-2.0`).

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** Connects over `stdio` `MCP` to `Coding-Solo/godot-mcp` or `IvanMurzak/Godot-MCP` without bundling `Node.js`, `.NET`, or `Roslyn` in `srxd` (`ADR-0001`, `ADR-0006`, `FF-GAM-002`).
* **Policy-gated mutations:** Wraps scene edits and `Roslyn` dynamic runs behind `AgentPolicyGate`, `Cedar`, and sandboxed worker scopes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Unified diff/log capture and license hygiene:** Stores `.tscn`/`.tres` diffs and crash traces in `srx-vcs`/`VerificationEnvelope`, templating solely `MIT`/`Apache-2.0` servers (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Node.js` or `.NET` SDK runtimes bundled inside Sharbh's `MIT` pure-Rust core.
* No proprietary commercial `MCP` backends hidden inside open-source starter templates.
* No unconfined `Roslyn` arbitrary code execution bypassing `Cedar` authorization.
* Respects `Godot Foundation`'s June `2026` policy separating game-level `MCP` from engine-core contributions.

---

## Primary Sources

* [Coding-Solo/godot-mcp GitHub repository](https://github.com/Coding-Solo/godot-mcp)
* [IvanMurzak/Godot-MCP GitHub repository](https://github.com/IvanMurzak/Godot-MCP)
* [Godot Asset Library MCP listing](https://godotengine.org/asset-library/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
