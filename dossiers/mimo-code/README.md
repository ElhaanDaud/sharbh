# MiMo Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [XiaomiMiMo/MiMo-Code](https://github.com/XiaomiMiMo/MiMo-Code) | [mimo.xiaomi.com/mimocode](https://mimo.xiaomi.com/mimocode)
* **Access & License:** Open-source, **MIT** *(derived from `opencode`; accompanied by repository `USE_RESTRICTIONS.md` acceptable-use policy)*
* **Language / Stack:** **TypeScript / Bun** terminal CLI and server powering proprietary Xiaomi MiMo Desktop
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **MiMo Code** (`XiaomiMiMo/MiMo-Code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `XiaomiMiMo/MiMo-Code` | SPDX `MIT` | release `v0.1.18` | stars `13,816` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `mimo` CLI, `mimo mcp` health checks, and `mimo models <provider>` window inspection. |
| **TUI** | Full | Interactive terminal UI with `/context-limit`, `/vivid`, and `ctrl+p` command palette. |
| **Desktop GUI** | Partial | Proprietary Xiaomi MiMo Desktop embeds MiMo Code as its core engine. |
| **IDE** | None | Not an IDE extension or full code editor; interoperates with Cursor, Cline, and Zed via models. |
| **Web** | Partial | Supports headless remote server mode reached over SSH port forwarding. |
| **Mobile** | None | No mobile companion app documented in the root README. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Remote SSH split:** Runs the MiMo Code server on a remote host and renders the TUI locally over SSH port forwarding to cut terminal lag.
* **Visual animation toggle:** `/vivid` switches between Vivid and Minimal visuals to reduce SSH render overhead.
* **Disposable auto-approve:** Supports a red-warning allow-all base beneath config rules; explicit `deny` rules still block, and forced-ask bash ops auto-reject after `60` seconds.

---

## Core Concepts and Technical Mechanisms

* **Per-model compaction ceiling:** `/context-limit` writes `compaction.max_context` (`200K`, `300K`, `500K`, `1M`, or `0` to reset) to compact earlier than the raw model window.
* **Resolved route window check:** `mimo models <provider>` prints the effective context window resolved for a specific API route or reseller (for example, OpenRouter) rather than trusting catalog marketing specs.
* **SQLite trajectory memory:** Persists session state across runs and ships a builtin `memory-search` skill that queries the session trajectory database with SQL.
* **Builtin workflow skills:** Bundles `modern-python-toolchain`, `deep-research`, `arxiv`, `mimocode-docs`, and `memory-search` out of the box.
* **Model-agent co-evolution:** Ships alongside `MiMo-V2.6-Pro` and `MiMo-V2.6-Flash` models while keeping custom OpenAI-compatible provider routing open.
* **Multi-agent desktop pairing:** Feeds the proprietary Xiaomi MiMo Desktop app with smart cost-based orchestration and browser checks.

```mermaid
flowchart LR
    Tui["Local TUI (/vivid, ctrl+p)"] --> Srv["MiMo Code Server (Bun / TS)"]
    Desk["Xiaomi MiMo Desktop (Closed)"] --> Srv
    Srv --> Ctx["/context-limit + mimo models Window Check"]
    Srv --> Mem["SQLite Trajectory DB (memory-search)"]
    Srv --> Skills["Builtin Skills + Remote/Local MCP"]
    Srv --> Prov["MiMo-V2.6 / OAuth / OpenAI-Compatible"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.18` (`2026-11-27`, pushed `2026-12-21`, `13,816` stars, `1,484` forks, `MIT`):** Active `opencode`-derived TypeScript/Bun harness co-evolved with `MiMo-V2.6-Pro` and `MiMo-V2.6-Flash`. Added per-model `compaction.max_context`, `mimo models <provider>` true-window resolution, `/vivid` animation toggle, `60`-second forced-ask auto-rejection, SQLite `memory-search`, and Xiaomi MiMo Desktop integration.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace config:** Reads `.mimocode/mimocode.json` with schema URL `https://mimo.xiaomi.com/mimocode/config.json`.
* **Compaction setting:** Stores per-model `compaction.max_context` integer (never raises above the resolved model window; `0` restores default).
* **MCP configuration:** Maps remote URLs with `{env:TAVILY_API_KEY}` header interpolation and local `uvx` commands inside the `mcp` block.
* **Out-of-project guard:** Prompts before accessing temp directories or paths outside the repo unless opted in inside `.mimocode/mimocode.json`.
* **Command palette:** Uses `ctrl+p` for command navigation and visual mode toggles.

---

## Developer Workflow Analysis

1. **Install CLI:** Operator runs `curl -fsSL https://mimo.xiaomi.com/install | bash` (or PowerShell installer on Windows).
2. **Connect provider:** First launch configures catalog API keys, OAuth (for example, xAI/Grok), or a custom OpenAI-compatible URL.
3. **Verify route window:** Operator runs `mimo models <provider>` and sets `/context-limit` to avoid hidden reseller truncation.
4. **Mount MCP tools:** Operator adds remote/local MCP entries and verifies connectivity with `mimo mcp`.
5. **Run over SSH:** For remote repos, operator launches the server remotely and attaches a local TUI over SSH forwarding.

---

## Empirical Metrics and Benchmarks

* **Forced-ask timeout:** Destructive operations auto-reject after `60` seconds with model-actionable feedback instead of hanging headless sessions.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Bun runtime exceeds native Rust daemon footprint).
* **GitHub traction:** `13,816` stars and `1,484` forks on `XiaomiMiMo/MiMo-Code` (`MIT`), release `v0.1.18`.

---

## Security Posture, CVEs, and User Pain Points

* **`USE_RESTRICTIONS.md` policy friction:** Adds acceptable-use restrictions alongside an `MIT` license (for example, prohibiting military uses, unauthorized scraping, and unmonitored high-risk actions), creating legal review ambiguity relative to pure `MIT`.
* **Header env interpolation:** `{env:...}` MCP secrets depend on shell-exported environment variables rather than an OS keyring proxy.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,218` open issues reflect rapid churn; proprietary desktop app splits features from the open CLI; WSL clipboard and SSH animation lag need manual workarounds.

---

## Architectural Trade-offs and Limitations

* **Bun/TypeScript runtime:** Higher baseline memory and runtime dependency count than a pure-Rust daemon (`srxd`).
* **Split open/closed surface:** CLI engine stays `MIT` while Xiaomi MiMo Desktop remains proprietary.
* **No CoW worktree merge queue:** Lacks native Git worktree scheduling, deterministic CI merge promotion (`Refinery`), and blind oracle verification.

---

## SWOT Analysis

* **Strengths:** Practical `/context-limit` and `mimo models <provider>` route-window diagnostics, `60`-second forced-ask auto-reject timeout, SQLite trajectory search, remote server/local TUI split, and `13,816` stars.
* **Weaknesses:** Bun/TS footprint, `USE_RESTRICTIONS.md` legal friction beside `MIT`, closed desktop shell, and `1,218` open issues.
* **Opportunities:** Validates route-accurate context-window inspection, early compaction ceilings, and non-hanging permission timeouts inside `srx` (`ADR-0006`).
* **Threats:** Tight co-evolution with proprietary `MiMo` models and `MiMo Desktop` can sideline third-party provider ergonomics over time.

---

## Competitive Positioning and TCO

| Dimension | MiMo Code (`v0.1.18`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` + `USE_RESTRICTIONS.md` | Pure clean-room `MIT` core |
| Runtime stack | TypeScript / Bun | Pure Rust (`srxd` target `<15 MB` RSS) |
| Context-window truth | `mimo models <provider>` + `/context-limit` | Verified route-window cap in `srx-router` |
| Desktop shell | Proprietary Xiaomi MiMo Desktop | Open `MIT` cross-OS `srx-gui` |
| Timeout behavior | `60s` forced-ask auto-reject | Fail-closed timed prompt + `Cedar` policy |
| Credential storage | `{env:...}` env-var substitution | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Unambiguous `MIT` licensing and single-binary Rust distribution remove Bun runtime upkeep and acceptable-use ambiguity.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-provider CLI user:** Wants true resolved context windows per API reseller so prompts do not truncate silently.
* **Remote SSH developer:** Wants responsive local UI rendering decoupled from a remote execution daemon.
* **Automated CI operator:** Wants bounded permission timeouts (`60s` auto-reject) so unattended agents never hang forever.
* **Switching costs:** Low; MCP definitions and custom OpenAI-compatible endpoints migrate cleanly into `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in MiMo Code (`v0.1.18`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Malicious reseller endpoint misreports context/model | Verified endpoint fingerprints + pinning |
| **Tampering** | Temp-dir allowlist widens host modification risk | CoW worktrees + `Landlock`/`Seatbelt` paths |
| **Repudiation** | Trajectory DB lacks cryptographic signing | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | `{env:...}` API keys leak to subprocesses | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Hung interactive prompt stalls CI worker | Fail-closed auto-reject timeout + budgets |
| **Elevation of Privilege** | Auto-approve mode misconfigured outside containers | Default fail-closed `Cedar` policy enforcement |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Reseller caps context below catalog spec | Silent prompt loss or API 400 error | Medium | Route-window check mismatch | Enforce resolved `max_context` before send |
| Auto-approve enabled on dev laptop | Unapproved destructive shell run | High | Red-banner warning + policy check | Require container/microVM proof for allow-all |
| SSH animation saturates slow link | Unusable terminal lag | Low | Frame-rate drop monitor | Default minimal rendering over SSH |
| Legal clash over `USE_RESTRICTIONS.md` | Enterprise adoption blocker | Medium | License policy audit | Maintain pure `MIT` core without riders |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-provider terminal developers, remote SSH engineers, and Xiaomi `MiMo-V2.6` model users who want route-accurate context caps and TUI ergonomics. |
| **Positioning & Messaging** | An `opencode`-derived TypeScript/Bun coding CLI and remote server (`XiaomiMiMo/MiMo-Code`, `v0.1.18`) co-evolved with `MiMo-V2.6-Pro` and `MiMo-V2.6-Flash`. |
| **Distribution & Acquisition Channels** | GitHub (`13,816` stars, `1,484` forks), `mimo.xiaomi.com/mimocode`, shell installer (`curl \| bash` and PowerShell), and proprietary Xiaomi MiMo Desktop. |
| **Pricing, Packaging & Monetization** | `MIT` CLI with `USE_RESTRICTIONS.md` rider (`$0` OSS). It funnels users toward proprietary Xiaomi MiMo Desktop and `MiMo-V2.6` APIs (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Users start with the free `mimo` CLI (`mimo models <provider>`, `/context-limit`, builtin skills), then expand onto Xiaomi MiMo Desktop orchestration. |
| **Ecosystem, Partnerships & Moats** | Route-truth diagnostics (`mimo models` reseller checks), `60`-second forced-ask auto-reject, SQLite `memory-search`, and tight `MiMo` model co-evolution. |
| **Retention, Expansion & Risks** | Legal teams flag `USE_RESTRICTIONS.md` riders beside `MIT`, `1,218` open issues show rapid churn, and proprietary desktop splits limit open feature parity. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target enterprises blocked by `USE_RESTRICTIONS.md` license riders, closed Xiaomi MiMo Desktop splits, or plaintext `{env:VAR}` MCP secrets.
* **Migration and proof-of-value:** Migrate `.mimocode/mimocode.json` MCP entries and OpenAI-compatible routes into `.srx/config.toml`. Pair `srxd` remote-daemon/local-TUI split (`ADR-0001`), verified `srx-router` `max_context` (`ADR-0006`), `ByoProxyInjected` keyring auth (`ADR-0007`), and `MIT` `srx-gui`.
* **Counter-messaging:** Keep route-accurate context windows and non-hanging timed denials inside a pure `MIT` single-binary Rust stack with zero riders or closed shells.

---

## How Sharbh Surpasses or Uses This

### What Makes MiMo Code Effective Today

* Directly fixes two real operational bugs: silent reseller context-window mismatch (`mimo models <provider>`, `/context-limit`) and hung permission prompts (`60`-second forced-ask auto-reject).
* Decouples remote server execution from local TUI rendering and offers practical SQLite trajectory querying (`memory-search`).

### How Sharbh Outperforms or Uses It

* **Pure-Rust daemon split + verified route windows:** Builds the same local-client/remote-daemon architecture on `srxd` with verified per-route `max_context` budgets and non-hanging timed denials (`ADR-0001`, `ADR-0006`).
* **Pure `MIT` open desktop parity:** Ships an open `MIT` cross-OS desktop surface without splitting core vs proprietary shells or attaching acceptable-use riders.
* **Uniform `srx-sandbox` and keyring vault:** Replaces `{env:...}` secret interpolation and ad-hoc temp-dir prompts with `Landlock`/`Seatbelt`/`Cedar` and `ByoProxyInjected` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Mixing `USE_RESTRICTIONS.md` riders onto an `MIT`-badged repository.
* Splitting an open-source CLI engine from a closed-source desktop shell.
* Heavy TypeScript/Bun runtime and plaintext `{env:...}` secret configuration.

---

## Primary Sources

* [XiaomiMiMo/MiMo-Code Repository (MIT)](https://github.com/XiaomiMiMo/MiMo-Code)
* [MiMo Code Official Page](https://mimo.xiaomi.com/mimocode)
* [XiaomiMiMo/MiMo-Code Releases](https://github.com/XiaomiMiMo/MiMo-Code/releases)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [Kimi Code CLI Dossier](../kimi-code-cli/README.md)
* [DeepSeek Harness Dossier](../deepseek-harness/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
