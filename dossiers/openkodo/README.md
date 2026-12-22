# OpenKodo (`OpenKodo/openkodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenKodo/openkodo](https://github.com/OpenKodo/openkodo)
* **Access & License:** Desktop client **MIT**; hosted API/subscription gateway **Commercial** (`api.openkodo.dev`, `openkodo.ai`)
* **Language / Stack:** Forked desktop agent IDE (worktree editor, terminal mux, diff view, chat/CLI) paired with OpenAI/Anthropic-compatible commercial gateway (`https://api.openkodo.dev/v1`, `ok_live_...` keys) and companion editor plugins
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenKodo** (`OpenKodo/openkodo`, `openkodo.ai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenKodo/openkodo` | SPDX `MIT` | release `v0.1.3-openkodo` | stars `35` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Gateway accepts external CLIs via `https://api.openkodo.dev/v1` and `ok_live_...` keys. |
| **TUI** | None | Desktop GUI shell with raw CLI panes inside tabs. |
| **Desktop GUI** | Full | Forked desktop agent IDE (`v0.1.3-openkodo`) with editor, diffs, terminals, and worktrees. |
| **IDE** | Full | Integrated worktree editor, diff viewer, and companion editor plugins. |
| **Web** | Partial | Hosted billing, SSO onboarding, and quota dashboard at `openkodo.ai`. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Gateway endpoint override:** OpenAI/Anthropic clients point at `https://api.openkodo.dev/v1` with `ok_live_...` bearer keys.
* **Rolling quota windows:** Plan tiers (*Go*, *Pro*) meter `5`-hour, `7`-day, and monthly windows exposed to HUD plugins.
* **Plugin packages:** Companion npm packages (`openkodo`, `OpenKodo-magpie-plugin`) wire third-party CLIs into the gateway.
* **License split:** Forked desktop repo is `MIT`; backend gateway and routing rules remain closed-source commercial SaaS.

---

## Core Concepts & Technical Mechanisms

OpenKodo (`v0.1.3-openkodo`) is a beta `MIT` desktop agent IDE forked from open-source client shells and paired with the commercial `api.openkodo.dev` gateway.

* **Unified worktree IDE layout:** Pairs parallel `Git` worktrees with a code editor, `diff` viewer, terminal mux, and chat/`CLI` panes.
* **Single subscription key (`ok_live_...`):** Replaces separate vendor API keys with one `OpenKodo` key (*Go*, *Pro* plans).
* **Browser-based `SSO` onboarding:** Provisions client credentials via browser `SSO` instead of manual CLI config editing.
* **Multi-protocol gateway:** Exposes `OpenAI`/`Anthropic`-compatible `https://api.openkodo.dev/v1` serving `DeepSeek`, `Claude`, and `GLM`.
* **Rolling quota enforcement:** Meters usage server-side across `5`-hour, `7`-day, and monthly windows.
* **Companion plugin ecosystem:** Ships `openkodo` npm and `OpenKodo-magpie-plugin` bridges feeding quota `HUD`s inside external tools.
* **Forked `OSS` desktop base:** Builds on existing `MIT` desktop web shells rather than a fresh native `Rust` engine.
* **Dynamic model catalog:** Pulls model rosters dynamically from the commercial gateway without client rebuilds.
* **Early beta maturity:** Holds `32` GitHub stars at `v0.1.3-openkodo` (`pushed 2026-12-15`).
* **Client/gateway split:** Keeps the shell `MIT` while locking billing, routing, and quotas inside proprietary `SaaS`.

```mermaid
flowchart LR
  Dev["Developer Desktop"] --> IDE["OpenKodo Desktop Client (Forked OSS IDE, MIT)"]
  IDE --> WT["Parallel Git Worktrees + Editor + Diff + Terminal"]
  IDE --> SSO["Browser SSO Onboarding (ok_live_...)"]
  IDE --> GW["Commercial Gateway (api.openkodo.dev/v1)"]
  GW --> Quota["Rolling Quotas (5h / 7d / Monthly)"]
  GW --> Models["DeepSeek / Claude / GLM Catalog"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Forked desktop IDE launch** | Combined worktrees, editor, diffs, and terminal mux under `MIT`. | Lowered onboarding friction by bundling workspace panes. |
| **Commercial gateway pairing** | Routed traffic through `api.openkodo.dev/v1` with `ok_live_...` and `SSO`. | Traded offline independence for turnkey multi-model access. |
| **`v0.1.3-openkodo` (`2026-12-15`)** | Beta tag at `32` GitHub stars (`pushed 2026-12-15`). | Early-stage maturity with proprietary SaaS gateway dependency. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Endpoint | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `https://api.openkodo.dev/v1` | Gateway URL | Serves OpenAI/Anthropic-compatible routing across `DeepSeek`/`Claude`/`GLM`. |
| `ok_live_...` bearer key | Auth | Single SSO-provisioned subscription key replacing vendor keys. |
| Quota windows (`5h`/`7d`/`30d`) | SaaS backend | Meters usage and pushes status to companion HUD plugins. |
| **Full desktop config schema** | Local | Complete keymap and settings keys remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Authenticate via SSO:** Developer signs in at `openkodo.ai` to receive an `ok_live_...` key.
2. **Spawn parallel worktrees:** User runs agents in isolated Git worktrees inside the desktop shell.
3. **Switch models dynamically:** Client pulls `DeepSeek`, `Claude`, or `GLM` rosters straight from `api.openkodo.dev/v1`.
4. **Watch rolling quotas:** Companion HUD shows remaining `5`-hour, `7`-day, and monthly limits.
5. **Review diffs inline:** Developer inspects edits inside the forked desktop IDE without a blind oracle gate.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `32` GitHub stars, release `v0.1.3-openkodo`, pushed `2026-12-15`, license `MIT` (desktop client only).
* **Adoption stage:** Early beta (`0.1.x`) with a small public community.
* **Idle RSS & latency:** No measured RSS, startup, or gateway throughput benchmarks exist (`Unmeasured`).
* **Subscription pricing:** Exact *Go*/*Pro* pricing numbers remain `Undisclosed` in this snapshot.

---

## Security Posture, CVEs, and User Pain Points

* **Commercial gateway lock-in:** Routing, billing, quotas, and model rosters depend on proprietary `api.openkodo.dev`.
* **Cloud egress privacy conflict:** Sending prompts and diffs through a centralized proxy breaks `Airgap-Local` privacy.
* **Forked shell memory bloat:** Inherits Electron/web-shell RAM overhead and split IPC instead of pure Rust.
* **No OS sandbox or policy kernel:** Lacks `Cedar`, `Landlock`/microVM isolation, `srx-oracle` holdouts, or sequential merge queues.
* **Centralized proxy blast radius:** Concentrating multiple vendor models behind one small proxy amplifies credential/outage risk.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Unified worktree + editor + terminal + diff layout; easy browser SSO onboarding; OpenAI/Anthropic-compatible gateway. |
| **Weaknesses** | Proprietary `api.openkodo.dev` lock-in; cloud proxy egress violates offline privacy; heavy forked web shell; beta `32`-star maturity; no `Cedar`/`srx-oracle`. |
| **Opportunities** | Developers want turnkey unified worktree UX and local rolling quota visibility without routing code through third-party proxies. |
| **Threats** | Native pure-Rust `srx-ui` + `srx-llm` delivers local/BYOK routing, SQLite rolling quota breakers, and `<50 MB` `srxd` with zero proxy lock-in. |

### Strategic Takeaways

* Replicate unified worktree/diff UX and clear rolling quota HUDs (`srx diag top`) locally inside `srxd`.
* Route directly to local weights or pinned BYOK endpoints—never funnel private code through third-party subscription proxies.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **OpenKodo (`v0.1.3-openkodo`)** | `MIT` client + Commercial SaaS gateway | Forked web shell (`Unmeasured` RSS); zero offline gateway | Subscription pricing `Undisclosed`; `ok_live_...` proxy lock-in |
| **Kodo (`ikamensh/kodo`)** | `MIT` Python CLI wrapper | Separate CLI orchestrator (distinct project) | Zero license fee; stdout scraping overhead |
| **Sharbh (`srx-ui` + `srx-llm`)** | Pure-Rust **`MIT`** native ADE | `<50 MB` `srxd` + `srx-pty`; full `Airgap-Local` | Zero license cost; direct local/BYOK + 5 SQLite breakers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo developer** | Run parallel agent worktrees without juggling five vendor keys. | Low switching cost: swap `ok_live_...` for direct BYOK or local `srx-llm` weights. |
| **Privacy-conscious engineer** | Keep diffs and prompts off third-party subscription aggregation proxies. | Strong pull toward `Airgap-Local` `srx-llm` + pinned egress proxy. |
| **Team platform lead** | Track rolling spend quotas locally without external billing dashboards. | Easy migration to `srxd` 5 SQLite circuit breakers + `srx diag top`. |

---

## STRIDE Threat Model

| Threat | Mechanism in OpenKodo | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Centralized `ok_live_...` tokens concentrate auth at one proxy. | Seal direct provider keys in OS keyring per endpoint allowlist. |
| **Tampering** | Dynamic remote model catalogs alter routing behavior silently. | Pin local/approved model routes explicitly inside `srx-llm`. |
| **Repudiation** | Remote quota logs sit outside local `ChangeId` attestations. | Record task usage and verdicts inside `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | All prompts and diffs pass through proprietary `api.openkodo.dev`. | Default to offline `Airgap-Local` and direct host egress proxy. |
| **Denial of Service** | Small third-party proxy outages halt every connected client. | Direct BYOK failover + local `mistral.rs` spillback in `srx-llm`. |
| **Elevation of Privilege** | Unsandboxed worktree agents run shell tools directly on host. | Confine every worker inside `srx-sandbox` + `Cedar` rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Third-party gateway outage stops work** | High | Medium | HTTP `5xx` | Route directly to local `srx-llm` or pinned BYOK providers. |
| **Proxy breach exposes user code/keys** | Critical | Low | Vendor alert | Eliminate mandatory aggregation proxies; use host egress proxy. |
| **Rolling quota runs out mid-task** | Medium | High | `srx diag top` | Enforce 5 SQLite circuit breakers + graceful local spillback. |
| **Forked web shell stalls on large repo** | Medium | Medium | RSS telemetry | Use native pure-Rust `ropey` + `srxd` (`<50 MB` idle). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo developers and privacy-aware engineers wanting unified worktrees, diffs, and multi-model access (`DeepSeek`, `Claude`, `GLM`) under one subscription key. |
| **Positioning & Messaging** | Beta `MIT` forked desktop agent IDE (`v0.1.3-openkodo`, `35` stars) paired with commercial `api.openkodo.dev` browser SSO and rolling quotas. |
| **Distribution & Acquisition Channels** | GitHub (`OpenKodo/openkodo`), `openkodo.ai` SSO portal, `openkodo` npm package, and `OpenKodo-magpie-plugin` quota HUD bridges. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` desktop shell monetized via commercial *Go* and *Pro* gateway subscriptions (`ok_live_` keys); exact tier prices and ARR remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers sign in via browser SSO at `openkodo.ai`, paste one `ok_live_` key, run parallel worktree tabs, and watch `5`-hour/`7`-day/`30`-day HUD limits. |
| **Ecosystem, Partnerships & Moats** | Turnkey OpenAI/Anthropic gateway compatibility and multi-model bundling reduce initial billing setup friction across external CLIs. |
| **Retention, Expansion & Risks** | Proprietary `api.openkodo.dev` egress violates `Airgap-Local`, centralized proxy outage/breach risks, forked web-shell bloat (`Unmeasured` RSS), and beta scale slow growth. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target developers blocked from air-gapped or private repositories by mandatory `api.openkodo.dev` cloud proxy egress and proprietary quota servers.
* **Migration and proof-of-value:** Replace `ok_live_` keys and the forked web shell with `<50 MB` `srxd`, `srx-ui`, `srx-pty`, `srx-vcs` CoW worktrees, `srx-llm` local/BYOK routing (`mistral.rs`, `Candle`, `llama-server`, `mlx-lm`), 5 SQLite breakers, and `srx diag top` (`ADR-0001`–`ADR-0008`, `FF-AGT-001`).
* **Counter-messaging:** Keep unified worktrees, live diffs, and rolling quota HUDs inside a pure-Rust `MIT` ADE with zero third-party proxy intermediary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines parallel `Git` worktrees, editing, terminals, and live diff inspection in one desktop layout.
* Cuts multi-vendor key friction via browser `SSO` and unified quota windows.
* Compatible OpenAI/Anthropic gateway works across both its client and external CLIs.

### How Sharbh Outperforms or Uses It

* **Local-first pure-Rust ADE:** Unifies editing (`ropey` + `Tree-sitter`), terminal mux (`srx-pty`), parallel CoW worktrees (`srx-vcs`), and live diff/`Refinery` views in one native binary pair (`srxd <50 MB` idle) (`ADR-0001`, `ADR-0003`, `FF-AGT-001`).
* **Direct local & BYOK routing:** Runs local weights inside `srx-llm` (`mistral.rs`, `Candle`, `llama-server`, `mlx-lm`) and routes optional keys via a pinned `(scheme, host, path_prefix)` egress proxy (`ADR-0002`, `ADR-0005`, `ADR-0006`).
* **Local quota breakers & fail-closed DAG:** Tracks spend inside 5 persistent SQLite circuit breakers and `srx diag top`, adding Task DAG IR, single-lease claiming, `srx-oracle` blind holdouts, and `Cedar` policies (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never mandate a commercial proxy gateway (`api.openkodo.dev`) or proprietary `ok_live_...` keys inside an open ADE.
* Never inherit forked Electron/web-shell memory bloat or split IPC.
* Never route private source code through third-party aggregation proxies when local models or direct BYOK suffice.

---

## Primary Sources

* [OpenKodo/openkodo GitHub repository](https://github.com/OpenKodo/openkodo)
* [OpenKodo official site](https://openkodo.ai/)
* [OpenKodo/openkodo releases (v0.1.3-openkodo)](https://github.com/OpenKodo/openkodo/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
